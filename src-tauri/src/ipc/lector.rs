//! Comandos IPC del dominio `lector`.

use tauri::State;

use super::{acotar, destino_admisible};
use crate::annotations::{self, Annotation, Edit, NewAnnotation, OutlineEntry};
use crate::db::catalog::AnnotationKind;
use crate::error::{NbError, NbResult};
use crate::reader::{Locator, PageSize, Rendered, Resolution, SessionInfo, TextLayer};
use crate::AppState;

/// Abre un documento para leerlo y devuelve lo que el formato sabe hacer.
///
/// Es el comando del que depende toda la interfaz del lector: lo que devuelve en
/// `capabilities` es lo que se pinta. La interfaz **no decide** qué controles
/// existen; si lo decidiera, el día que entre un formato nuevo habría que
/// acordarse de ir a la pantalla a enseñárselo.
///
/// El identificador de archivo es lo único que cruza el puente, y viene del
/// catálogo: ninguna ruta llega desde el webview, así que no hay ruta que
/// canonicalizar ni ámbito que comprobar aquí. La ruta la pone el runtime desde
/// su propia base de datos.
///
/// Abrir dos veces el mismo documento devuelve la misma sesión, con la posición
/// donde estaba. Es deliberado: identificadores de sesión obligarían a la
/// interfaz a llevar la cuenta, y el día que se le olvide uno el usuario tendría
/// el mismo libro abierto dos veces.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si no hay tal archivo en el catálogo.
/// - [`NbError::FileNotFound`] si lo hay pero no está disponible: volumen
///   desconectado, permisos, soporte dañado.
/// - [`NbError::ComponentUnavailable`] si esta instalación no tiene proveedor
///   para ese formato. No es lo mismo que el documento esté roto.
/// - [`NbError::DocumentCorrupted`] si el documento no se deja abrir.
#[tauri::command(async)]
pub fn open_document(state: State<'_, AppState>, file_id: String) -> NbResult<SessionInfo> {
    let sesion = state.sessions.open(&state.db, &state.readers, &file_id)?;
    let info = sesion.info_al_dia()?;

    /*
     * Lo que se abre y todavía no se puede buscar pasa delante de todo, y no
     * espera al presupuesto de disco: la búsqueda cubre siempre lo que se
     * ha leído, que es lo que promete la página. Antes esa promesa
     * estaba escrita y no la cumplía nada: el indexador seguía el orden de
     * importación, y con el presupuesto alcanzado no indexaba ni lo abierto.
     */
    if let Ok(conn) = state.db.connection() {
        if matches!(
            crate::search::status_of(&conn, &info.edition_id),
            Ok(crate::search::SearchStatus::Pending)
        ) {
            state.indexer.enqueue_prioritario(&info.edition_id);
        }
    }

    Ok(info)
}

/// Cierra una sesión de lectura y suelta lo que retenía.
///
/// Cerrar lo que no está abierto no es un error: la interfaz puede llamar a esto
/// al desmontar un componente sin saber si llegó a abrirse, y convertir eso en
/// un fallo solo produciría manejo de errores que no arregla nada.
///
/// # Errors
///
/// [`NbError::Internal`] si el estado compartido quedó envenenado por un pánico.
#[tauri::command(async)]
pub fn close_document(state: State<'_, AppState>, file_id: String) -> NbResult<()> {
    state.sessions.close(&file_id)
}

/// Apunta dónde está leyendo el usuario ahora.
///
/// Devuelve con qué precisión se resolvió, no un acuse: si el locator ya no
/// resuelve exactamente, la interfaz **avisa**. Tragárselo sería colocar al
/// usuario en un sitio parecido sin decírselo, que es lo que ADR-004 impide.
///
/// La escritura la agrupa el registrador de progreso, así que llamar a esto en
/// cada línea que se desplaza no escribe en cada línea. Lo que sí hace falta es
/// llamar a `close_document` al terminar: es lo que vacía lo pendiente.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto, o si el
///   locator no se resuelve por ninguna vía de la cascada.
/// - [`NbError::SchemaMismatch`] si el locator viene de una versión posterior.
#[tauri::command(async)]
pub fn save_progress(
    state: State<'_, AppState>,
    file_id: String,
    locator: Locator,
) -> NbResult<Resolution> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.go_to(&locator)
}

