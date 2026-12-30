//! Copias automáticas portables de la biblioteca de NB Books.
//!
//! Usa [`crate::portability::export`] y [`crate::portability::write_json`] en formato `.nbbooks`
//! con retención acotada de las últimas copias automáticas. Nunca toca claves ni el servidor móvil.

use std::path::{Path, PathBuf};

use serde::Serialize;
use ts_rs::TS;

use crate::db::{self, Database};
use crate::error::{NbError, NbResult};
use crate::paths::AppPaths;
use crate::settings::{self, SettingKey, SettingValue};

/// Frecuencias admitidas en Ajustes y en el enlace con NB Hub: nunca, diaria, semanal y mensual.
pub const FRECUENCIAS: [u32; 4] = [0, 1, 7, 30];

/// Copias automáticas conservadas en la carpeta elegida.
const RETENCION_MAXIMA: usize = 3;
const PREFIJO_COPIA: &str = "nb-books-auto-";
const EXTENSION_COPIA: &str = ".nbbooks";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoCopia {
    /// `0` significa desactivadas.
    pub cada_dias: u32,
    /// Solo el nombre visible de la carpeta en disco, nunca la ruta completa.
    pub carpeta: Option<String>,
    /// Fecha ISO 8601 UTC de la última copia automática registrada.
    pub ultima: Option<String>,
    /// Si las próximas copias salen cifradas como `.nbbackup` con la Llave Soberana.
    pub cifrada: bool,
}

fn cifrada() -> bool {
    #[cfg(feature = "suite-copias")]
    {
        crate::suite::copias::hay_llave()
    }
    #[cfg(not(feature = "suite-copias"))]
    {
        false
    }
}

/// Lee la frecuencia efectiva desde una conexión ya abierta.
pub(crate) fn leer_frecuencia(conn: &rusqlite::Connection) -> NbResult<u32> {
    match settings::get(conn, SettingKey::BackupFrequency)? {
        SettingValue::Number(n) if n >= 0.0 && n.fract() == 0.0 => {
            Ok(u32::try_from(n as u64).unwrap_or(0))
        }
        _ => Ok(0),
    }
}

/// Guarda la frecuencia dentro de la misma transacción de revisión del recurso.
pub(crate) fn fijar_frecuencia_en(tx: &rusqlite::Transaction<'_>, cada_dias: u32) -> NbResult<()> {
    if !FRECUENCIAS.contains(&cada_dias) {
        return Err(NbError::Internal);
    }
    settings::set(
        tx,
        SettingKey::BackupFrequency,
        &SettingValue::Number(f64::from(cada_dias)),
    )
}

/// Estado visible para Ajustes (solo nombre de carpeta, nunca ruta entera).
pub fn estado(db: &Database, paths: &AppPaths) -> NbResult<EstadoCopia> {
    let conn = db.connection()?;
    let cada_dias = leer_frecuencia(&conn)?;
    let carpeta_guardada = match settings::get(&conn, SettingKey::BackupFolder)? {
        SettingValue::Text(ruta) if !ruta.trim().is_empty() => Some(PathBuf::from(ruta)),
        _ => None,
    };
    let carpeta = carpeta_guardada
        .as_deref()
        .filter(|p| p.is_dir())
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .or_else(|| {
            Some(
                carpeta_por_defecto(paths)
                    .file_name()?
                    .to_string_lossy()
                    .into_owned(),
            )
        });
    let ultima = match settings::get(&conn, SettingKey::BackupLastAt)? {
        SettingValue::Text(marca) if !marca.trim().is_empty() => Some(marca),
        _ => None,
    };
    Ok(EstadoCopia {
        cada_dias,
        carpeta,
        ultima,
        cifrada: cifrada(),
    })
}

/// Fija la carpeta elegida por el usuario (ya canonicalizada fuera de datos privados).
pub fn fijar_carpeta(db: &Database, carpeta: &Path) -> NbResult<()> {
    if !carpeta.is_dir() {
        return Err(NbError::PathNotAllowed);
    }
    let conn = db.connection()?;
    settings::set(
        &conn,
        SettingKey::BackupFolder,
        &SettingValue::Text(carpeta.to_string_lossy().into_owned()),
    )
}

fn carpeta_por_defecto(paths: &AppPaths) -> PathBuf {
    paths.data.join("respaldos")
}

fn carpeta_activa(conn: &rusqlite::Connection, paths: &AppPaths) -> PathBuf {
    match settings::get(conn, SettingKey::BackupFolder) {
        Ok(SettingValue::Text(ruta)) if !ruta.trim().is_empty() => {
            let elegida = PathBuf::from(ruta);
            if elegida.is_dir() {
                return elegida;
            }
        }
        _ => {}
    }
    carpeta_por_defecto(paths)
}

