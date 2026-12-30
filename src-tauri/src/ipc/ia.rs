//! Comandos IPC del dominio `ia`.

use tauri::State;

use super::destino_admisible;
use crate::error::{NbError, NbResult};
use crate::AppState;

/// Los modelos de IA del catálogo, como los enseña Ajustes.
///
/// Cota: el catálogo, compilado en el binario.
///
/// # Errors
///
/// No falla: lo que no se pudo medir —el espacio libre, la memoria— viaja como
/// `None` en lugar de impedir enseñar el resto.
#[tauri::command(async)]
pub fn ai_models(state: State<'_, AppState>) -> NbResult<crate::ai::subsistema::VistaDeModelos> {
    Ok(state.ia.vista())
}

/// Empieza a instalar un modelo. **No espera a terminar.**
///
/// Devuelve `true` si ya había una instalación en marcha, que no es un error. El
/// avance llega por `AiModelProgress` y el final, por `AiModelFinished`, igual
/// que la importación y por lo mismo: doscientos megabytes no pueden dejar una
/// llamada abierta.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si el identificador no es del catálogo.
/// - [`NbError::ComponentUnavailable`] si el equipo no da para ejecutarlo.
#[tauri::command(async)]
pub fn install_ai_model(state: State<'_, AppState>, id: String) -> NbResult<bool> {
    state.ia.instalar(
        &id,
        state.db.clone(),
        std::sync::Arc::clone(&state.net),
        state.bus.clone(),
    )
}

/// Pide cortar la instalación en curso. Sin ninguna, no hace nada.
///
/// # Errors
///
/// No falla.
#[tauri::command(async)]
pub fn cancel_ai_model_install(state: State<'_, AppState>) -> NbResult<()> {
    state.ia.cancelar();
    Ok(())
}

/// Quita un modelo instalado.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si el identificador no es del catálogo.
/// - [`NbError::StorageFailure`] si no se puede borrar, o si se está instalando.
#[tauri::command(async)]
pub fn uninstall_ai_model(state: State<'_, AppState>, id: String) -> NbResult<()> {
    // Un locutor cargado tiene su archivo abierto, y en Windows eso impide borrarlo.
    state.voces.locutores.soltar();
    state.ia.desinstalar(&id)
}

/// Autoriza la descarga de modelos desde un anfitrión.
///
/// Solo el del catálogo o el que la última instalación pidió autorizar, que es la
/// red de distribución a la que redirigió: el webview no decide a dónde se sale.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el anfitrión no lo propuso el runtime.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn allow_model_host(state: State<'_, AppState>, host: String) -> NbResult<()> {
    state.ia.autorizar(&state.db, &host)
}

/// Lo que costaría vectorizar un alcance: documentos, fragmentos, disco y tiempo.
/// Se pide **antes** de ofrecer empezar.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si la colección no existe.
/// - [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn estimate_vectors(
    state: State<'_, AppState>,
    scope: crate::ai::generacion::AlcanceDeVectores,
) -> NbResult<crate::ai::generacion::Estimacion> {
    state.vectores.estimar(&scope)
}

/// Empieza a vectorizar un alcance en segundo plano. El avance llega por
/// `VectorJobProgress` y el final por `VectorJobFinished`.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si no hay modelo de embeddings listo.
/// - [`NbError::DocumentNotFound`] si la colección no existe.
/// - [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn start_vectors(
    state: State<'_, AppState>,
    scope: crate::ai::generacion::AlcanceDeVectores,
) -> NbResult<()> {
    state.vectores.empezar(&scope)
}

/// Pausa o reanuda la generación de vectores.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn pause_vectors(state: State<'_, AppState>, paused: bool) -> NbResult<()> {
    state.vectores.pausar(paused);
    Ok(())
}

/// Corta la generación de vectores. Lo ya calculado se queda.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn cancel_vectors(state: State<'_, AppState>) -> NbResult<()> {
    state.vectores.cancelar();
    Ok(())
}

