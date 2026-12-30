//! Integración con los módulos compartidos de NB Hub 1.1.
//!
//! Sigue el contrato `integracion-suite.md` de NB Hub (`nb_suite::CONTRATO = "1.1"`):
//!
//! - **Siempre:** el buzón del tablero (`tablero`), Spotlight NB y la Agenda de Vida. Solo usan
//!   archivos locales en la carpeta del tablero; NB Hub los lee si está instalado y, si no,
//!   nadie los lee. Nada sale del equipo.
//! - **Feature `suite-copias`:** copias automáticas cifradas `.nbbackup` con la Llave Soberana
//!   (`copias`).
//! - **Feature `suite-modelos`:** ruta única de modelos de IA de la suite y recomendación según
//!   el hardware (`modelos`).
//!
//! Cada módulo se quita en compilación; lo que pide un módulo ausente responde
//! `COMPONENT_UNAVAILABLE` (equivalente local de `SUITE_MODULE_ABSENT`) en vez de fallar.
//! El ámbito de NB Mesh de NB Books (`nb.books/reading.sync`) tiene su formato en
//! `lectura_sync`; ver `docs/architecture/hub-suite.md` para el estado del transporte.

#[cfg(feature = "suite-hub")]
pub mod hub;
pub mod lectura_sync;
pub mod mesh;
pub mod puentes;
pub mod tablero;

#[cfg(feature = "suite-copias")]
pub mod copias;
#[cfg(feature = "suite-modelos")]
pub mod modelos;

use serde::Serialize;
use ts_rs::TS;

/// Archivo de preferencias de los puentes entre apps, en la carpeta de configuración.
pub const PREFERENCIAS_PUENTES: &str = "puentes-suite.json";

/// Identificador de NB Books en la suite.
pub const APP: &str = "nb.books";

/// Qué módulos de NB Hub lleva esta compilación de NB Books.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct ModulosSuite {
    /// Versión del contrato de integración con la que se compiló.
    pub contrato: &'static str,
    /// Tablero, Spotlight y Agenda (siempre presentes).
    pub tablero: bool,
    /// Copias automáticas cifradas `.nbbackup`.
    pub copias: bool,
    /// Ruta compartida de modelos y recomendador.
    pub modelos: bool,
    /// Canal de datos de NB Mesh a través del host de NB Hub (sin nodo propio).
    pub mesh: bool,
}

/// Módulos compilados. `mesh` es siempre falso: ver la nota del módulo.
#[must_use]
pub const fn modulos() -> ModulosSuite {
    ModulosSuite {
        contrato: nb_suite::CONTRATO,
        tablero: true,
        copias: cfg!(feature = "suite-copias"),
        modelos: cfg!(feature = "suite-modelos"),
        mesh: cfg!(feature = "suite-hub"),
    }
}

/// Ámbitos de NB Mesh que NB Books puede pedir (presencia y `reading.sync`).
#[must_use]
pub fn ambitos() -> Vec<String> {
    nb_suite::ambitos_de(APP)
        .into_iter()
        .map(|s| format!("{}/{}", s.app, s.capability))
        .collect()
}

/// Segundos UNIX actuales.
#[must_use]
pub fn ahora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_ambitos_de_nb_books_son_presencia_y_lectura() {
        assert_eq!(
            ambitos(),
            vec![
                "nb.hub/mesh.presence".to_owned(),
                "nb.books/reading.sync".to_owned()
            ]
        );
    }

    #[test]
    fn los_modulos_reflejan_las_features_compiladas() {
        let m = modulos();
        assert_eq!(m.contrato, "1.1");
        assert!(m.tablero);
        assert_eq!(m.mesh, cfg!(feature = "suite-hub"));
        assert_eq!(m.copias, cfg!(feature = "suite-copias"));
        assert_eq!(m.modelos, cfg!(feature = "suite-modelos"));
    }
}
