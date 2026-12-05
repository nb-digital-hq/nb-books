//! Comandos IPC del dominio `voz`.

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::error::{NbError, NbResult};
use crate::AppState;

/// Qué puede hacer la voz del runtime en esta máquina.
///
/// Existe porque el webview de Linux **no tiene voz**: WebKitGTK declara la
/// característica activada y `window.speechSynthesis` llega indefinido de todos
/// modos. La interfaz pregunta primero al webview y, si no la tiene, aquí.
///
/// # Errors
///
/// Ninguno. Devuelve `NbResult` por uniformidad del puente.
#[tauri::command(async)]
pub fn voice_status(_state: State<'_, AppState>) -> NbResult<crate::voice::VoiceStatus> {
    Ok(crate::voice::status())
}

/// Manda decir un tramo. **Vuelve enseguida**; el fin llega por el bus.
///
/// Hablar tarda lo que dura el párrafo: esperar aquí dejaría la llamada abierta
/// minutos y ocuparía un hilo del runtime asíncrono.
///
/// # Errors
///
/// Ninguno: no poder hablar no es un error de la operación, se avisa por el bus.
#[tauri::command(async)]
pub fn voice_speak(
    state: State<'_, AppState>,
    block: u32,
    text: String,
    rate: f32,
    voice: Option<String>,
) -> NbResult<()> {
    state.voice.speak(block, text, rate, voice);
    Ok(())
}

/// Sintetiza un tramo con el servicio remoto y devuelve la ruta del audio.
///
/// # Por qué devuelve una ruta y no el audio
///
/// Porque son cientos de kilobytes por párrafo. Cruzarlos por el puente
/// obligaría a codificarlos en base64 y a moverlos por el canal de mensajes, que
/// es el mismo por el que va todo lo demás; el webview ya sabe leer de la caché
/// por el protocolo de assets, que es para lo que está.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay servicio configurado.
/// - Los de la puerta de red, incluido [`NbError::ConsentRequired`] cuando el
///   anfitrión no está autorizado **para este propósito**: autorizar un catálogo
///   no autoriza a mandarle el libro entero.
/// - [`NbError::StorageFailure`] si no se puede escribir el audio.
#[tauri::command(async)]
pub fn synthesize_speech(state: State<'_, AppState>, text: String, rate: f32) -> NbResult<String> {
    let conn = state.db.connection()?;
    let destino = destino_de_voz(&conn)?;
    drop(conn);

    let carpeta = state.paths.cache.join("voz");
    let archivo =
        crate::speech::sintetizar(&state.db, &state.net, &carpeta, &destino, &text, rate)?;
    Ok(archivo.to_string_lossy().into_owned())
}

/// La voz neuronal local: qué es, si está instalada y si esta máquina la mueve.
///
/// Cota: una, la del catálogo compilado en el binario.
///
/// # Medir o no medir
///
/// Con `measure`, si está instalada y cabe, **se carga y se sintetiza una frase
/// corta** para saber su factor de tiempo real: tarda unos segundos y ocupa 600 MB
/// hasta que se suelta. Es lo que pide Ajustes, donde se ve el factor.
///
/// Sin `measure` **no carga nada**: dice lo que se sabe -instalada, si cabe, y el
/// factor si ya se midió-. Es lo que pide el narrador al arrancar. Hasta el
/// 2026-09-22 siempre medía, así que con la voz neuronal elegida **cada arranque
/// cargaba el modelo y lo calibraba** aunque nadie fuera a escuchar nada. Desde ese
/// día lento no quita la voz -recomendar no es obligar-, así que no hace falta
/// medir para ofrecerla: la medida solo decide el aviso, y llega con la primera
/// síntesis.
///
/// # Errors
///
/// No falla: lo que no se puede hacer viaja como motivo dentro de la vista.
#[tauri::command(async)]
pub fn neural_voice(
    state: State<'_, AppState>,
    measure: bool,
) -> NbResult<crate::voice::neuronal::VistaDeLaVoz> {
    Ok(if measure {
        state.voz_neuronal.vista()
    } else {
        state.voz_neuronal.vista_sin_cargar()
    })
}