/// Cómo va la generación de vectores.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn vector_job(state: State<'_, AppState>) -> NbResult<crate::ai::generacion::EstadoDelTrabajo> {
    Ok(state.vectores.estado())
}

/// Si una edición o una colección está excluida de la búsqueda por significado.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn vector_exclusion(
    state: State<'_, AppState>,
    kind: crate::ai::generacion::Exclusion,
    id: String,
) -> NbResult<bool> {
    let conn = state.db.connection()?;
    crate::ai::generacion::esta_excluido(&conn, kind, &id)
}

/// Excluye o vuelve a incluir una edición o una colección. Excluir borra sus
/// vectores.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si la colección no existe.
/// - [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn set_vector_exclusion(
    state: State<'_, AppState>,
    kind: crate::ai::generacion::Exclusion,
    id: String,
    excluded: bool,
) -> NbResult<()> {
    crate::ai::generacion::excluir(&state.db, state.vectores.indice(), kind, &id, excluded)
}

/// Busca por significado en lo preparado de un alcance.
///
/// **Aparte de `search`, y a propósito**: la interfaz pide primero la búsqueda
/// léxica, que no cambia, y esta después. Si esta falla o no existe, lo léxico ya
/// está en pantalla. Sin nada preparado en el alcance contesta vacío sin calcular
/// nada.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si no hay modelo de embeddings listo.
/// - [`NbError::DocumentNotFound`] si la colección no existe.
/// - [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn semantic_search(
    state: State<'_, AppState>,
    query: String,
    scope: crate::search::Scope,
    limit: usize,
) -> NbResult<Vec<crate::ai::busqueda::Cercania>> {
    // Acotado aquí: el webview es zona no confiable.
    state.vectores.buscar(&query, &scope, limit.clamp(1, 20))
}

/// Cuántos envíos a un proveedor externo puede pedir la interfaz de una vez.
const MAXIMO_DE_ENVIOS_DE_IA: usize = 200;

/// El proveedor de IA externo: cuál es, a dónde sale, si está autorizado y si
/// tiene credencial. **Nunca la credencial.**
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn ai_provider_status(
    state: State<'_, AppState>,
) -> NbResult<crate::ai::subsistema::VistaDelProveedor> {
    state.ia.vista_del_proveedor(&state.db)
}

/// Prueba el proveedor externo.
///
/// **La primera vez no envía nada**: devuelve el mensaje entero que enviaría, y
/// hace falta autorizar con `allow_ai_provider` para que salga.
///
/// # Errors
///
/// - [`NbError::NetworkDisabled`] con el modo sin red puesto.
/// - [`NbError::NetworkFailure`] si no se pudo hablar con el servicio.
/// - [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn probe_ai_provider(state: State<'_, AppState>) -> NbResult<crate::ai::subsistema::Prueba> {
    state.ia.probar(&state.db)
}

/// Autoriza el envío al proveedor externo **configurado**. No recibe a cuál.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay proveedor externo configurado.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn allow_ai_provider(state: State<'_, AppState>) -> NbResult<()> {
    state.ia.autorizar_externo(&state.db)
}

/// Guarda en el llavero la credencial del proveedor externo que hay escrito.
///
/// No acepta de quién es, por lo mismo que `set_speech_credential`.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay dirección válida, o el secreto está
///   vacío o pasa del límite.
/// - [`NbError::ComponentUnavailable`] si el sistema no tiene llavero.
/// - [`NbError::StorageFailure`] si el llavero rechaza la escritura.
#[tauri::command(async)]
pub fn set_ai_credential(state: State<'_, AppState>, secret: String) -> NbResult<()> {
    let host = crate::ai::subsistema::Subsistema::anfitrion_escrito(&state.db)?;
    crate::secrets::guardar(&crate::secrets::cuenta_de_ia(&host), secret.trim())?;
    tracing::info!("se guardó la credencial de un proveedor de IA externo");
    Ok(())
}

