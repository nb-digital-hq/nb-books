//! Señal de instalación de las apps de la suite (mecanismo oficial junto al registro de NB Hub).
//!
//! Al arrancar, cada app escribe `<carpeta_suite>/apps/<id>.json` con
//! `{esquema: 1, app, version, ejecutable, actualizado}`. Otra app o NB Hub la consideran
//! instalada solo si el archivo es válido, su `app` coincide con el nombre y `ejecutable`
//! existe en disco: al desinstalar, el binario desaparece y la señal cae sola aunque el
//! archivo quede huérfano. Si NB Hub administra la instalación, su registro de distribución
//! sigue siendo la fuente primaria; la señal sirve para instalaciones externas.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Apps de la suite que publican señal de instalación.
pub const APPS: [&str; 7] = [
    "nb.hub",
    "nb.sound",
    "nb.books",
    "nb.selfcare",
    "nb.capital",
    "nb.vault",
    "nb.memory",
];
const MAX_BYTES: u64 = 16 * 1024;

/// Contenido de `apps/<id>.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Presencia {
    pub esquema: u32,
    pub app: String,
    pub version: String,
    pub ejecutable: PathBuf,
    pub actualizado: u64,
}

/// Carpeta común de la suite (`…/nb-digital`): `XDG_DATA_HOME` o `~/.local/share` en Linux,
/// `%LOCALAPPDATA%` en Windows y `~/Library/Application Support` en macOS.
/// `NB_SUITE_DIR` la sustituye (pruebas, instalaciones portátiles).
pub fn carpeta_suite() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("NB_SUITE_DIR").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library").join("Application Support"));
    #[cfg(not(any(windows, target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        });
    base.filter(|p| p.is_absolute())
        .map(|b| b.join("nb-digital"))
}

/// Publica (lado app) la señal en `base/apps/<app>.json` con escritura atómica.
///
/// # Errors
///
/// `InvalidInput` si la app no es de la suite o la ruta no es absoluta; el error de E/S al escribir.
pub fn anunciar_en(
    base: &Path,
    app: &str,
    version: &str,
    ejecutable: &Path,
) -> std::io::Result<()> {
    if !APPS.contains(&app) || !ejecutable.is_absolute() || version.len() > 64 {
        return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
    }
    let p = Presencia {
        esquema: 1,
        app: app.to_owned(),
        version: version.to_owned(),
        ejecutable: ejecutable.to_owned(),
        actualizado: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    };
    let dir = base.join("apps");
    std::fs::create_dir_all(&dir)?;
    let destino = dir.join(format!("{app}.json"));
    let tmp = dir.join(format!("{app}.json.tmp{}", std::process::id()));
    std::fs::write(
        &tmp,
        serde_json::to_vec_pretty(&p).map_err(std::io::Error::other)?,
    )?;
    std::fs::rename(&tmp, destino)
}

/// Lee la señal de `app` en `base`; `None` si falta, es inválida o su ejecutable ya no existe.
pub fn leer_en(base: &Path, app: &str) -> Option<Presencia> {
    if !APPS.contains(&app) {
        return None;
    }
    let ruta = base.join("apps").join(format!("{app}.json"));
    let m = std::fs::symlink_metadata(&ruta).ok()?;
    if !m.is_file() || m.len() > MAX_BYTES {
        return None;
    }
    let p: Presencia = serde_json::from_slice(&std::fs::read(&ruta).ok()?).ok()?;
    (p.esquema == 1 && p.app == app && p.ejecutable.is_absolute() && p.ejecutable.is_file())
        .then_some(p)
}

/// [`leer_en`] sobre [`carpeta_suite`].
pub fn leer(app: &str) -> Option<Presencia> {
    leer_en(&carpeta_suite()?, app)
}
