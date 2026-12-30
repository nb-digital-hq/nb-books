//! Comandos IPC del dominio `sistema`.

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::{destino_admisible, rehacer_proveedores_de_consulta};
use crate::error::{NbError, NbResult};
use crate::monitor::ComponentStatus;
use crate::settings::{self, Setting, SettingKey, SettingValue};
use crate::AppState;

/// Foto local normalizada. Cota: un JPEG de hasta 64 KiB, no una colección de biblioteca.
#[tauri::command(async)]
pub fn perfil_foto(state: State<'_, AppState>) -> NbResult<Option<Vec<u8>>> {
    crate::perfil::foto(&state.paths)
}

/// Sustituye la copia local de la foto elegida explícitamente en el diálogo nativo.
#[tauri::command(async)]
pub fn perfil_guardar_foto(state: State<'_, AppState>, path: String) -> NbResult<()> {
    let path = std::path::Path::new(&path)
        .canonicalize()
        .map_err(|_| NbError::FileNotFound)?;
    crate::perfil::guardar(&state.paths, &path)
}

/// Quita la foto de Books; el original seleccionado nunca se modifica.
#[tauri::command(async)]
pub fn perfil_quitar_foto(state: State<'_, AppState>) -> NbResult<()> {
    crate::perfil::quitar(&state.paths)
}

/// Informe de estado del runtime.
///
/// Es el contrato mínimo que permite al frontend comprobar que el backend está
/// vivo y que el esquema de base de datos es el que espera.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct HealthReport {
    /// Versión de la aplicación, tomada del manifiesto en tiempo de compilación.
    pub version: &'static str,
    /// Versión del esquema de base de datos aplicado.
    pub schema_version: u32,
}

/// Si el runtime terminó de prepararse.
///
/// La ventana se abre antes de abrir la base, para que una migración larga no
/// deje minutos sin nada en pantalla. Hasta que esto diga que sí, ningún comando
/// tiene estado con el que contestar, y la interfaz espera aquí en lugar de
/// recibir un error por cada llamada. Es el único comando que no toma estado.
#[tauri::command(async)]
pub fn runtime_ready() -> bool {
    crate::runtime_listo()
}

/// Comprobación de vida del runtime.
///
/// # Errors
///
/// Devuelve [`crate::error::NbError::StorageFailure`] si la base de datos no
/// responde, lo que significa que el runtime está vivo pero degradado.
#[tauri::command(async)]
pub fn health_check(state: State<'_, AppState>) -> NbResult<HealthReport> {
    Ok(HealthReport {
        version: env!("CARGO_PKG_VERSION"),
        schema_version: state.db.schema_version()?,
    })
}

/// Si las actualizaciones de esta copia las hace NB Hub.
///
/// La interfaz lo pregunta antes de ofrecer buscar: en una copia del Hub no
/// hay nada que buscar aquí, y se dice quién lo hace.
#[tauri::command(async)]
#[must_use]
pub fn update_managed_by_hub() -> bool {
    crate::actualizacion::gestionada_por_hub()
}

/// La última versión publicada, si es más nueva que la instalada.
///
/// Lo pide la persona desde Ajustes, y ese gesto es el consentimiento para el
/// propósito `update` en los anfitriones de las publicaciones del proyecto.
///
/// # Errors
///
/// Los de [`crate::actualizacion::buscar`].
#[tauri::command(async)]
pub fn update_check(
    state: State<'_, AppState>,
) -> NbResult<Option<crate::actualizacion::Actualizacion>> {
    crate::actualizacion::buscar(&state.net, &state.db)
}

/// Descarga, comprueba e instala la versión más nueva, y reinicia la aplicación.
///
/// # Errors
///
/// Los de [`crate::actualizacion::instalar`].
#[tauri::command(async)]
pub fn update_install(app: tauri::AppHandle, state: State<'_, AppState>) -> NbResult<()> {
    let temporal = state.paths.cache.join("actualizacion");
    std::fs::create_dir_all(&temporal).map_err(|_| NbError::StorageFailure)?;
    if crate::actualizacion::instalar(&state.net, &state.db, &temporal)? {
        app.restart();
    }
    Ok(())
}