/// Escribe ya la última posición apuntada del documento abierto, sin cerrarlo.
///
/// La llama el lector al dejar de verse con el libro todavía abierto: el
/// antirrebote de [`save_progress`] deja la última posición sin escribir hasta el
/// siguiente movimiento, y quien va a la biblioteca a mitad de capítulo vería allí
/// una barra distinta de la del lector. No mueve nada ni abre sesión.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn flush_progress(state: State<'_, AppState>, file_id: String) -> NbResult<()> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.write_pending()
}

/// Pinta una posición del documento abierto.
///
/// Sin `locator`, la posición actual. Con él, cualquier otra: la superficie de
/// lectura pinta la página siguiente antes de que el usuario llegue, y pedirla
/// **no mueve el progreso**. Si pintar moviera, adelantar una página adelantaría
/// la lectura de algo que nadie ha leído.
///
/// Lo que devuelve es o marcado **ya saneado en Rust** o la **ruta** de una
/// imagen que el webview pide por el protocolo de assets. Nunca bytes por el
/// canal JSON: `docs/architecture/data-flows.md`.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - Los del formato al resolver o al pintar.
#[tauri::command(async)]
pub fn render_document(
    state: State<'_, AppState>,
    file_id: String,
    locator: Option<Locator>,
) -> NbResult<Rendered> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    match locator {
        Some(l) => sesion.render_at(&l),
        None => sesion.render(),
    }
}

/// A qué ritmo se lee una edición, sacado de sus sesiones de lectura.
///
/// Nulo si no hay bastante lectura para decirlo: una estimación inventada es peor
/// que ninguna. Lo que falta lo calcula la interfaz con la posición de ahora.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
#[tauri::command(async)]
pub fn reading_pace(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<Option<crate::reader::progress::ReadingPace>> {
    let conn = state.db.connection()?;
    crate::reader::progress::ritmo(&conn, &edition_id)
}

/// Quién sale en el libro abierto, dónde y con quién se cruza.
///
/// Local y sin IA. **Hasta donde se ha leído**, salvo que se pida `whole`: lo que
/// viene después no se nombra. El recorrido del texto se hace la primera vez y vive
/// lo que vive el documento abierto. Ver `nb_books_lector::mundo`.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - [`NbError::FormatUnsupported`] si no tiene texto.
///
/// Cota: `MAXIMO_DE_NOMBRES` nombres y `MAXIMO_DE_CRUCES` cruces.
#[tauri::command(async)]
pub fn book_world(
    state: State<'_, AppState>,
    file_id: String,
    whole: bool,
) -> NbResult<crate::mundo::BookWorld> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.world(whole)
}

/// Los pasajes donde sale un nombre del libro abierto, o donde coincide con otro.
///
/// # Errors
///
/// Los de [`book_world`].
///
/// Cota: `mundo::MAXIMO_DE_PASAJES`.
#[tauri::command(async)]
pub fn world_passages(
    state: State<'_, AppState>,
    file_id: String,
    name: String,
    with: Option<String>,
    whole: bool,
) -> NbResult<Vec<crate::mundo::WorldPassage>> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.world_passages(&name, with.as_deref(), whole)
}

