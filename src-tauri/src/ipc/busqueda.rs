//! Comandos IPC del dominio `busqueda`.

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::{acotar, destino_admisible};
use crate::error::{NbError, NbResult};
use crate::reader::Locator;
use crate::AppState;

/// Guarda el vocabulario consultado donde el usuario haya dicho, en CSV.
///
/// CSV y no otra cosa porque lo abre cualquier hoja de cálculo y Anki lo importa
/// sin configurar nada. Devuelve cuántas palabras salieron.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el destino no vale.
/// - [`NbError::StorageFailure`] si la consulta o la escritura fallan.
#[tauri::command(async)]
pub fn save_vocabulary(state: State<'_, AppState>, path: String) -> NbResult<u32> {
    let destino = destino_admisible(&state, &path)?;
    let conn = state.db.connection()?;
    let (texto, cuantas) = crate::vocabulary::exportar(&conn)?;
    drop(conn);
    std::fs::write(&destino, texto).map_err(|error| {
        tracing::error!(error = %error, "no se pudo guardar el vocabulario");
        NbError::StorageFailure
    })?;
    Ok(u32::try_from(cuantas).unwrap_or(u32::MAX))
}

/// Hace tarjetas de estudio con el vocabulario consultado, con la definición del
/// diccionario de aquí dentro en el reverso y sin salir a la red.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn vocabulary_to_cards(
    state: State<'_, AppState>,
) -> NbResult<crate::vocabulary::VocabularyCards> {
    let mut conn = state.db.connection()?;
    let registro = state.lookup.read().map_err(|_| {
        tracing::error!("el registro de proveedores de consulta quedó envenenado");
        NbError::Internal
    })?;
    crate::vocabulary::a_tarjetas(&mut conn, &registro)
}

/// Avance de la indexación de texto completo.
///
/// # Errors
///
/// No falla: la ausencia de avance también es información.
#[tauri::command(async)]
pub fn indexing_progress(state: State<'_, AppState>) -> NbResult<IndexingReport> {
    let avance = state.indexer.progress();

    // Cuánto de la biblioteca **se puede buscar**, contado en la base y no en
    // esta sesión. La tarjeta usaba lo indexado desde que se abrió la aplicación
    // más lo que quedaba en la cola, y sobre una biblioteca indexada a medias en
    // sesiones anteriores eso no era ningún porcentaje de nada.
    let (searchable, total) = state
        .db
        .connection()
        .ok()
        .and_then(|conn| {
            conn.query_row(
                "SELECT (SELECT count(*) FROM search_status WHERE state = 'searchable'),
                        (SELECT count(*) FROM editions)",
                [],
                |fila| Ok((fila.get::<_, i64>(0)?, fila.get::<_, i64>(1)?)),
            )
            .ok()
        })
        .unwrap_or((0, 0));

    Ok(IndexingReport {
        pending: avance.pending,
        indexed: avance.indexed,
        skipped: avance.skipped,
        failed: avance.failed,
        paused: avance.paused,
        pause_reason: avance.pause_reason.map(str::to_owned),
        searchable: u32::try_from(searchable).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
        storage: state.indexer.medida(),
    })
}

/// Detiene o reanuda la indexación.
///
/// Existe porque indexar una biblioteca grande es la tarea más cara que hace
/// esta aplicación, y quien esté haciendo otra cosa con el ordenador tiene que
/// poder decirle que espere. Lo que el runtime decide solo es la parada por
/// batería; esta es la del usuario, y son distintas a propósito: reanudar a mano
/// no debe hacer que se ignore una batería al 8 %.
///
/// # Errors
///
/// No falla.
#[tauri::command(async)]
pub fn set_indexing_paused(state: State<'_, AppState>, paused: bool) -> NbResult<()> {
    if paused {
        state.indexer.pause();
    } else {
        state.indexer.resume();
    }
    Ok(())
}

/// Avance de la indexación, tal y como cruza el puente.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct IndexingReport {
    pub pending: u32,
    pub indexed: u32,
    pub skipped: u32,
    pub failed: u32,
    pub paused: bool,
    /// Código canónico, nunca un mensaje: el texto lo pone la interfaz.
    pub pause_reason: Option<String>,
    /// Cuántas obras se pueden buscar por dentro, de todas las que hay.
    pub searchable: u32,
    pub total: u32,
    /// Lo que ocupa lo derivado y el tope vigente, de la última vez que el
    /// indexador lo midió. Es lo que explica por qué se paró.
    pub storage: Option<crate::diagnostics::DerivedStorage>,
}