/// Estado de salud de todos los componentes del runtime.
///
/// Es lo que permite a la interfaz decidir qué funciones ofrece: una función
/// cuyo componente no está disponible se **oculta**, no se muestra rota. Ver
/// `docs/architecture/component-model.md`.
///
/// # Errors
///
/// No falla: la ausencia de información sobre un componente es en sí misma
/// información, y devolver un error impediría a la interfaz degradar.
///
/// Cota: los componentes del runtime, que son una lista cerrada en `monitor::components`.
#[tauri::command(async)]
pub fn component_states(state: State<'_, AppState>) -> NbResult<Vec<ComponentStatus>> {
    Ok(state.monitor.snapshot())
}

/// Todas las preferencias con su valor efectivo.
///
/// Es la primera llamada que hace la interfaz tras montar: la caché de arranque
/// del webview pinta antes, y esto la corrige si difiere. Ver
/// `docs/adr/010-settings-persistence.md`.
///
/// # Errors
///
/// Devuelve [`crate::error::NbError::StorageFailure`] si la base no responde.
///
/// Cota: las preferencias declaradas en `SettingKey`, que es un enum cerrado.
#[tauri::command(async)]
pub fn settings_snapshot(state: State<'_, AppState>) -> NbResult<Vec<Setting>> {
    let conn = state.db.connection()?;
    settings::snapshot(&conn)
}

/// Escribe una preferencia y devuelve cómo quedó almacenada.
///
/// Devuelve el valor guardado, y no un acuse vacío, porque la regla 2 de ADR-010
/// dice que ante discrepancia gana SQLite: el frontend reescribe su caché con lo
/// que responde esta llamada, no con lo que creía estar escribiendo.
///
/// # Errors
///
/// - [`crate::error::NbError::Internal`] si la clave no es una preferencia
///   conocida o el valor no tiene el tipo que esa preferencia declara. El
///   webview es una zona no confiable: la clave llega como cadena y se valida
///   aquí contra la enumeración cerrada, que es lo que impide que un secreto o
///   una clave inventada lleguen a la base.
/// - [`crate::error::NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn update_setting(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    key: String,
    value: SettingValue,
) -> NbResult<Setting> {
    let clave = SettingKey::from_name(&key).ok_or_else(|| {
        // No se registra la clave recibida: podría ser justamente el nombre de
        // un secreto que alguien intentó colar.
        tracing::warn!("se rechazó una preferencia desconocida");
        NbError::Internal
    })?;

    let conn = state.db.connection()?;
    settings::set(&conn, clave, &value)?;

    // Tres preferencias cambian **qué proveedores de consulta existen**: poner
    // un servidor de traducción tiene que ofrecerla sin reiniciar, y quitarlo
    // tiene que retirarla. Sin esto, la preferencia se guardaría y no serviría
    // de nada hasta el siguiente arranque, que es la clase de ajuste que la
    // gente cambia dos veces creyendo que no funciona.
    if matches!(
        clave,
        SettingKey::TranslationHost | SettingKey::TranslationTarget | SettingKey::Language
    ) {
        rehacer_proveedores_de_consulta(&state);
    }

    // El idioma también lo usa el runtime para la bandeja, y el cierre a la
    // bandeja se consulta desde el hilo de la ventana, que no lee la base.
    match (clave, &value) {
        (SettingKey::Language, SettingValue::Text(codigo)) => {
            crate::idioma::fijar(crate::idioma::Idioma::de_codigo(codigo));
            let para_bandeja = app.clone();
            let _ = app.run_on_main_thread(move || crate::bandeja::actualizar(&para_bandeja));
        }
        (SettingKey::KeepInTray, SettingValue::Flag(activo)) => {
            crate::bandeja::fijar_seguir(*activo);
        }
        _ => {}
    }

    // Subir o bajar el tope de lo derivado se nota en el momento: un indexador
    // parado por falta de sitio no tiene por qué esperar a su siguiente vuelta
    // para enterarse de que ya lo hay.
    if clave == SettingKey::DerivedBudget {
        state.indexer.revisar_presupuesto();
    }

    // Y el de la inferencia, por lo mismo: un tope de memoria bajado tiene
    // que soltar el modelo ahora, no en el siguiente arranque.
    // Y el proveedor externo: borrar la dirección tiene que dejar de
    // permitir enviar ahora, no en el siguiente arranque.
    if matches!(
        clave,
        SettingKey::AiProvider | SettingKey::AiHost | SettingKey::AiModel
    ) {
        state.ia.configurar_externo(&state.db, &state.net)?;
    }

    // Y el modelo generativo elegido: cambiarlo suelta el que estuviera
    // cargado, que son dos gigabytes, y la siguiente función la atiende el nuevo.
    if clave == SettingKey::AiModelLocal {
        state.ia.aplicar_modelo_generativo(&state.db)?;
    }

    if matches!(clave, SettingKey::AiThreads | SettingKey::AiMemoryLimitMb) {
        let presupuesto = crate::ai::presupuesto::Presupuesto::guardado(&conn);
        state.ia.aplicar_presupuesto(presupuesto);
        // La voz neuronal comparte el tope, así que un tope bajado la suelta a ella
        // también: son 600 MB, y dejarlos fuera del tope sería tener dos topes.
        state.voz_neuronal.aplicar(presupuesto);
        state.voces.locutores.aplicar(presupuesto);
    }

    if matches!(
        clave,
        SettingKey::AnnouncerStyle | SettingKey::AnnouncerVoices | SettingKey::VoiceProvider
    ) {
        aplicar_ajustes_de_locutores(&conn, &state.voces.locutores)?;
    }

    Ok(Setting {
        key: clave.as_str().to_owned(),
        value: settings::get(&conn, clave)?,
        affects_first_paint: clave.affects_first_paint(),
        plane: clave.plane(),
    })
}