/// Sintetiza un tramo con la voz neuronal local y devuelve la ruta del audio.
///
/// Devuelve una ruta y no el audio por lo mismo que `synthesize_speech`: son
/// cientos de kilobytes por párrafo y el webview ya sabe leer de la caché por el
/// protocolo de assets. Con un archivo detrás, además, **pausar es pausar**.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si el modelo no está instalado o la voz
///   pedida no existe.
/// - [`NbError::StorageFailure`] si no se puede escribir el audio.
/// - [`NbError::Internal`] si la síntesis falla.
#[tauri::command(async)]
pub fn synthesize_neural_speech(
    state: State<'_, AppState>,
    text: String,
    voice: Option<String>,
    rate: f32,
) -> NbResult<String> {
    let carpeta = state.paths.cache.join("voz-neuronal");
    let archivo =
        state
            .voz_neuronal
            .sintetizar_a_archivo(&carpeta, &text, voice.as_deref(), rate)?;
    Ok(archivo.to_string_lossy().into_owned())
}

/// Lo que costaría preparar el audio de un capítulo o de un libro.
///
/// Se pide **antes** de ofrecer empezar, como el coste de vectorizar: quien va a
/// esperar cuarenta minutos tiene que saberlo antes de empezar a esperar.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si la edición no existe o no tiene texto.
/// - [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn estimate_audio(
    state: State<'_, AppState>,
    scope: crate::voice::preparacion::Alcance,
    voice: Option<String>,
) -> NbResult<crate::voice::preparacion::Estimacion> {
    state.audio.estimar(&scope, voice.as_deref())
}

/// Sintetiza una muestra corta **del propio libro**, para decidir antes de esperar.
///
/// Devuelve la ruta del audio. Se pidió el 2026-09-18: quien va a esperar
/// una hora merece oír antes cómo suena su libro, no una frase de ejemplo.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
/// - [`NbError::DocumentNotFound`] si el alcance no tiene texto.
#[tauri::command(async)]
pub fn sample_audio(
    state: State<'_, AppState>,
    scope: crate::voice::preparacion::Alcance,
    voice: Option<String>,
) -> NbResult<String> {
    state.audio.muestra(&scope, voice.as_deref())
}

/// Empieza a preparar el audio, en segundo plano. Encola si ya hay algo en marcha.
///
/// El avance llega por `AudioJobProgress` y el final por `AudioJobFinished`, por lo
/// mismo que la importación: cuarenta minutos no caben en una llamada abierta.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
/// - [`NbError::DocumentNotFound`] si el alcance no tiene texto.
#[tauri::command(async)]
pub fn start_audio(
    state: State<'_, AppState>,
    scope: crate::voice::preparacion::Alcance,
    voice: Option<String>,
) -> NbResult<()> {
    state.audio.empezar(scope, voice)
}

/// Encola el libro entero de cada obra de una colección.
///
/// Devuelve cuántas entraron, que no tiene por qué ser cuántas hay: lo que no
/// cabe en el presupuesto de lo derivado no se encola, y la interfaz enseña la
/// diferencia en lugar de prometer treinta y preparar doce.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
/// - [`NbError::StorageFailure`] si la base no responde.
/// - [`NbError::StorageBudgetReached`] si no cupo ninguna.
#[tauri::command(async)]
pub fn start_audio_collection(
    state: State<'_, AppState>,
    collection_id: String,
    voice: Option<String>,
) -> NbResult<u32> {
    state.audio.encolar_coleccion(&collection_id, voice)
}

/// Encola el libro entero de cada edición perteneciente a una serie.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
/// - [`NbError::StorageFailure`] si la base no responde.
/// - [`NbError::StorageBudgetReached`] si no cupo ninguna.
#[tauri::command(async)]
pub fn start_audio_series(
    state: State<'_, AppState>,
    series: String,
    voice: Option<String>,
) -> NbResult<u32> {
    state.audio.encolar_serie(&series, voice)
}

/// Los que esperan turno detrás del que se está preparando.
///
/// Cota: quinientos, que es lo que la preparación admite tener encolado.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn audio_queue(state: State<'_, AppState>) -> NbResult<Vec<crate::voice::preparacion::EnCola>> {
    Ok(state.audio.cola())
}