/// Corrige un nombre del libro abierto y devuelve cómo queda su mundo.
///
/// # Errors
///
/// - Los de [`book_world`].
/// - [`NbError::Internal`] si el nombre está vacío o se une a sí mismo.
///
/// Cota: la de [`book_world`].
#[tauri::command(async)]
pub fn change_book_name(
    state: State<'_, AppState>,
    file_id: String,
    name: String,
    change: crate::mundo::NameChange,
    whole: bool,
) -> NbResult<crate::mundo::BookWorld> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.change_name(&name, &change)?;
    sesion.world(whole)
}

/// La narración que trae el propio libro para un capítulo, si la trae.
///
/// Es la superposición de EPUB 3 del capítulo -Media Overlays- con su audio ya
/// extraído a la caché, que la interfaz pide por el protocolo de assets, y un tramo
/// por `par` con su `Locator`. Nula en un capítulo o un libro que no la trae.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - [`NbError::DocumentCorrupted`] si la superposición no se deja leer o su
///   audio no se puede extraer.
#[tauri::command(async)]
pub fn synchronized_audio(
    state: State<'_, AppState>,
    file_id: String,
    href: String,
) -> NbResult<Option<crate::reader::SynchronizedAudio>> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.synchronized_audio(&href)
}

/// Tamaño intrínseco de la página que se pinta en una posición.
///
/// La interfaz lo necesita **antes** de tener la imagen para reservar el hueco:
/// pedirlo después es pedirlo cuando el salto de maquetación ya ha ocurrido.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - [`NbError::FormatUnsupported`] si el formato no se pinta como imagen. Un
///   EPUB no tiene tamaño de página: lo tiene la ventana.
#[tauri::command(async)]
pub fn page_size(
    state: State<'_, AppState>,
    file_id: String,
    locator: Option<Locator>,
) -> NbResult<PageSize> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    let locator = match locator {
        Some(l) => l,
        None => sesion.current()?,
    };
    sesion.page_size(&locator)
}

/// Capa de texto de la posición, para superponerla sobre la imagen.
///
/// Es lo que hace que un PDF no sea una imagen opaca para un lector de pantalla,
/// y lo que permite seleccionar de verdad en lugar de dibujar un rectángulo
/// encima. Una página sin texto se devuelve **declarada como ausente**, que es
/// distinto de una lista vacía: una lista vacía es indistinguible de una página
/// en blanco.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - [`NbError::FormatUnsupported`] si el formato no se pinta como imagen.
#[tauri::command(async)]
pub fn text_layer(
    state: State<'_, AppState>,
    file_id: String,
    locator: Option<Locator>,
) -> NbResult<TextLayer> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    let locator = match locator {
        Some(l) => l,
        None => sesion.current()?,
    };
    sesion.text_layer(&locator)
}

/// Ancla una cita que el usuario acaba de seleccionar.
///
/// **La cita se busca en el documento, no se cree.** La selección la hace el
/// webview, que es zona no confiable, y la cita es lo que sostiene el segundo
/// escalón de la cascada de ADR-004: una cita que no esté en el documento
/// produciría una anotación imposible de reanclar, y el usuario no se enteraría
/// hasta perderla.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si el documento no está abierto o la cita no
///   aparece en él.
/// - [`NbError::PathNotAllowed`] si la cita está vacía.
/// - [`NbError::FormatUnsupported`] si el formato no tiene texto.
#[tauri::command(async)]
pub fn locator_for_selection(
    state: State<'_, AppState>,
    file_id: String,
    quote: String,
    before: Option<String>,
) -> NbResult<Locator> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.locator_for_selection(&quote, before.as_deref().unwrap_or_default())
}