/// Si un documento se puede buscar, y por qué no.
///
/// Lo que devuelve no es un booleano: "todavía no se ha indexado" y "no tiene
/// texto" son cosas distintas, y presentarlas igual haría que la interfaz
/// dijera "no" mientras la respuesta correcta es "aún no".
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn search_status(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<crate::search::SearchStatus> {
    let conn = state.db.connection()?;
    crate::search::status_of(&conn, &edition_id)
}

/// Busca en el alcance que se le diga.
///
/// Los tres alcances no son un filtro sobre un mismo resultado: son consultas
/// distintas contra índices distintos, y devuelven cosas distintas. El catálogo
/// devuelve **documentos**; el corpus y el documento abierto, **párrafos**.
/// Meter el título en el mismo índice que el texto haría que buscar un libro
/// devolviera doscientos párrafos que lo mencionan antes que el libro.
///
/// El acotado por colección viaja aquí y se resuelve en SQL. Traerse la
/// colección entera al webview para cruzarla allí es lo que
/// `docs/architecture/performance-budgets.md` prohíbe: una colección
/// de veinte mil libros cruzaría el puente en cada pulsación de tecla.
///
/// Una búsqueda nueva **corta** la anterior si sigue corriendo: la anterior
/// responde [`NbError::Cancelled`], que la interfaz ya descarta por obsoleta.
///
/// # Errors
///
/// - [`NbError::StorageFailure`] si la consulta falla.
/// - [`NbError::Cancelled`] si otra búsqueda la sustituyó mientras corría.
#[tauri::command(async)]
pub fn search(
    state: State<'_, AppState>,
    query: String,
    scope: crate::search::Scope,
    limit: usize,
    offset: usize,
) -> NbResult<crate::search::Results> {
    let conn = state.db.connection()?;
    // El turno se declara **después** de la conexión: se suelta antes que ella,
    // y así la interrupción nunca puede alcanzar la conexión cuando ya atiende a
    // otro comando. Ver `search::BusquedaEnCurso`.
    let turno = state.busqueda.empezar(&conn);
    // El límite se acota aquí y no se confía al webview: una petición con un
    // límite de un millón traería la biblioteca entera por el puente, y el
    // webview es zona no confiable.
    let limite = limit.clamp(1, 200);
    let resultados = crate::search::search(&conn, &query, &scope, limite, offset)?;

    /*
     * El pasaje de cada resultado se compone aquí y no dentro de la consulta,
     * porque no sale del índice: se relee del documento con el
     * locator del fragmento, y para eso hacen falta los lectores, que viven en
     * el estado y no en la base. Un resultado cuyo volumen está desconectado se
     * queda sin pasaje, y eso es la respuesta y no un hueco.
     */
    Ok(match resultados {
        crate::search::Results::Text(hits) => crate::search::Results::Text(
            crate::search::con_pasajes_mientras(&conn, &state.readers, &query, hits, || {
                turno.vigente()
            }),
        ),
        otros => otros,
    })
}

/// Rehace el índice de búsqueda desde cero.
///
/// Es la salida para cuando algo no cuadra y no se sabe por qué. No pide
/// confirmación destructiva porque no hay nada que perder: el índice es caché y
/// se rehace leyendo los documentos, que siguen donde estaban.
///
/// Devuelve cuántas ediciones han quedado encoladas. El trabajo ocurre en
/// segundo plano; este comando no espera a que termine, porque sobre una
/// biblioteca grande son horas.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn reindex(state: State<'_, AppState>) -> NbResult<usize> {
    let conn = state.db.connection()?;
    crate::search::reset(&conn)?;
    let encoladas = state.indexer.enqueue_missing(&conn)?;
    tracing::info!(
        encoladas,
        "índice de búsqueda rehecho a petición del usuario"
    );
    Ok(encoladas)
}

/// Consulta la selección en los proveedores instalados.
///
/// # Qué hace además de consultar
///
/// Dos cosas que la interfaz no puede hacer por sí sola:
///
/// 1. **Decide si se puede salir a la red**, leyendo el interruptor general. Un
///    proveedor que necesita red se omite con su motivo en lugar de fallar, que
///    es lo que permite al panel decir *"esto se quedó fuera porque estás sin
///    red"* en lugar de enseñar un hueco.
/// 2. **Apunta la palabra en el vocabulario** cuando un diccionario respondió y
///    la consulta traía dónde estaba leyendo. Ver [`crate::vocabulary`].
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el término está vacío o pasa de
///   [`MAXIMO_TERMINO`].
/// - [`NbError::ComponentUnavailable`] si esta instalación no tiene **ningún**
///   proveedor de consulta. Es distinto de que ninguno cubra el idioma: lo
///   primero hace que la interfaz oculte la función; lo segundo es una respuesta
///   vacía explicada.
/// - [`NbError::StorageFailure`] si no se puede leer el interruptor de red.
#[tauri::command(async)]
pub fn lookup_selection(
    state: State<'_, AppState>,
    term: String,
    context: Option<String>,
    language: Option<String>,
    edition_id: Option<String>,
    locator: Option<Locator>,
) -> NbResult<crate::lookup::Outcome> {
    let termino = crate::lookup::termino_valido(&term)?;

    let conn = state.db.connection()?;
    let permitir_red = !crate::net::is_offline(&conn)?;

    // El idioma lo sabe la obra, no la interfaz. Si no viene declarado se
    // resuelve aquí desde la edición: pedírselo al webview obligaría a que la
    // sesión lo transportara solo para esto, y a que dos sitios pudieran
    // discrepar sobre en qué idioma está un libro.
    let idioma = match (language, edition_id.as_deref()) {
        (Some(declarado), _) => Some(declarado),
        (None, Some(edicion)) => idioma_de_la_edicion(&conn, edicion),
        (None, None) => None,
    };

    let consulta = crate::lookup::Query {
        term: termino.to_owned(),
        context: context.map(|c| c.chars().take(crate::lookup::MAXIMO_TERMINO).collect()),
        language: idioma,
    };

    let registro = state.lookup.read().map_err(|_| {
        tracing::error!("el registro de proveedores de consulta quedó envenenado");
        NbError::Internal
    })?;
    let resultado = registro.lookup(&consulta, permitir_red)?;
    drop(registro);

    if let (Some(edition_id), Some(locator)) = (edition_id, locator) {
        apuntar_vocabulario(&conn, &edition_id, &locator, termino, &resultado);
    }

    Ok(resultado)
}

