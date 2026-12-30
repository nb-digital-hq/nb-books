//! Buzón del tablero de NB Hub: instantáneas que publica cada app y órdenes que recibe.
//!
//! Cada app escribe su propia instantánea (`<carpeta>/<app>.json`) cuando cambia algo que
//! merece verse en el tablero (reproducción, lectura, metas, saldos) y vigila su buzón de
//! órdenes (`<carpeta>/<app>.orden.json`). NB Hub nunca abre bases privadas: solo lee lo que la
//! app decidió publicar y deja órdenes que la app valida y ejecuta (o ignora). La carpeta es
//! por usuario y, en Unix, solo legible por él. Escrituras atómicas (temporal + renombrado).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Carpeta del buzón: junto a la ruta única de modelos, en `.../nb-digital/tablero`.
/// `NB_TABLERO_DIR` la sustituye (pruebas, instalaciones portátiles).
pub fn carpeta() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("NB_TABLERO_DIR").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(|b| PathBuf::from(b).join("NB Digital").join("tablero"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("NB Digital")
                .join("tablero")
        })
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
            })
            .map(|b| b.join("nb-digital").join("tablero"))
    }
}

/// Lo que una app publica para el tablero.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Instantanea {
    pub app: String,
    pub revision: u64,
    pub actualizado: u64,
    /// Datos propios de la app; el esquema de cada una está en el contrato de integración.
    pub datos: serde_json::Value,
    /// Acciones que la app acepta por el buzón (`alternar`, `siguiente`, `abrir`…).
    #[serde(default)]
    pub acciones: Vec<String>,
}

/// Orden que NB Hub deja a una app.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Orden {
    pub id: String,
    pub accion: String,
    #[serde(default)]
    pub argumento: Option<serde_json::Value>,
    pub creada: u64,
}

/// Errores del buzón.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("BOARD_INVALID")]
    Invalido,
    #[error("BOARD_IO")]
    Io,
    #[error("BOARD_UNAVAILABLE")]
    SinCarpeta,
}

/// Tamaño máximo de cada archivo del buzón (instantánea, orden, consulta o resultados).
pub const MAX_BYTES: u64 = 256 * 1024;

fn app_valida(app: &str) -> bool {
    matches!(
        app,
        "nb.sound"
            | "nb.books"
            | "nb.selfcare"
            | "nb.capital"
            | "nb.vault"
            | "nb.memory"
            | "nb.hub"
    )
}

fn escribir(ruta: &Path, bytes: &[u8]) -> Result<(), Error> {
    let dir = ruta.parent().ok_or(Error::Io)?;
    std::fs::create_dir_all(dir).map_err(|_| Error::Io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    let tmp = ruta.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, bytes).map_err(|_| Error::Io)?;
    std::fs::rename(&tmp, ruta).map_err(|_| Error::Io)
}

fn leer(ruta: &Path) -> Option<Vec<u8>> {
    let m = std::fs::metadata(ruta).ok()?;
    (m.is_file() && m.len() <= MAX_BYTES).then(|| std::fs::read(ruta).ok())?
}

/// Publica (lado app) la instantánea en `dir`.
///
/// # Errors
///
/// [`Error::Invalido`] si la app no es de la suite o excede el tamaño; [`Error::Io`] al escribir.
pub fn publicar(dir: &Path, i: &Instantanea) -> Result<(), Error> {
    if !app_valida(&i.app) || i.acciones.len() > 16 {
        return Err(Error::Invalido);
    }
    let b = serde_json::to_vec(i).map_err(|_| Error::Invalido)?;
    if b.len() as u64 > MAX_BYTES {
        return Err(Error::Invalido);
    }
    escribir(&dir.join(format!("{}.json", i.app)), &b)
}

/// Lee (lado NB Hub) todas las instantáneas válidas de `dir`, ignorando las corruptas.
pub fn leer_todas(dir: &Path) -> Vec<Instantanea> {
    let mut v: Vec<Instantanea> = std::fs::read_dir(dir)
        .map(|it| {
            it.flatten()
                .filter_map(|e| {
                    let nombre = e.file_name().to_string_lossy().into_owned();
                    let app = nombre.strip_suffix(".json")?;
                    if !app_valida(app) {
                        return None;
                    }
                    let i: Instantanea = serde_json::from_slice(&leer(&e.path())?).ok()?;
                    (i.app == app).then_some(i)
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| a.app.cmp(&b.app));
    v
}

/// Deja (lado NB Hub) una orden en el buzón de la app. Solo acciones que la app anunció.
///
/// # Errors
///
/// [`Error::Invalido`] si la app no publica esa acción; [`Error::Io`] al escribir.
pub fn ordenar(dir: &Path, app: &str, orden: &Orden) -> Result<(), Error> {
    let anunciada = leer_todas(dir)
        .into_iter()
        .any(|i| i.app == app && i.acciones.iter().any(|a| a == &orden.accion));
    if !app_valida(app) || !anunciada || orden.id.is_empty() || orden.id.len() > 64 {
        return Err(Error::Invalido);
    }
    let b = serde_json::to_vec(orden).map_err(|_| Error::Invalido)?;
    escribir(&dir.join(format!("{app}.orden.json")), &b)
}

/// Retira (lado app) la orden pendiente, si la hay; el archivo se borra al leerlo.
pub fn tomar_orden(dir: &Path, app: &str) -> Option<Orden> {
    let ruta = dir.join(format!("{app}.orden.json"));
    let b = leer(&ruta)?;
    let _ = std::fs::remove_file(&ruta);
    serde_json::from_slice(&b).ok()
}
