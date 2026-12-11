//! Superficie IPC: la frontera de seguridad entre el webview y el runtime.
//!
//! **El webview es una zona no confiable.** Todo dato que cruza hacia Rust se
//! valida en Rust; la validación en TypeScript es experiencia de usuario, nunca
//! seguridad. Las reglas completas están en `docs/architecture/ipc-contracts.md`.

pub mod biblioteca;
pub mod busqueda;
pub mod estudio;
pub mod hub;
pub mod ia;
pub mod lector;
pub mod metadatos;
pub mod movil;
pub mod sistema;
pub mod voz;

pub use biblioteca::*;
pub use busqueda::*;
pub use estudio::*;
pub use hub::*;
pub use ia::*;
pub use lector::*;
pub use metadatos::*;
pub use movil::*;
pub use sistema::*;
pub use voz::*;

use tauri::State;

use crate::error::{NbError, NbResult};
use crate::AppState;

/// Cuántas filas puede traer de una vez una respuesta del puente.
///
/// Es un **techo**, no un tamaño de página: quien pida más recibe esto. Existe
/// porque una lista sin techo la acaba fijando quien llama, y quien llama es el
/// webview, que es zona no confiable. Ver la regla 1 del contrato de carga en
/// `docs/architecture/optimization-catalog.md`, sección 1.3.
pub(crate) const MAXIMO_FILAS: u32 = 500;

/// Recorta a [`MAXIMO_FILAS`] lo que pida el webview, y nunca devuelve cero:
/// pedir cero filas es siempre un error de quien llama, y servirlo dejaría una
/// lista vacía indistinguible de "no hay nada".
pub(crate) const fn acotar(limite: u32) -> u32 {
    if limite == 0 || limite > MAXIMO_FILAS {
        MAXIMO_FILAS
    } else {
        limite
    }
}

/// Vuelve a construir el registro de proveedores de consulta en
/// línea.
///
/// Un fallo aquí no puede tumbar el cambio de preferencia: la preferencia ya
/// está guardada y lo peor que ocurre es que el proveedor nuevo no aparezca
/// hasta reiniciar. Se registra y se sigue.
pub(crate) fn rehacer_proveedores_de_consulta(state: &State<'_, AppState>) {
    let mut nuevo = crate::lookup::LookupRegistry::new();
    crate::registrar_consulta_en_linea(&mut nuevo, &state.db, &state.net);

    match state.lookup.write() {
        Ok(mut registro) => *registro = nuevo,
        Err(_) => tracing::error!("el registro de proveedores de consulta quedó envenenado"),
    }
}

/// Comprueba que una ruta de destino elegida por el usuario se pueda escribir.
///
/// La ruta llega del webview aunque la haya producido el diálogo del sistema, y
/// el webview es zona no confiable: lo que se comprueba aquí es que su carpeta
/// existe y que **no está dentro del directorio de datos**, donde vive la
/// biblioteca. Guardar ahí no es un error del usuario que se pueda deshacer.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si la carpeta no existe o es la de datos.
pub(crate) fn destino_admisible(
    state: &State<'_, AppState>,
    path: &str,
) -> NbResult<std::path::PathBuf> {
    let destino = std::path::Path::new(path);

    let Some(carpeta) = destino.parent() else {
        return Err(NbError::PathNotAllowed);
    };
    let carpeta = carpeta
        .canonicalize()
        .map_err(|_| NbError::PathNotAllowed)?;

    if let Ok(datos) = state.paths.data.canonicalize() {
        if carpeta.starts_with(&datos) {
            tracing::warn!("se intentó guardar dentro del directorio de datos");
            return Err(NbError::PathNotAllowed);
        }
    }

    Ok(destino.to_path_buf())
}