/// Crea una anotación anclada a un Locator.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si es un resaltado sin cita: sin ella no hay
///   segundo escalón de la cascada de ADR-004, así que se perdería en cuanto el
///   documento cambiase.
/// - [`NbError::FormatUnsupported`] si es un trazo libre sin geometría: una marca
///   invisible que ocupa sitio y no se puede pintar. La base también lo rechaza,
///   pero decirlo aquí da un código que la interfaz sabe traducir en lugar de un
///   fallo de almacenamiento que no explica nada.
/// - [`NbError::StorageFailure`] si la edición no existe o la escritura falla.
#[tauri::command(async)]
pub fn create_annotation(
    state: State<'_, AppState>,
    edition_id: String,
    kind: AnnotationKind,
    body: Option<String>,
    target: Locator,
    payload: Option<String>,
) -> NbResult<Annotation> {
    if kind == AnnotationKind::Drawing && payload.is_none() {
        return Err(NbError::FormatUnsupported);
    }
    let conn = state.db.connection()?;
    annotations::create(
        &conn,
        &NewAnnotation {
            edition_id,
            kind,
            body,
            target,
            payload,
        },
    )
}

/// Edita una anotación: da de baja la anterior y devuelve la nueva.
///
/// Devuelve una anotación con **identificador nuevo**. La interfaz tiene que
/// quedarse con ese, no con el que envió: el anterior sigue existiendo y ya no
/// es el vigente.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si no existe o si ya estaba dada de baja.
/// - [`NbError::PathNotAllowed`] si el ancla nueva deja un resaltado sin cita.
#[tauri::command(async)]
pub fn edit_annotation(
    state: State<'_, AppState>,
    id: String,
    body: Option<Option<String>>,
    target: Option<Locator>,
) -> NbResult<Annotation> {
    let mut conn = state.db.connection()?;
    annotations::edit(&mut conn, &id, &Edit { body, target })
}

/// Guarda las anotaciones de una edición donde el usuario haya dicho: en el JSON de
/// W3C, o en Markdown o texto plano con su cita y su localizador.
///
/// El comando de exportar devuelve el JSON y no escribe: así se decidió, y
/// elegir destino es del diálogo nativo. Esto es la otra mitad, la que faltaba:
/// antes `export_annotations` existía y **no lo llamaba nadie**,
/// así que el criterio "el archivo exportado es legible sin NB Books" se cumplía
/// en una prueba y no en el producto, porque el archivo no se podía producir.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el destino no vale.
/// - [`NbError::StorageFailure`] si la consulta o la escritura fallan.
#[tauri::command(async)]
pub fn save_annotations(
    state: State<'_, AppState>,
    edition_id: String,
    path: String,
    format: Option<String>,
    language: Option<String>,
) -> NbResult<()> {
    let destino = destino_admisible(&state, &path)?;

    let conn = state.db.connection()?;
    // En Markdown o en texto plano se lee sin NB Books; sin formato, el JSON
    // de W3C que entienden otras herramientas, que es lo que había.
    let texto = match format.as_deref().and_then(annotations::texto::Formato::de) {
        Some(formato) => annotations::texto::exportar(
            &conn,
            &edition_id,
            formato,
            language.as_deref().unwrap_or("es"),
        )?,
        None => serde_json::to_string_pretty(&annotations::web::export(&conn, &edition_id)?)
            .map_err(|_| NbError::Internal)?,
    };
    drop(conn);

    std::fs::write(&destino, texto).map_err(|error| {
        tracing::error!(error = %error, "no se pudieron guardar las anotaciones");
        NbError::StorageFailure
    })
}

/// Anotaciones de **toda** la biblioteca, de la más reciente a la más antigua.
///
/// Es el otro alcance del mismo dato: `annotation_outline` da las del documento
/// abierto en orden de lectura, y esto da las de todos los documentos por fecha.
/// La frontera es la misma que separa la búsqueda de catálogo de la de corpus.
///
/// **No dice dónde ha quedado cada una.** Saberlo exigiría abrir los sesenta
/// documentos, y desde Estudio no se está leyendo ninguno: el reanclaje se
/// resuelve al abrir, que es cuando significa algo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla o si alguna anotación tiene
/// el ancla ilegible.
#[tauri::command(async)]
pub fn library_annotations(
    state: State<'_, AppState>,
    kind: Option<AnnotationKind>,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<annotations::LibraryAnnotation>> {
    let conn = state.db.connection()?;
    annotations::library(&conn, kind, acotar(limit), offset)
}

/// Cuántas anotaciones hay de cada clase, para no ofrecer un filtro vacío.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn annotation_counts(state: State<'_, AppState>) -> NbResult<annotations::AnnotationCounts> {
    let conn = state.db.connection()?;
    annotations::counts(&conn)
}

