//! Generación de claves y firma de publicaciones con SHA256SUMS y Ed25519.
//! Herramienta local detrás de la opción `herramientas`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nb_books_lib::artefactos;

fn main() -> ExitCode {
    let mut clave: Option<PathBuf> = None;
    let mut crear: Option<PathBuf> = None;
    let mut publica: Option<PathBuf> = None;
    let mut publica_pem: Option<PathBuf> = None;
    let mut publicacion: Option<PathBuf> = None;

    let mut argumentos = std::env::args().skip(1);
    while let Some(argumento) = argumentos.next() {
        match argumento.as_str() {
            "--crear-clave" => crear = argumentos.next().map(PathBuf::from),
            "--clave-publica" => publica = argumentos.next().map(PathBuf::from),
            "--clave-publica-pem" => publica_pem = argumentos.next().map(PathBuf::from),
            "--artefactos" => publicacion = argumentos.next().map(PathBuf::from),
            "--clave" => clave = argumentos.next().map(PathBuf::from),
            "--ayuda" | "-h" | "--help" => {
                uso();
                return ExitCode::SUCCESS;
            }
            otro if otro.starts_with('-') => {
                eprintln!("No conozco la opción {otro}.");
                uso();
                return ExitCode::from(2);
            }
            _ => {
                uso();
                return ExitCode::from(2);
            }
        }
    }

    if let Some(destino) = crear {
        return crear_clave(&destino);
    }
    if let Some(origen) = publica {
        return decir_publica(&origen);
    }
    if let Some(origen) = publica_pem {
        return decir_publica_pem(&origen);
    }
    if let (Some(carpeta), Some(clave)) = (&publicacion, &clave) {
        return firmar_artefactos(carpeta, clave);
    }
    uso();
    ExitCode::from(2)
}

fn uso() {
    eprintln!("Uso:\n  firmar --crear-clave <archivo>\n  firmar --clave-publica <archivo>\n  firmar --clave-publica-pem <archivo>\n  firmar --artefactos <carpeta> --clave <archivo>");
}

fn crear_clave(destino: &Path) -> ExitCode {
    if destino.exists() {
        eprintln!(
            "{} ya existe. No se sobrescribe una clave: si la pierdes, pierdes\n\
             la identidad de las publicaciones firmadas.",
            destino.display()
        );
        return ExitCode::FAILURE;
    }
    let clave = match artefactos::crear_clave() {
        Ok(clave) => clave,
        Err(error) => {
            eprintln!("No se pudo generar la clave: {error}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(destino, &clave) {
        eprintln!("No se pudo escribir {}: {error}", destino.display());
        return ExitCode::FAILURE;
    }
    proteger(destino);

    match artefactos::clave_publica(&clave) {
        Ok(publica) => {
            println!("Clave creada en {}", destino.display());
            println!("Clave pública: {publica}");
            println!(
                "\nGuarda el archivo como guardarías una llave. Quien lo tenga puede\n\
                 firmar publicaciones con tu identidad, y quien lo pierda no\n\
                 puede volver a publicarlas."
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("La clave se escribió y no se pudo leer: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Deja la clave privada legible solo para su dueño.
///
/// Solo en Unix, y sin condicionar el resto: en Windows los permisos son otra
/// cosa y el archivo lo protege el perfil del usuario. Escribir una clave
/// privada legible para todo el mundo sería un defecto aunque el programa
/// funcionara.
#[cfg(unix)]
fn proteger(ruta: &Path) {
    use std::os::unix::fs::PermissionsExt;

    let _ = std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn proteger(_ruta: &Path) {}

fn decir_publica(origen: &Path) -> ExitCode {
    let Ok(bytes) = std::fs::read(origen) else {
        eprintln!("No se pudo leer {}.", origen.display());
        return ExitCode::FAILURE;
    };
    match artefactos::clave_publica(&bytes) {
        Ok(publica) => {
            println!("{publica}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "{} no es un par de claves de Ed25519: {error}",
                origen.display()
            );
            ExitCode::FAILURE
        }
    }
}

fn decir_publica_pem(origen: &Path) -> ExitCode {
    let Ok(bytes) = std::fs::read(origen) else {
        eprintln!("No se pudo leer {}.", origen.display());
        return ExitCode::FAILURE;
    };
    match artefactos::pem_publica(&bytes) {
        Ok(pem) => {
            print!("{pem}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "{} no es un par de claves de Ed25519: {error}",
                origen.display()
            );
            ExitCode::FAILURE
        }
    }
}

/// Suma todo lo que hay en la carpeta y firma la lista.
///
/// La lista se rehace entera cada vez: una lista vieja con un archivo nuevo al
/// lado es justo el caso que la comprobación da por malo, y firmarla tal cual
/// sería publicar algo que no se sostiene.
fn firmar_artefactos(carpeta: &Path, clave: &Path) -> ExitCode {
    let Ok(bytes) = std::fs::read(clave) else {
        eprintln!("No se pudo leer {}.", clave.display());
        return ExitCode::FAILURE;
    };
    let sumas = match artefactos::sumar(carpeta) {
        Ok(sumas) if !sumas.is_empty() => sumas,
        Ok(_) => {
            eprintln!("{} está vacía: no hay qué firmar.", carpeta.display());
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!(
                "No se pudo sumar {}: {error}. Una publicación es una carpeta\n\
                 plana de archivos, sin subcarpetas.",
                carpeta.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let firma = match artefactos::firmar(sumas.as_bytes(), &bytes) {
        Ok(firma) => firma,
        Err(error) => {
            eprintln!("No se pudo firmar: {error}");
            return ExitCode::FAILURE;
        }
    };
    for (nombre, contenido) in [
        (artefactos::SUMAS, sumas.as_bytes()),
        (artefactos::FIRMA, firma.as_slice()),
    ] {
        if let Err(error) = std::fs::write(carpeta.join(nombre), contenido) {
            eprintln!("No se pudo escribir {nombre}: {error}");
            return ExitCode::FAILURE;
        }
    }
    println!(
        "Firmados {} archivos de {}.",
        sumas.lines().count(),
        carpeta.display()
    );
    ExitCode::SUCCESS
}