/// Corta la preparación en curso y vacía la cola. **Lo hecho se queda.**
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn cancel_audio(state: State<'_, AppState>) -> NbResult<()> {
    state.audio.cancelar();
    Ok(())
}

/// Lo que se está preparando ahora, si hay algo.
///
/// Cota: uno. Se prepara de uno en uno.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn audio_job(
    state: State<'_, AppState>,
) -> NbResult<Option<crate::voice::preparacion::EnCurso>> {
    Ok(state.audio.en_curso())
}

/// El audio preparado de un alcance, con sus marcas para seguir el texto.
///
/// Cota: las marcas son una por fragmento del alcance, y prepararlo las acota en
/// veinte mil, que es más de lo que tiene un libro largo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn prepared_audio(
    state: State<'_, AppState>,
    scope: crate::voice::preparacion::Alcance,
    voice: Option<String>,
) -> NbResult<Option<crate::voice::preparacion::Preparado>> {
    state.audio.preparado(&scope, voice.as_deref())
}

/// Quita el audio preparado de un alcance -un capítulo o el libro entero-: sus
/// filas, sus marcas y sus archivos. Lo demás de ese libro se queda.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn forget_audio(
    state: State<'_, AppState>,
    scope: crate::voice::preparacion::Alcance,
) -> NbResult<()> {
    state.audio.olvidar(&scope)
}

/// La dirección exacta a la que se mandaría el texto, tal y como la entiende el
/// runtime, o nada si no hay servicio escrito.
///
/// Existe para que Ajustes **enseñe** lo que se va a usar en lugar de dejar que
/// se descubra al fallar: el servidor se puede escribir de muchas formas, y la
/// única que importa es la que resulta. La interpreta el runtime y no la interfaz
/// para que no haya dos formas de leer lo mismo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se pueden leer las preferencias.
#[tauri::command(async)]
pub fn speech_endpoint(state: State<'_, AppState>) -> NbResult<Option<String>> {
    let conn = state.db.connection()?;
    let destino = destino_de_voz(&conn)?;
    Ok(destino.configurado().then(|| destino.punto_de_sintesis()))
}

/// Autoriza al servicio de síntesis configurado a recibir el texto del libro.
///
/// **No acepta un anfitrión cualquiera**, y esa es toda la diferencia: se
/// autoriza el que está en las preferencias, que es el que el usuario escribió.
/// Un comando que aceptara cualquiera convertiría al webview en el sitio donde
/// se decide a dónde sale el texto de los libros, y el webview es zona no
/// confiable.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay servicio configurado.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn allow_speech_host(state: State<'_, AppState>) -> NbResult<()> {
    let conn = state.db.connection()?;
    let destino = destino_de_voz(&conn)?;
    if !destino.configurado() {
        tracing::info!("se pidió autorizar una voz remota sin servicio configurado");
        return Err(NbError::PathNotAllowed);
    }
    let anfitrion = crate::net::host_de(&destino.direccion())?;
    crate::net::grant(&conn, &anfitrion, crate::net::Purpose::Speech)?;
    tracing::info!("el usuario autorizó el servicio de síntesis");
    Ok(())
}

/// Lo que la interfaz puede saber de la credencial: si cabe guardarla y si la
/// hay. **Nunca el secreto.**
///
/// Que este tipo no tenga un campo con la clave no es un olvido: el webview es
/// zona no confiable, y una credencial que llega hasta él está a una extensión
/// de distancia de salir. La interfaz necesita pintar dos estados —"aquí no se
/// puede guardar" y "ya hay una"— y para eso bastan dos booleanos.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct CredentialStatus {
    /// Si el sistema tiene un almacén de credenciales utilizable.
    ///
    /// En falso, la interfaz dice por qué y no ofrece guardar nada: no hay
    /// repliegue a texto plano, que es lo que prohíbe `authentication.md`.
    pub keyring_available: bool,
    /// Si el servicio configurado ya tiene credencial guardada.
    pub stored: bool,
}

