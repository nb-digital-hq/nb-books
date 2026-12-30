//! Fachada estable de los módulos removibles de NB Hub para las apps de la suite.
//!
//! Cada app (NB Sound, NB Books, NB SelfCare, NB Capital) depende solo de `nb-suite` y activa
//! las características que necesita:
//!
//! | Característica | Módulo | Qué aporta |
//! |---|---|---|
//! | `mesh` | `nb_mesh` | Vínculo cifrado con el teléfono y otros PC, QR único, canal de datos por ámbitos |
//! | `copias` | `nb_backup` | `.nbbackup` cifrado con la Llave Soberana y copias automáticas |
//! | `modelos` | `nb_models` | Ruta única de modelos de IA y recomendador según el hardware |
//! | `continuidad` | `nb_continuity` | Portapapeles, archivos, notificaciones, medios, comandos, enlaces, dictado |
//! | `entrada` | `nb_continuity::entrada` | Control remoto de ratón y teclado multi-SO |
//!
//! Sin ninguna, compila igual: [`modulos`] informa qué hay y la app oculta lo que falta.
//! [`spotlight`], [`agenda`] y [`tablero`] son siempre parte de la fachada porque solo
//! definen contratos y formatos.

/// Acceso de la app al host local de NB Hub (característica `hub`).
#[cfg(feature = "hub")]
pub mod acceso;
/// Agenda de Vida: eventos con fecha de todas las apps, para mostrarlos en NB Hub.
pub mod agenda;
/// Señal de instalación `nb-digital/apps/<id>.json`.
pub mod presencia;
/// Búsqueda unificada NB Spotlight.
pub mod spotlight;
/// Buzón del tablero de NB Hub.
pub mod tablero;

#[cfg(feature = "copias")]
pub use nb_backup;
#[cfg(feature = "continuidad")]
pub use nb_continuity;
#[cfg(feature = "mesh")]
pub use nb_mesh;
#[cfg(feature = "modelos")]
pub use nb_models;
pub use nb_protocol::mesh::{SCOPE_CATALOG, Scope};

use serde::{Deserialize, Serialize};

/// Versión del contrato de integración que implementa esta fachada.
pub const CONTRATO: &str = "1.1";

/// Qué módulos están compilados en este binario.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Modulos {
    pub mesh: bool,
    pub copias: bool,
    pub modelos: bool,
    pub continuidad: bool,
    pub entrada: bool,
}

/// Módulos presentes según las características activadas al compilar.
pub const fn modulos() -> Modulos {
    Modulos {
        mesh: cfg!(feature = "mesh"),
        copias: cfg!(feature = "copias"),
        modelos: cfg!(feature = "modelos"),
        continuidad: cfg!(feature = "continuidad"),
        entrada: cfg!(feature = "entrada"),
    }
}

/// Error común cuando una app llama a un módulo que no incluyó.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("SUITE_MODULE_ABSENT")]
    ModuloAusente,
}

/// Comprueba en tiempo de ejecución que un módulo está presente.
///
/// # Errors
///
/// [`Error::ModuloAusente`] si la app se compiló sin esa característica.
pub fn requerir(presente: bool) -> Result<(), Error> {
    if presente {
        Ok(())
    } else {
        Err(Error::ModuloAusente)
    }
}

/// Ámbitos de NB Mesh que pide cada app al emparejar con el QR único.
pub fn ambitos_de(app: &str) -> Vec<Scope> {
    let mut v = vec![Scope::presence()];
    v.extend(
        SCOPE_CATALOG
            .iter()
            .filter(|(a, _)| *a == app)
            .map(|(a, c)| Scope::new(a, c)),
    );
    v
}

#[cfg(test)]
mod tests;
