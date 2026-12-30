//! Copias `.nbbackup` automáticas: frecuencia, nombres, rotación y ejecución.
//!
//! La app propietaria entrega su exportación (nunca su base privada) y una carpeta de destino
//! elegida por la persona; este módulo decide si toca copia, la cifra con la Llave Soberana,
//! la guarda con un nombre ordenable y conserva solo las `conservar` más recientes de esa app.
//! Lo puede incluir cada app por separado (característica `copias` de `nb-suite`) o
//! delegarlo en NB Hub; el formato y la política son los mismos.

use crate::{Error, Result, SovereignKey};
use crate::{ExportKind, Manifest as BackupManifest};
use std::path::{Path, PathBuf};

/// Frecuencia de copia automática.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Frecuencia {
    Desactivada,
    Diaria,
    Semanal,
    Mensual,
}

impl Frecuencia {
    /// Intervalo mínimo entre copias, en segundos.
    pub fn segundos(self) -> Option<u64> {
        match self {
            Self::Desactivada => None,
            Self::Diaria => Some(86_400),
            Self::Semanal => Some(7 * 86_400),
            Self::Mensual => Some(30 * 86_400),
        }
    }
}

/// Política de una app.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Politica {
    pub app: String,
    pub frecuencia: Frecuencia,
    pub destino: PathBuf,
    /// Copias que se conservan por app (1–365).
    pub conservar: u16,
}

/// Indica si corresponde copia con la política y la marca de la última (segundos UNIX).
pub fn toca(politica: &Politica, ultima: Option<u64>, ahora: u64) -> bool {
    match (politica.frecuencia.segundos(), ultima) {
        (None, _) => false,
        (Some(_), None) => true,
        // Un reloj que retrocede no bloquea las copias para siempre.
        (Some(_), Some(u)) if u > ahora => true,
        (Some(s), Some(u)) => ahora - u >= s,
    }
}

fn app_valida(app: &str) -> bool {
    matches!(
        app,
        "nb.hub"
            | "nb.sound"
            | "nb.books"
            | "nb.selfcare"
            | "nb.capital"
            | "nb.vault"
            | "nb.memory"
    )
}

/// Nombre ordenable cronológicamente: `nb.sound-20261221T153000Z.nbbackup`.
pub fn nombre(app: &str, ahora: u64) -> String {
    let (y, mo, d, h, mi, s) = civil(ahora);
    format!("{app}-{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z.nbbackup")
}

/// Fecha civil UTC desde segundos UNIX (algoritmo de días civiles de Howard Hinnant).
fn civil(t: u64) -> (i64, u32, u32, u32, u32, u32) {
    let dias = (t / 86_400) as i64;
    let resto = t % 86_400;
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (
        y,
        m,
        d,
        (resto / 3600) as u32,
        ((resto % 3600) / 60) as u32,
        (resto % 60) as u32,
    )
}

/// Copias existentes de una app en el destino, de la más antigua a la más reciente.
pub fn existentes(destino: &Path, app: &str) -> Vec<PathBuf> {
    let prefijo = format!("{app}-");
    let mut v: Vec<PathBuf> = std::fs::read_dir(destino)
        .map(|it| {
            it.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                        n.starts_with(&prefijo)
                            && n.ends_with(".nbbackup")
                            && n.len() == prefijo.len() + 25
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Borra las copias sobrantes de la app y devuelve las rutas eliminadas.
///
/// # Errors
///
/// [`Error::Io`] si no se puede borrar una copia sobrante.
pub fn rotar(destino: &Path, app: &str, conservar: u16) -> Result<Vec<PathBuf>> {
    let lista = existentes(destino, app);
    let sobran = lista.len().saturating_sub(usize::from(conservar.max(1)));
    let mut borradas = vec![];
    for p in lista.into_iter().take(sobran) {
        std::fs::remove_file(&p).map_err(|_| Error::Io)?;
        borradas.push(p);
    }
    Ok(borradas)
}

/// Ejecuta una copia automática si corresponde: cifra, guarda y rota.
///
/// Devuelve `None` si aún no toca. La última marca se deduce de la copia más reciente del
/// destino, así no hace falta estado aparte y una carpeta movida sigue funcionando.
///
/// # Errors
///
/// [`Error::Format`] ante política inválida y los errores de [`crate::create`] o de rotación.
pub fn ejecutar(
    clave: &SovereignKey,
    politica: &Politica,
    exportacion: &Path,
    ahora: u64,
    ultima: Option<u64>,
) -> Result<Option<(PathBuf, BackupManifest)>> {
    if !app_valida(&politica.app) || !(1..=365).contains(&politica.conservar) {
        return Err(Error::Format);
    }
    if !toca(politica, ultima, ahora) {
        return Ok(None);
    }
    std::fs::create_dir_all(&politica.destino).map_err(|_| Error::Io)?;
    let mut destino = politica.destino.join(nombre(&politica.app, ahora));
    if destino.exists() {
        destino = politica.destino.join(nombre(&politica.app, ahora + 1));
    }
    let manifiesto = crate::create(
        clave,
        exportacion,
        &destino,
        &politica.app,
        ExportKind::UserExport,
        None,
    )?;
    rotar(&politica.destino, &politica.app, politica.conservar)?;
    Ok(Some((destino, manifiesto)))
}