/// Si se puede guardar una credencial aquí, y si el servicio ya tiene una.
///
/// # Errors
///
/// - [`NbError::StorageFailure`] si el llavero falla al consultarse.
#[tauri::command(async)]
pub fn speech_credential_status(state: State<'_, AppState>) -> NbResult<CredentialStatus> {
    let disponible = crate::secrets::disponible();
    let conn = state.db.connection()?;
    let destino = destino_de_voz(&conn)?;
    drop(conn);

    if !disponible || !destino.configurado() {
        return Ok(CredentialStatus {
            keyring_available: disponible,
            stored: false,
        });
    }

    let host = crate::net::host_de(&destino.direccion())?;
    let stored = crate::secrets::leer(&crate::secrets::cuenta_de_voz(&host))?.is_some();
    Ok(CredentialStatus {
        keyring_available: disponible,
        stored,
    })
}

/// Guarda en el llavero del sistema la credencial del servicio configurado.
///
/// **No acepta a qué servicio pertenece**, igual que `allow_speech_host`: la
/// clave se guarda para el anfitrión que está en las preferencias. Si el webview
/// pudiera decir de quién es la credencial, podría guardar la de un servicio
/// bajo el nombre de otro y conseguir que se la mandaran a él.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay servicio configurado o el secreto
///   está vacío o pasa del límite.
/// - [`NbError::ComponentUnavailable`] si el sistema no tiene llavero.
/// - [`NbError::StorageFailure`] si el llavero rechaza la escritura.
#[tauri::command(async)]
pub fn set_speech_credential(state: State<'_, AppState>, secret: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    let destino = destino_de_voz(&conn)?;
    drop(conn);
    if !destino.configurado() {
        tracing::info!("se pidió guardar una credencial sin servicio configurado");
        return Err(NbError::PathNotAllowed);
    }

    let host = crate::net::host_de(&destino.direccion())?;
    crate::secrets::guardar(&crate::secrets::cuenta_de_voz(&host), secret.trim())?;
    // El anfitrión sí; el secreto no, ni su largo, ni truncado.
    tracing::info!("se guardó una credencial de síntesis");
    Ok(())
}

/// Borra del llavero la credencial del servicio configurado.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no hay servicio configurado.
/// - [`NbError::ComponentUnavailable`] si el sistema no tiene llavero.
/// - [`NbError::StorageFailure`] si el llavero falla al borrar.
#[tauri::command(async)]
pub fn clear_speech_credential(state: State<'_, AppState>) -> NbResult<()> {
    let conn = state.db.connection()?;
    let destino = destino_de_voz(&conn)?;
    drop(conn);
    if !destino.configurado() {
        return Err(NbError::PathNotAllowed);
    }

    let host = crate::net::host_de(&destino.direccion())?;
    crate::secrets::borrar(&crate::secrets::cuenta_de_voz(&host))?;
    tracing::info!("se borró una credencial de síntesis");
    Ok(())
}

/// Lee de las preferencias a dónde se manda a sintetizar.
fn destino_de_voz(conn: &rusqlite::Connection) -> NbResult<crate::speech::Destino> {
    let texto = |clave| -> NbResult<String> {
        Ok(match crate::settings::get(conn, clave)? {
            crate::settings::SettingValue::Text(v) => v,
            _ => String::new(),
        })
    };
    Ok(crate::speech::Destino {
        host: texto(crate::settings::SettingKey::SpeechHost)?,
        model: texto(crate::settings::SettingKey::SpeechModel)?,
        voice: texto(crate::settings::SettingKey::SpeechVoice)?,
    })
}

/// Corta lo que la voz esté diciendo.
///
/// # Errors
///
/// Ninguno.
#[tauri::command(async)]
pub fn voice_stop(state: State<'_, AppState>) -> NbResult<()> {
    state.voice.stop();
    Ok(())
}

/// Cuántas preparaciones de audio se borraron por usar una voz que ya no existe,
/// para decirlo una vez. Devuelve nada si no hay nada que decir.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn retired_audio_notice(state: State<'_, AppState>) -> NbResult<Option<u32>> {
    state.audio.aviso_de_audio_retirado()
}