/// Borra la credencial del proveedor externo que hay escrito.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay dirección válida.
/// - [`NbError::StorageFailure`] si el llavero rechaza el borrado.
#[tauri::command(async)]
pub fn clear_ai_credential(state: State<'_, AppState>) -> NbResult<()> {
    let host = crate::ai::subsistema::Subsistema::anfitrion_escrito(&state.db)?;
    crate::secrets::borrar(&crate::secrets::cuenta_de_ia(&host))
}

/// Lo que se ha enviado a proveedores externos, de lo más reciente a lo más
/// antiguo: el registro que `ai/privacy.md` pide poder auditar.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn ai_sends(
    state: State<'_, AppState>,
    limit: usize,
) -> NbResult<Vec<crate::ai::envios::EnvioRegistrado>> {
    let conn = state.db.connection()?;
    crate::ai::envios::listar(&conn, limit.min(MAXIMO_DE_ENVIOS_DE_IA))
}

/// Borra el registro de envíos. Devuelve cuántos había.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn clear_ai_sends(state: State<'_, AppState>) -> NbResult<usize> {
    let conn = state.db.connection()?;
    crate::ai::envios::borrar(&conn)
}

/// Marca una salida generada como incorrecta.
///
/// **Local, y sin el texto del documento**: lo que se guarda es la salida del
/// modelo, con qué plantilla y qué proveedor se hizo, y qué dijo el usuario que
/// estaba mal. El esquema de V36 no tiene dónde poner el texto del libro, que es lo
/// que impide que entre por descuido.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn report_ai_output(
    state: State<'_, AppState>,
    report: crate::ai::reportes::Reporte,
) -> NbResult<i64> {
    let conn = state.db.connection()?;
    crate::ai::reportes::anotar(&conn, &report)
}

/// Lo marcado como incorrecto, de lo más reciente a lo más antiguo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn ai_reports(
    state: State<'_, AppState>,
    limit: usize,
) -> NbResult<Vec<crate::ai::reportes::Registrado>> {
    let conn = state.db.connection()?;
    crate::ai::reportes::listar(&conn, limit.min(MAXIMO_DE_ENVIOS_DE_IA))
}

/// Quita un reporte. Devuelve si existía.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn forget_ai_report(state: State<'_, AppState>, id: i64) -> NbResult<bool> {
    let conn = state.db.connection()?;
    crate::ai::reportes::olvidar(&conn, id)
}

/// Borra los reportes. Devuelve cuántos había.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn clear_ai_reports(state: State<'_, AppState>) -> NbResult<usize> {
    let conn = state.db.connection()?;
    crate::ai::reportes::borrar(&conn)
}

/// Guarda los reportes donde el usuario diga, para poder mirarlos antes de decidir
/// si los manda a alguna parte.
///
/// **No los manda**: no hay a dónde -no existe un servicio del proyecto que los
/// reciba-, y ofrecer un envío que no va a ningún sitio sería peor que no
/// ofrecerlo. Cuando exista, el consentimiento se pedirá como el de cualquier otra
/// salida, por `net.rs`.
///
/// Escribe el runtime y no el webview, y la ruta sale del diálogo del sistema:
/// misma forma que `save_diagnostics`, y por la misma razón.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si el destino no vale y [`NbError::StorageFailure`]
/// si la base no responde o la escritura falla.
#[tauri::command(async)]
pub fn save_ai_reports(state: State<'_, AppState>, path: String) -> NbResult<()> {
    let destino = destino_admisible(&state, &path)?;
    let conn = state.db.connection()?;
    let texto = crate::ai::reportes::exportar(&conn, MAXIMO_DE_ENVIOS_DE_IA)?;
    std::fs::write(&destino, texto).map_err(|error| {
        tracing::error!(%error, "no se pudieron guardar los reportes de IA");
        NbError::StorageFailure
    })
}