fn vencida(cada_dias: u32, segundos_desde_ultima: Option<i64>) -> bool {
    if cada_dias == 0 {
        return false;
    }
    match segundos_desde_ultima {
        None => true,
        Some(seg) => seg >= i64::from(cada_dias) * 86_400,
    }
}

fn segundos_desde(conn: &rusqlite::Connection, iso: &str) -> Option<i64> {
    conn.query_row(
        "SELECT CAST((julianday('now') - julianday(?1)) * 86400 AS INTEGER)",
        [iso],
        |row| row.get::<_, Option<i64>>(0),
    )
    .ok()
    .flatten()
}

/// Ejecuta una copia automática portable si la frecuencia lo requiere y venció el plazo.
pub fn automatica_si_toca(db: &Database, paths: &AppPaths) -> NbResult<bool> {
    let mut conn = db.connection()?;
    let cada_dias = leer_frecuencia(&conn)?;
    if cada_dias == 0 {
        return Ok(false);
    }
    let ultima = match settings::get(&conn, SettingKey::BackupLastAt)? {
        SettingValue::Text(marca) if !marca.trim().is_empty() => Some(marca),
        _ => None,
    };
    let transcurrido = ultima.as_deref().and_then(|u| segundos_desde(&conn, u));
    if !vencida(cada_dias, transcurrido) {
        return Ok(false);
    }
    let destino_carpeta = carpeta_activa(&conn, paths);
    std::fs::create_dir_all(&destino_carpeta).map_err(|_| NbError::StorageFailure)?;
    let marca_archivo: String = conn
        .query_row("SELECT strftime('%Y%m%dT%H%M%SZ', 'now')", [], |row| {
            row.get(0)
        })
        .map_err(|_| NbError::StorageFailure)?;
    let marca_iso: String = conn
        .query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now')", [], |row| {
            row.get(0)
        })
        .map_err(|_| NbError::StorageFailure)?;

    let lectura = db::read_snapshot(&mut conn)?;
    let exportacion = crate::portability::export(&lectura)?;
    drop(lectura);
    drop(conn);

    // Con la Llave Soberana cargada, la copia sale cifrada como `.nbbackup` (módulo `copias`
    // de NB Hub). La exportación en claro solo existe un instante en la caché propia.
    #[cfg(feature = "suite-copias")]
    let cifrada = if crate::suite::copias::hay_llave() {
        let _ = std::fs::create_dir_all(&paths.cache);
        let plano = paths
            .cache
            .join(format!(".{PREFIJO_COPIA}{marca_archivo}.cifrando"));
        let resultado = crate::portability::write_json(&exportacion, &plano).and_then(|()| {
            crate::suite::copias::cifrar(&plano, &destino_carpeta, cada_dias, crate::suite::ahora())
        });
        let _ = std::fs::remove_file(&plano);
        resultado?.is_some()
    } else {
        false
    };
    #[cfg(not(feature = "suite-copias"))]
    let cifrada = false;

    if !cifrada {
        let archivo =
            destino_carpeta.join(format!("{PREFIJO_COPIA}{marca_archivo}{EXTENSION_COPIA}"));
        crate::portability::write_json(&exportacion, &archivo)?;
        podar_antiguas(&destino_carpeta);
    }

    let conn = db.connection()?;
    settings::set(
        &conn,
        SettingKey::BackupLastAt,
        &SettingValue::Text(marca_iso),
    )?;
    tracing::info!(
        documentos = exportacion.files.len(),
        cifrada,
        "copia automática de biblioteca creada"
    );
    Ok(true)
}

fn podar_antiguas(carpeta: &Path) {
    let Ok(entradas) = std::fs::read_dir(carpeta) else {
        return;
    };
    let mut nombres: Vec<PathBuf> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(PREFIJO_COPIA) && n.ends_with(EXTENSION_COPIA))
        })
        .collect();
    nombres.sort();
    while nombres.len() > RETENCION_MAXIMA {
        let vieja = nombres.remove(0);
        let _ = std::fs::remove_file(vieja);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn vencimiento_y_poda_funcionan_con_precision() {
        assert!(!vencida(0, None));
        assert!(!vencida(0, Some(999_999)));
        assert!(vencida(7, None));
        assert!(!vencida(7, Some(7 * 86_400 - 1)));
        assert!(vencida(7, Some(7 * 86_400)));

        let base = std::env::temp_dir().join(format!("nbb-copia-poda-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        for ts in ["20260101", "20260102", "20260103", "20260104"] {
            std::fs::write(
                base.join(format!("{PREFIJO_COPIA}{ts}{EXTENSION_COPIA}")),
                b"{}",
            )
            .unwrap();
        }
        podar_antiguas(&base);
        let restantes: Vec<String> = std::fs::read_dir(&base)
            .unwrap()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        assert_eq!(restantes.len(), RETENCION_MAXIMA);
        assert!(!restantes.iter().any(|n| n.contains("20260101")));
        let _ = std::fs::remove_dir_all(base);
    }
}