/// Lleva a los locutores lo que está guardado: cómo leen, quién lee cada idioma y si
/// son ellos los elegidos para leer.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
pub fn aplicar_ajustes_de_locutores(
    conn: &rusqlite::Connection,
    locutores: &crate::voice::locutores::Locutores,
) -> NbResult<()> {
    use crate::voice::locutores::{estilo::Estilo, Eleccion};

    let texto = |clave| -> NbResult<String> {
        Ok(match settings::get(conn, clave)? {
            SettingValue::Text(valor) => valor,
            _ => String::new(),
        })
    };
    locutores.con_estilo(Estilo::leer(&texto(SettingKey::AnnouncerStyle)?));
    locutores.con_eleccion(Eleccion::leer(
        texto(SettingKey::VoiceProvider)? == "announcer",
        &texto(SettingKey::AnnouncerVoices)?,
    ));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{migrations, Database};

    /// Construye el informe sin pasar por Tauri, para poder probar la lógica
    /// aislada. La prueba del comando completo, con el estado inyectado, llega
    /// en la.
    fn informe(db: &Database) -> NbResult<HealthReport> {
        Ok(HealthReport {
            version: env!("CARGO_PKG_VERSION"),
            schema_version: db.schema_version()?,
        })
    }

    #[test]
    fn el_informe_reporta_la_version_del_manifiesto_y_del_esquema() {
        let db = Database::open_in_memory().expect("base en memoria");
        let report = informe(&db).expect("no falla");

        assert_eq!(report.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(report.schema_version, migrations::target_version());
    }

    /// El contrato con el frontend usa `camelCase`. Cambiarlo rompe la interfaz
    /// sin que ningún compilador lo detecte.
    #[test]
    fn el_informe_se_serializa_en_camel_case() {
        let db = Database::open_in_memory().expect("base en memoria");
        let json = serde_json::to_string(&informe(&db).expect("no falla")).expect("serializable");

        assert!(json.contains("schemaVersion"), "json inesperado: {json}");
        assert!(!json.contains("schema_version"));
    }
}

/// Paquete de diagnóstico, para verlo **antes** de guardarlo.
///
/// Devuelve el paquete estructurado y no el texto: la interfaz lo enseña por
/// partes —versión, componentes, registro— para que se pueda leer, que es lo que
/// convierte "exportar diagnósticos" en algo que alguien puede consentir.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede consultar el esquema.
#[tauri::command(async)]
pub fn diagnostics_preview(
    state: State<'_, AppState>,
) -> NbResult<crate::diagnostics::DiagnosticsPackage> {
    // La medida de disco no puede impedir un diagnóstico: si la base no
    // responde, lo demás del paquete sigue sirviendo para saber por qué.
    let almacenamiento = state
        .db
        .connection()
        .ok()
        .and_then(|conn| crate::diagnostics::medir_almacenamiento(&conn, &state.paths));

    crate::diagnostics::collect(
        &state.paths.logs,
        state.db.schema_version()?,
        state.monitor.snapshot(),
        almacenamiento,
    )
}

/// Qué pasó al abrir la biblioteca, cuando hubo que recuperarla.
///
/// Devuelve `null` en un arranque normal. Cuando devuelve algo, la interfaz lo
/// enseña: la biblioteca está vacía y el usuario no lo pidió, y una biblioteca
/// vacía sin explicación es exactamente la pérdida silenciosa que el producto existe
/// para impedir.
///
/// # Errors
///
/// Ninguno. Devuelve `NbResult` por uniformidad del puente.
#[tauri::command(async)]
pub fn recovery_report(
    state: State<'_, AppState>,
) -> NbResult<Option<crate::recovery::RecoveryReport>> {
    Ok(state.recovery.clone())
}

/// Guarda el paquete de diagnóstico donde el usuario haya elegido.
///
/// # Por qué escribe el runtime y no el webview
///
/// Porque la alternativa era darle al webview la capacidad de escribir cualquier
/// archivo. Un comando que solo sabe escribir el diagnóstico es una superficie
/// mucho más pequeña por exactamente el mismo resultado.
///
/// La ruta viene del **diálogo del sistema**, que es una elección explícita del
/// usuario, igual que al importar. Aun así se comprueba lo que se puede
/// comprobar: que el directorio destino existe, y que no se está escribiendo
/// encima de la base de datos ni de nada del directorio de datos, que sería una
/// forma muy tonta de perder una biblioteca.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si el destino no vale, [`NbError::StorageFailure`]
/// si la escritura falla, y los de montar el paquete.
#[tauri::command(async)]
pub fn save_diagnostics(state: State<'_, AppState>, path: String) -> NbResult<()> {
    let destino = destino_admisible(&state, &path)?;

    let almacenamiento = state
        .db
        .connection()
        .ok()
        .and_then(|conn| crate::diagnostics::medir_almacenamiento(&conn, &state.paths));

    let paquete = crate::diagnostics::collect(
        &state.paths.logs,
        state.db.schema_version()?,
        state.monitor.snapshot(),
        almacenamiento,
    )?;
    let texto = crate::diagnostics::render(&paquete)?;

    std::fs::write(&destino, texto).map_err(|error| {
        tracing::error!(error = %error, "no se pudo guardar el diagnóstico");
        NbError::StorageFailure
    })
}

/// Cuántas líneas del registro de salidas se devuelven.
///
/// El registro está acotado en la base, pero traerlo entero por el puente en
/// cada apertura de Ajustes sería mover doscientas filas para enseñar veinte.
const LINEAS_DEL_REGISTRO: usize = 60;

/// Lo que la interfaz enseña sobre la red.
///
/// Va todo junto porque son tres respuestas a una sola pregunta —¿qué sale de
/// este equipo?— y pedirlas por separado haría que la pantalla se pintara tres
/// veces con verdades parciales.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct NetworkReport {
    /// El interruptor general. Con él puesto, nada sale.
    pub offline: bool,
    pub consents: Vec<crate::net::Consent>,
    /// Lo que salió y lo que se intentó, de lo más reciente a lo más antiguo.
    pub log: Vec<crate::net::LogEntry>,
}

