//! Modelos de IA desde la ruta única de la suite (módulo `modelos` de NB Hub).
//!
//! Contrato `integracion-suite.md` § «Modelos de IA compartidos»: todos los modelos de la suite
//! viven bajo [`nb_suite::nb_models::ruta_compartida`]. NB Books guarda los suyos en la subcarpeta
//! `nb.books` (el mismo formato de siempre: un modelo por subcarpeta), y antes de descargar
//! consulta el recomendador con el hardware real.
//!
//! Los modelos ya instalados en la carpeta anterior de NB Books se mueven una sola vez. Si
//! moverlos no es posible (otro disco, permisos), se sigue usando la carpeta anterior: nunca
//! se descarga dos veces ni se pierde un modelo.

use std::path::{Path, PathBuf};

use nb_suite::nb_models;
use serde::Serialize;
use ts_rs::TS;

use super::APP;
use crate::paths::AppPaths;

/// Carpeta de modelos de NB Books dentro de la ruta compartida, si el sistema la expone.
#[must_use]
pub fn compartida() -> Option<PathBuf> {
    nb_models::ruta_compartida().map(|r| r.join(APP))
}

fn entradas(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|it| it.flatten().map(|e| e.path()).collect())
        .unwrap_or_default()
}

/// Mueve los modelos de `anterior` a `nueva` sin sobrescribir nada.
///
/// Devuelve `true` si al terminar `anterior` ya no tiene nada que conservar.
pub fn migrar(anterior: &Path, nueva: &Path) -> bool {
    let pendientes = entradas(anterior);
    if pendientes.is_empty() {
        return true;
    }
    if std::fs::create_dir_all(nueva).is_err() {
        return false;
    }
    let mut todo = true;
    for origen in pendientes {
        let Some(nombre) = origen.file_name() else {
            continue;
        };
        let destino = nueva.join(nombre);
        if destino.exists() || std::fs::rename(&origen, &destino).is_err() {
            todo = false;
        }
    }
    if todo {
        let _ = std::fs::remove_dir(anterior);
    }
    todo
}

/// La carpeta que usa esta sesión: la compartida si se pudo adoptar, si no la anterior.
#[must_use]
pub fn carpeta(paths: &AppPaths) -> PathBuf {
    let anterior = paths.models();
    match compartida() {
        Some(nueva) if migrar(&anterior, &nueva) => nueva,
        Some(_) => {
            tracing::info!("los modelos siguen en la carpeta de NB Books: no se pudieron mover");
            anterior
        }
        None => anterior,
    }
}

/// Una recomendación del recomendador de la suite, para la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct RecomendacionModelo {
    pub id: String,
    pub nombre: String,
    /// `lenguaje`, `incrustaciones`, `transcripcion` o `voz`.
    pub uso: String,
    /// `optimo`, `posible` o `no_recomendado`.
    pub nivel: String,
    pub acelerado: bool,
    /// Códigos estables `MODEL_*`.
    pub motivos: Vec<String>,
    pub sugerido: bool,
}

/// Estado de los modelos compartidos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoModelosSuite {
    /// Carpeta compartida de la suite, si el sistema la expone.
    pub ruta: Option<String>,
    /// Si NB Books ya usa la carpeta compartida.
    pub compartida: bool,
    #[ts(type = "number")]
    pub ram_bytes: u64,
    #[ts(type = "number")]
    pub nucleos: usize,
    pub gpu: Option<String>,
    pub avx2: bool,
    /// Solo los perfiles que usa NB Books.
    pub recomendaciones: Vec<RecomendacionModelo>,
}

fn texto<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Detecta el hardware y evalúa los perfiles de NB Books.
#[must_use]
pub fn estado(en_uso: &Path) -> EstadoModelosSuite {
    let hw = nb_models::detectar();
    let perfiles: Vec<_> = nb_models::perfiles_suite()
        .into_iter()
        .filter(|p| p.apps.iter().any(|a| a == APP))
        .collect();
    let recomendaciones = nb_models::recomendar(&hw, &perfiles)
        .into_iter()
        .map(|r| RecomendacionModelo {
            uso: texto(&r.uso),
            nivel: texto(&r.nivel),
            id: r.id,
            nombre: r.nombre,
            acelerado: r.acelerado,
            motivos: r.motivos,
            sugerido: r.sugerido,
        })
        .collect();
    let ruta = nb_models::ruta_compartida();
    EstadoModelosSuite {
        compartida: compartida().is_some_and(|c| c == en_uso),
        ruta: ruta.map(|r| r.to_string_lossy().into_owned()),
        ram_bytes: hw.ram_bytes,
        nucleos: hw.nucleos,
        gpu: hw.gpu,
        avx2: hw.avx2,
        recomendaciones,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn migrar_mueve_sin_sobrescribir_y_conserva_lo_que_choca() {
        let base = std::env::temp_dir().join(format!("nbb-modelos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let anterior = base.join("anterior");
        let nueva = base.join("nueva");
        std::fs::create_dir_all(anterior.join("minilm")).unwrap();
        std::fs::write(anterior.join("minilm/modelo.bin"), b"a").unwrap();
        assert!(migrar(&anterior, &nueva));
        assert!(nueva.join("minilm/modelo.bin").exists());
        assert!(!anterior.exists());

        std::fs::create_dir_all(anterior.join("minilm")).unwrap();
        std::fs::write(anterior.join("minilm/modelo.bin"), b"b").unwrap();
        assert!(!migrar(&anterior, &nueva));
        assert_eq!(
            std::fs::read(nueva.join("minilm/modelo.bin")).unwrap(),
            b"a"
        );
        assert!(anterior.join("minilm/modelo.bin").exists());
        // Sin nada que mover, siempre se puede adoptar la nueva.
        assert!(migrar(&base.join("no-existe"), &nueva));
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn solo_se_recomiendan_perfiles_de_nb_books() {
        let e = estado(Path::new("/no/usada"));
        assert!(!e.recomendaciones.is_empty());
        assert!(e.recomendaciones.iter().all(|r| [
            "lenguaje",
            "incrustaciones",
            "transcripcion",
            "voz"
        ]
        .contains(&r.uso.as_str())));
        assert!(e.recomendaciones.iter().all(|r| !r.nivel.is_empty()));
    }
}