/// Idioma de una edición, o el de su obra si la edición no lo declara.
///
/// Devuelve `None` cuando no se sabe, que **no** es lo mismo que un idioma que
/// nadie cubre: sin idioma declarado el registro ofrece la consulta a todos los
/// proveedores, porque es mejor una consulta de más que ninguna.
fn idioma_de_la_edicion(conn: &rusqlite::Connection, edition_id: &str) -> Option<String> {
    conn.query_row(
        "SELECT coalesce(e.language, w.original_language)
           FROM editions e JOIN works w ON w.id = e.work_id
          WHERE e.id = ?1",
        [edition_id],
        |row| row.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
}

/// Apunta en el vocabulario la primera definición que haya respondido.
///
/// # Por qué la primera y no todas
///
/// Porque lo que se aprende es la palabra, no cada acepción: guardar una fila
/// por diccionario instalado multiplicaría la lista sin añadir nada que
/// estudiar. Y **solo diccionario**: una traducción de una frase entera no es
/// vocabulario, y dejaría la lista con párrafos dentro.
///
/// Un fallo al apuntar no rompe la consulta: la palabra ya está en pantalla, y
/// perder el apunte es peor que nada pero mucho menos que perder la respuesta.
fn apuntar_vocabulario(
    conn: &rusqlite::Connection,
    edition_id: &str,
    locator: &Locator,
    termino: &str,
    resultado: &crate::lookup::Outcome,
) {
    let Some(entrada) = resultado
        .entries
        .iter()
        .find(|e| e.kind == crate::lookup::LookupKind::Dictionary)
    else {
        return;
    };

    if let Err(error) = crate::vocabulary::record(
        conn,
        edition_id,
        &entrada.provider_id,
        &entrada.headword,
        termino,
        locator,
    ) {
        tracing::warn!(
            code = error.code(),
            "no se pudo apuntar una palabra en el vocabulario"
        );
    }
}

/// El vocabulario consultado, de lo más reciente a lo más antiguo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn list_vocabulary(
    state: State<'_, AppState>,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<crate::vocabulary::VocabularyItem>> {
    let conn = state.db.connection()?;
    crate::vocabulary::list(&conn, acotar(limit), offset)
}

/// Borra una palabra del vocabulario.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn delete_vocabulary(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::vocabulary::delete(&conn, &id)
}

/// Borra el vocabulario entero. Devuelve cuántas palabras se borraron.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn clear_vocabulary(state: State<'_, AppState>) -> NbResult<usize> {
    let conn = state.db.connection()?;
    crate::vocabulary::clear(&conn)
}

/// Autoriza a un proveedor de consulta a salir a un destino.
///
/// # Por qué se autoriza un proveedor y no un anfitrión suelto
///
/// Porque un comando que aceptara cualquier anfitrión convertiría al webview en
/// el sitio donde se decide a dónde sale la aplicación. Aquí el runtime pregunta
/// al registro si **algún proveedor instalado reconoce ese anfitrión como
/// suyo**, y solo entonces concede. El destino lo propuso el propio runtime al
/// omitir la consulta, así que la interfaz devuelve lo que recibió.
///
/// El propósito es siempre `lookup`, y no un parámetro: un permiso para
/// consultar no puede convertirse en un permiso para descargar.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si no es un anfitrión `https` válido o si
///   ningún proveedor lo reconoce.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn allow_lookup_host(state: State<'_, AppState>, host: String) -> NbResult<()> {
    // Se normaliza por el mismo camino que la puerta: si aquí se guardara
    // `ES.Wikipedia.org` y allí se buscara `es.wikipedia.org`, el permiso
    // existiría y no serviría.
    let anfitrion = crate::net::host_de(&format!("https://{host}/"))?;

    let reconocido = state
        .lookup
        .read()
        .map_err(|_| {
            tracing::error!("el registro de proveedores de consulta quedó envenenado");
            NbError::Internal
        })?
        .algun_proveedor_usa(&anfitrion);

    if !reconocido {
        tracing::warn!("se pidió autorizar un destino que ningún proveedor usa");
        return Err(NbError::PathNotAllowed);
    }

    let conn = state.db.connection()?;
    crate::net::grant(&conn, &anfitrion, crate::net::Purpose::Lookup)?;
    tracing::info!("el usuario autorizó un destino de consulta");
    Ok(())
}