/// Estado de la salida de red: interruptor, permisos y registro.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn network_report(state: State<'_, AppState>) -> NbResult<NetworkReport> {
    let conn = state.db.connection()?;

    Ok(NetworkReport {
        offline: crate::net::is_offline(&conn)?,
        consents: crate::net::consents(&conn)?,
        log: crate::net::log(&conn, LINEAS_DEL_REGISTRO)?,
    })
}

/// Revoca un permiso de salida. Que no existiera no es un error.
///
/// **Solo revoca.** Conceder no está aquí a propósito: un permiso se da
/// respondiendo a una petición concreta, con el anfitrión y el propósito
/// delante, y un comando genérico de conceder permitiría que la interfaz los
/// diera por su cuenta. Quitar, en cambio, tiene que poder hacerse siempre y sin
/// que nadie lo pida.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el propósito no es uno de los cuatro.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn revoke_network_consent(
    state: State<'_, AppState>,
    host: String,
    purpose: String,
) -> NbResult<()> {
    let conn = state.db.connection()?;
    let purpose = crate::net::purpose_de(&purpose)?;
    crate::net::revoke(&conn, &host, purpose)?;
    tracing::info!(
        purpose = purpose.as_str(),
        "el usuario revocó un permiso de salida"
    );
    Ok(())
}

