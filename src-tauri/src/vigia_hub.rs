//! Mantiene NB Hub en segundo plano mientras esta app está abierta.
//!
//! Igual que un lanzador de juegos: si el Hub está instalado y no corre, se
//! arranca sin ventana; si alguien lo mata, se vuelve a arrancar. Solo se
//! respeta un cierre hecho desde el menú del propio Hub. Sin Hub instalado no
//! hace nada: la app funciona completa por su cuenta.
//!
//! El acuerdo con el Hub vive en una carpeta compartida (ver `presencia.rs`
//! en NB Hub): `hub.lock` bloqueado mientras vive, `hub-ruta` con su
//! ejecutable, `salida-voluntaria` y `actualizando`.
use std::{
    fs::{OpenOptions, TryLockError},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime},
};

const SEGUNDO_PLANO: &str = "--segundo-plano";
const INTERVALO: Duration = Duration::from_secs(4);
/// Tras arrancarlo, margen para que tome su cerrojo antes de reintentar.
const GRACIA: Duration = Duration::from_secs(20);
/// Una actualización más larga que esto se considera abandonada.
const ACTUALIZACION_MAXIMA: Duration = Duration::from_secs(180);

fn carpeta() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    base.filter(|p| p.is_absolute())
        .map(|b| b.join("nb-digital").join("hub"))
}

/// El Hub vive si mantiene su cerrojo. Sin archivo, nunca arrancó.
fn vivo(dir: &Path) -> bool {
    let Ok(archivo) = OpenOptions::new().write(true).open(dir.join("hub.lock")) else {
        return false;
    };
    match archivo.try_lock() {
        Ok(()) => {
            let _ = archivo.unlock();
            false
        }
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(_)) => false,
    }
}

fn modificado(ruta: &Path) -> Option<SystemTime> {
    std::fs::metadata(ruta).and_then(|m| m.modified()).ok()
}

/// Ubicaciones habituales del Hub si nunca dejó su ruta.
fn conocidas() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(target_os = "windows")]
    {
        for var in ["LOCALAPPDATA", "ProgramFiles"] {
            if let Some(base) = std::env::var_os(var) {
                let base = PathBuf::from(base);
                for sub in [
                    PathBuf::from("NB Hub"),
                    PathBuf::from("Programs").join("NB Hub"),
                ] {
                    for nombre in ["NB Hub.exe", "nb-hub.exe", "nb-hub-desktop.exe"] {
                        v.push(base.join(&sub).join(nombre));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        for nombre in ["nb-hub", "nb-hub-desktop", "NB Hub"] {
            v.push(PathBuf::from("/Applications/NB Hub.app/Contents/MacOS").join(nombre));
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        for nombre in ["nb-hub", "nb-hub-desktop"] {
            v.push(PathBuf::from("/usr/bin").join(nombre));
            if let Some(h) = std::env::var_os("HOME") {
                v.push(PathBuf::from(h).join(".local/bin").join(nombre));
            }
        }
    }
    v
}

fn ejecutable(dir: &Path) -> Option<PathBuf> {
    let anotada = std::fs::read(dir.join("hub-ruta"))
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|s| PathBuf::from(s.trim()));
    anotada
        .into_iter()
        .chain(conocidas())
        .find(|p| p.is_absolute() && p.is_file())
}

fn arrancar(exe: &Path) -> Option<Child> {
    let mut orden = Command::new(exe);
    orden
        .arg(SEGUNDO_PLANO)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        // Su propio grupo: cerrar esta app no arrastra al Hub.
        use std::os::unix::process::CommandExt;
        orden.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        orden.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    orden.spawn().ok()
}

/// Qué hacer en cada vuelta, separado para poder probarlo.
#[derive(Debug, PartialEq, Eq)]
enum Paso {
    Nada,
    Arrancar,
}

fn decidir(
    vivo: bool,
    inicio: SystemTime,
    salida: Option<SystemTime>,
    actualizando: Option<SystemTime>,
    ahora: SystemTime,
) -> Paso {
    if vivo {
        return Paso::Nada;
    }
    // Lo cerró a propósito después de abrir esta app: se respeta.
    if salida.is_some_and(|t| t >= inicio) {
        return Paso::Nada;
    }
    if actualizando
        .and_then(|t| ahora.duration_since(t).ok())
        .is_some_and(|edad| edad < ACTUALIZACION_MAXIMA)
    {
        return Paso::Nada;
    }
    Paso::Arrancar
}

/// Arranca la vigilancia. No hace nada en pruebas ni con `NB_SIN_HUB`.
pub fn iniciar(variable_de_prueba: &str) {
    if std::env::var_os(variable_de_prueba).is_some() || std::env::var_os("NB_SIN_HUB").is_some() {
        return;
    }
    let inicio = SystemTime::now();
    let _ = std::thread::Builder::new()
        .name("vigia-hub".into())
        .spawn(move || {
            let mut hijo: Option<Child> = None;
            let mut ultimo: Option<Instant> = None;
            loop {
                // Recoge al Hub que arrancamos si terminó, para no dejar restos.
                if hijo
                    .as_mut()
                    .is_some_and(|h| !matches!(h.try_wait(), Ok(None)))
                {
                    hijo = None;
                }
                if let Some(dir) = carpeta() {
                    let paso = decidir(
                        vivo(&dir),
                        inicio,
                        modificado(&dir.join("salida-voluntaria")),
                        modificado(&dir.join("actualizando")),
                        SystemTime::now(),
                    );
                    let en_gracia = ultimo.is_some_and(|t| t.elapsed() < GRACIA);
                    let exe = (paso == Paso::Arrancar && !en_gracia)
                        .then(|| ejecutable(&dir))
                        .flatten();
                    if let Some(exe) = exe {
                        tracing::info!("NB Hub no está activo; se arranca en segundo plano");
                        ultimo = Some(Instant::now());
                        if let Some(nuevo) = arrancar(&exe) {
                            hijo = Some(nuevo);
                        }
                    }
                }
                std::thread::sleep(INTERVALO);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(s)
    }

    #[test]
    fn con_el_hub_vivo_no_hace_nada() {
        assert_eq!(decidir(true, t(100), None, None, t(200)), Paso::Nada);
    }

    #[test]
    fn si_lo_matan_lo_vuelve_a_arrancar() {
        assert_eq!(decidir(false, t(100), None, None, t(200)), Paso::Arrancar);
        // Una salida voluntaria de antes de abrir la app no cuenta.
        assert_eq!(
            decidir(false, t(100), Some(t(50)), None, t(200)),
            Paso::Arrancar
        );
    }

    #[test]
    fn respeta_el_cierre_desde_el_menu_del_hub() {
        assert_eq!(
            decidir(false, t(100), Some(t(150)), None, t(200)),
            Paso::Nada
        );
    }

    #[test]
    fn espera_a_una_actualizacion_pero_no_para_siempre() {
        assert_eq!(
            decidir(false, t(100), None, Some(t(190)), t(200)),
            Paso::Nada
        );
        assert_eq!(
            decidir(false, t(100), None, Some(t(0)), t(1000)),
            Paso::Arrancar
        );
    }

    #[test]
    fn el_cerrojo_distingue_vivo_de_muerto() {
        let dir = std::env::temp_dir().join(format!("nb-vigia-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!vivo(&dir));
        let hub: std::fs::File = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join("hub.lock"))
            .unwrap();
        assert!(!vivo(&dir));
        hub.lock().unwrap();
        assert!(vivo(&dir));
        drop(hub);
        assert!(!vivo(&dir));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
