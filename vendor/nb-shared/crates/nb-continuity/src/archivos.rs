//! Envío de archivos por bloques con verificación SHA-256 de extremo a extremo.
//!
//! El emisor ofrece (`FileOffer`), el receptor acepta (`FileAccept`) y el emisor manda bloques
//! numerados de [`archivos::BLOQUE`] bytes en base64. El receptor escribe en un `.part` dentro de su
//! carpeta de descargas, exige orden estricto y, al terminar, compara tamaño y huella antes de
//! renombrar a un nombre libre. Nada se escribe fuera de la carpeta elegida.

use crate::{Error, Mensaje, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

/// Tamaño de bloque: cabe holgadamente en el cuerpo máximo de NB Mesh tras base64.
pub const BLOQUE: usize = 24 * 1024;
/// Límite por archivo (4 GiB).
pub const TAMANO_MAXIMO: u64 = 4 * 1024 * 1024 * 1024;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Identificador aleatorio de transferencia (32 hex).
///
/// # Errors
///
/// [`Error::Sistema`] si el generador del sistema no responde.
pub fn nuevo_id() -> Result<String> {
    let mut b = [0_u8; 16];
    getrandom::fill(&mut b).map_err(|_| Error::Sistema)?;
    Ok(hex(&b))
}

/// Deja solo el último componente del nombre, sin separadores, controles ni nombres reservados.
pub fn nombre_seguro(nombre: &str) -> String {
    let base = nombre.rsplit(['/', '\\']).next().unwrap_or_default();
    let limpio: String = base
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect();
    let limpio = limpio.trim().trim_matches('.').trim();
    let reservado = {
        let raiz = limpio
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        matches!(raiz.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ((raiz.starts_with("COM") || raiz.starts_with("LPT")) && raiz.len() == 4)
    };
    if limpio.is_empty() || reservado {
        return "archivo".into();
    }
    limpio.chars().take(180).collect()
}

/// Primer nombre libre en `dir`: `foto.jpg`, `foto (1).jpg`, `foto (2).jpg`…
pub fn ruta_libre(dir: &Path, nombre: &str) -> PathBuf {
    let candidato = dir.join(nombre);
    if !candidato.exists() {
        return candidato;
    }
    let (raiz, ext) = match nombre.rfind('.') {
        Some(i) if i > 0 => (&nombre[..i], &nombre[i..]),
        _ => (nombre, ""),
    };
    (1..10_000)
        .map(|n| dir.join(format!("{raiz} ({n}){ext}")))
        .find(|p| !p.exists())
        .unwrap_or_else(|| dir.join(format!("{raiz}-{}{ext}", nuevo_id().unwrap_or_default())))
}

/// Lado emisor: calcula la huella al ofrecer y luego entrega los bloques en orden.
pub struct Emisor {
    pub id: String,
    archivo: File,
    pub tamano: u64,
    siguiente: u32,
    terminado: bool,
}

impl Emisor {
    /// Abre `ruta`, calcula su SHA-256 y devuelve el emisor y el mensaje de oferta.
    ///
    /// # Errors
    ///
    /// [`Error::Archivo`] si no se puede leer; [`Error::Limite`] si supera [`TAMANO_MAXIMO`].
    pub fn abrir(ruta: &Path) -> Result<(Self, Mensaje)> {
        let mut archivo = File::open(ruta).map_err(|_| Error::Archivo)?;
        let tamano = archivo.metadata().map_err(|_| Error::Archivo)?.len();
        if tamano > TAMANO_MAXIMO {
            return Err(Error::Limite);
        }
        let mut h = Sha256::new();
        let mut buf = vec![0_u8; 64 * 1024];
        loop {
            let n = archivo.read(&mut buf).map_err(|_| Error::Archivo)?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
        }
        archivo
            .seek(SeekFrom::Start(0))
            .map_err(|_| Error::Archivo)?;
        let id = nuevo_id()?;
        let nombre = nombre_seguro(
            &ruta
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        let oferta = Mensaje::FileOffer {
            id: id.clone(),
            name: nombre,
            size: tamano,
            sha256: hex(&h.finalize()),
            dest: None,
        };
        Ok((
            Self {
                id,
                archivo,
                tamano,
                siguiente: 0,
                terminado: false,
            },
            oferta,
        ))
    }

    /// Siguiente bloque, o `FileDone` cuando ya no quedan.
    ///
    /// # Errors
    ///
    /// [`Error::Archivo`] si la lectura falla.
    pub fn siguiente(&mut self) -> Result<Option<Mensaje>> {
        if self.terminado {
            return Ok(None);
        }
        let mut buf = vec![0_u8; BLOQUE];
        let mut leidos = 0;
        while leidos < BLOQUE {
            let n = self
                .archivo
                .read(&mut buf[leidos..])
                .map_err(|_| Error::Archivo)?;
            if n == 0 {
                break;
            }
            leidos += n;
        }
        if leidos == 0 {
            self.terminado = true;
            return Ok(Some(Mensaje::FileDone {
                id: self.id.clone(),
            }));
        }
        buf.truncate(leidos);
        let index = self.siguiente;
        self.siguiente += 1;
        Ok(Some(Mensaje::FileChunk {
            id: self.id.clone(),
            index,
            data: STANDARD.encode(&buf),
        }))
    }

    /// Fracción enviada, de 0 a 1.
    pub fn progreso(&self) -> f64 {
        if self.tamano == 0 {
            return 1.0;
        }
        ((u64::from(self.siguiente) * BLOQUE as u64) as f64 / self.tamano as f64).min(1.0)
    }
}

/// Lado receptor de una oferta aceptada.
pub struct Receptor {
    pub id: String,
    pub nombre: String,
    pub tamano: u64,
    sha256: String,
    dir: PathBuf,
    parcial: PathBuf,
    archivo: Option<File>,
    hash: Sha256,
    recibido: u64,
    siguiente: u32,
}

impl Receptor {
    /// Prepara la recepción de `oferta` en `dir`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalido`] si la oferta no es válida; [`Error::Archivo`] si no se puede crear
    /// el temporal.
    pub fn nuevo(dir: &Path, oferta: &Mensaje) -> Result<Self> {
        oferta.validar()?;
        let Mensaje::FileOffer {
            id,
            name,
            size,
            sha256,
            ..
        } = oferta
        else {
            return Err(Error::Invalido);
        };
        fs::create_dir_all(dir).map_err(|_| Error::Archivo)?;
        let nombre = nombre_seguro(name);
        let parcial = dir.join(format!(".{id}.part"));
        let archivo = File::create(&parcial).map_err(|_| Error::Archivo)?;
        Ok(Self {
            id: id.clone(),
            nombre,
            tamano: *size,
            sha256: sha256.to_ascii_lowercase(),
            dir: dir.to_owned(),
            parcial,
            archivo: Some(archivo),
            hash: Sha256::new(),
            recibido: 0,
            siguiente: 0,
        })
    }

    /// Escribe un bloque; exige orden estricto y no superar el tamaño anunciado.
    ///
    /// # Errors
    ///
    /// [`Error::Invalido`] ante orden, base64 o tamaño incorrectos; [`Error::Archivo`] al escribir.
    pub fn bloque(&mut self, index: u32, data: &str) -> Result<()> {
        if index != self.siguiente {
            return Err(Error::Invalido);
        }
        let bytes = STANDARD.decode(data).map_err(|_| Error::Invalido)?;
        if bytes.len() > BLOQUE || self.recibido + bytes.len() as u64 > self.tamano {
            return Err(Error::Invalido);
        }
        self.archivo
            .as_mut()
            .ok_or(Error::Invalido)?
            .write_all(&bytes)
            .map_err(|_| Error::Archivo)?;
        self.hash.update(&bytes);
        self.recibido += bytes.len() as u64;
        self.siguiente += 1;
        Ok(())
    }

    /// Fracción recibida, de 0 a 1.
    pub fn progreso(&self) -> f64 {
        if self.tamano == 0 {
            1.0
        } else {
            self.recibido as f64 / self.tamano as f64
        }
    }

    /// Comprueba tamaño y huella y mueve el archivo a su nombre definitivo.
    ///
    /// # Errors
    ///
    /// [`Error::Integridad`] si no coincide; el temporal se borra.
    pub fn terminar(mut self) -> Result<PathBuf> {
        let archivo = self.archivo.take().ok_or(Error::Invalido)?;
        archivo.sync_all().map_err(|_| Error::Archivo)?;
        drop(archivo);
        let huella = hex(&std::mem::take(&mut self.hash).finalize());
        if self.recibido != self.tamano || huella != self.sha256 {
            let _ = fs::remove_file(&self.parcial);
            return Err(Error::Integridad);
        }
        let destino = ruta_libre(&self.dir, &self.nombre);
        fs::rename(&self.parcial, &destino).map_err(|_| Error::Archivo)?;
        Ok(destino)
    }
}

impl Drop for Receptor {
    fn drop(&mut self) {
        // Una transferencia cancelada o abandonada no deja restos.
        if self.archivo.is_some() {
            let _ = fs::remove_file(&self.parcial);
        }
    }
}