/// Todas las versiones de una anotación, de la más antigua a la más reciente.
///
/// # Errors
///
/// [`NbError::DocumentNotFound`] si el identificador no existe.
///
/// Cota: las versiones de una anotación, que las escribe quien la edita a mano.
#[tauri::command(async)]
pub fn annotation_history(state: State<'_, AppState>, id: String) -> NbResult<Vec<Annotation>> {
    let conn = state.db.connection()?;
    annotations::history(&conn, &id)
}

/// Da de baja una anotación. La fila se conserva.
///
/// # Errors
///
/// [`NbError::DocumentNotFound`] si no existe. Darla de baja dos veces no lo es:
/// la interfaz puede pedirlo sin saber si ya ocurrió.
#[tauri::command(async)]
pub fn delete_annotation(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    annotations::delete(&conn, &id)
}

/// Panel de anotaciones del documento abierto, en orden de lectura.
///
/// En orden de lectura y no por fecha: el panel acompaña a quien está leyendo, y
/// una lista por fecha obliga a buscar en ella al pasar de capítulo. Las que no
/// se pudieron colocar van al final, marcadas, en la **misma** lista: esconderlas
/// en otra pestaña las convertiría en algo que se descubre por casualidad.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si ese documento no está abierto.
/// - [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las anotaciones de un documento, no las de la biblioteca.
#[tauri::command(async)]
pub fn annotation_outline(
    state: State<'_, AppState>,
    file_id: String,
) -> NbResult<Vec<OutlineEntry>> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    sesion.outline()
}

/// Pone un marcador en la posición actual del documento abierto.
///
/// La posición la pone el runtime, no el webview: el marcador tiene que caer
/// donde está la lectura, y dejar que el webview mande un locator abriría la
/// puerta a marcar un sitio que no es donde el usuario está.
///
/// # Errors
///
/// [`NbError::DocumentNotFound`] si ese documento no está abierto.
#[tauri::command(async)]
pub fn create_bookmark(state: State<'_, AppState>, file_id: String) -> NbResult<Annotation> {
    let sesion = state
        .sessions
        .get(&file_id)?
        .ok_or(NbError::DocumentNotFound)?;
    let conn = state.db.connection()?;
    annotations::bookmark(&conn, &sesion.info().edition_id, &sesion.current()?)
}

/// El lector está pintando: la generación de fondo se aparta un momento.
///
/// Lo llama el lector al desplazar o pasar página, y solo con un trabajo en
/// marcha.
///
/// # Errors
///
/// Ninguno: se declara por el contrato del puente.
#[tauri::command(async)]
pub fn reader_activity(state: State<'_, AppState>) -> NbResult<()> {
    state.vectores.apuntar_actividad_del_lector();
    Ok(())
}

/// El lector publica dónde está, para el teléfono que lo maneja.
///
/// Sin forma fija a propósito: es lo que el lector ya sabe de sí mismo
/// (edición, título, Locator, progresión, capítulo, modo), y el servidor solo lo
/// reenvía. Lo acota el tamaño, no el esquema.
///
/// # Errors
///
/// [`NbError::Internal`] si el estado no cabe en lo razonable.
#[tauri::command(async)]
pub fn reader_publish_state(state: State<'_, AppState>, reader: serde_json::Value) -> NbResult<()> {
    if reader.to_string().len() > 16 * 1024 {
        return Err(NbError::Internal);
    }
    state.puente.publicar(reader);
    Ok(())
}