/// Qué se envía al salir con cada propósito, en lenguaje llano.
///
/// Sale del runtime y no de la interfaz porque vive junto al propósito: una
/// explicación en otro archivo se queda vieja en cuanto el propósito cambia, y
/// el criterio dice que el primer uso **dice qué texto se va a
/// enviar**.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si el propósito no es uno de los cuatro.
#[tauri::command(async)]
pub fn what_is_sent(purpose: String) -> NbResult<String> {
    Ok(crate::net::purpose_de(&purpose)?.what_is_sent().to_owned())
}

/// Los textos legales que viajan con la aplicación (`LICENSE`, `NOTICE` y
/// `THIRD-PARTY-NOTICES.md`), servidos desde el binario para la pantalla
/// `Acerca de`.
///
/// # Por qué cruzan por comando y no entran en el paquete de arranque
///
/// `THIRD-PARTY-NOTICES.md` ronda los 67 KB. Meterlo en el bundle de JavaScript
/// se comería más de la cuarta parte del presupuesto de arranque de 250 KB
/// (`performance-budgets.md`, sección 4.11) por una pantalla que solo se abre
/// cuando alguien entra a `Acerca de`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct LegalNotices {
    /// Texto íntegro de `LICENSE` (Apache License 2.0).
    pub license: String,
    /// Texto íntegro de `NOTICE` (sección 4 de Apache 2.0).
    pub notice: String,
    /// Texto íntegro de `THIRD-PARTY-NOTICES.md` generado por `pnpm notices`.
    pub third_party: String,
}

/// Devuelve `LICENSE`, `NOTICE` y `THIRD-PARTY-NOTICES.md` para `Acerca de`.
///
/// # Errors
///
/// No falla: los tres textos se incrustan en compilación desde la raíz del
/// repositorio, que son los mismos archivos que `bundle.resources` empaqueta en
/// el instalador.
///
/// Cota: tres textos fijos compilados en el binario (~78 KB en total).
#[tauri::command(async)]
pub fn legal_notices() -> NbResult<LegalNotices> {
    Ok(LegalNotices {
        license: include_str!("../../../LICENSE").to_owned(),
        notice: include_str!("../../../NOTICE").to_owned(),
        third_party: include_str!("../../../THIRD-PARTY-NOTICES.md").to_owned(),
    })
}
