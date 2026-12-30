//! Comandos IPC del dominio `estudio`.

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use super::acotar;
use crate::annotations;
use crate::error::NbResult;
use crate::notes;
use crate::AppState;

/// Cuántas tarjetas y conceptos hay guardados.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn study_counts(state: State<'_, AppState>) -> NbResult<crate::ai::cuaderno::StudyCounts> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::cuentas(&conn)
}

/// Notas propias del usuario, de la más reciente a la más antigua.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn list_notes(
    state: State<'_, AppState>,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<notes::Note>> {
    let conn = state.db.connection()?;
    notes::list(&conn, acotar(limit), offset)
}

/// Una nota por su identificador, o nada si ya no existe.
///
/// Existe por el tablero: una tarjeta abre su nota, y la nota puede no
/// estar entre las que la lista de Estudio tiene cargadas.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn find_note(state: State<'_, AppState>, id: String) -> NbResult<Option<notes::Note>> {
    let conn = state.db.connection()?;
    notes::find(&conn, &id)
}

/// Crea una nota propia.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si el título está vacío o repetido, o
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn create_note(
    state: State<'_, AppState>,
    title: String,
    body: String,
) -> NbResult<notes::Note> {
    let conn = state.db.connection()?;
    notes::create(&conn, &title, &body)
}

/// Edita una nota propia.
///
/// A diferencia de una anotación, una nota **sí se edita**: es del usuario y no
/// ancla a nada de nadie, así que no hay ancla que romper.
///
/// # Errors
///
/// [`NbError::DocumentNotFound`] si no existe, o [`NbError::StorageFailure`].
#[tauri::command(async)]
pub fn update_note(
    state: State<'_, AppState>,
    id: String,
    title: String,
    body: String,
) -> NbResult<notes::Note> {
    let conn = state.db.connection()?;
    notes::update(&conn, &id, &title, &body)
}

/// Borra una nota propia y sus enlaces.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn delete_note(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    notes::delete(&conn, &id)
}

/// Notas que apuntan a esta.
///
/// El retroenlace no se guarda: es el mismo enlace leído del otro lado, y por
/// eso no puede desincronizarse.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las notas del usuario que nombran a esta, no el catálogo.
#[tauri::command(async)]
pub fn note_backlinks(state: State<'_, AppState>, id: String) -> NbResult<Vec<notes::Note>> {
    let conn = state.db.connection()?;
    notes::backlinks(&conn, &id)
}

/// Cita una anotación desde una nota.
///
/// # Por qué el gesto va aquí y no en el cuerpo de la nota
///
/// Una nota cita a otra escribiendo `[[Título]]`, porque el título es lo que una
/// persona escribe y recuerda. Una anotación **no tiene nombre**: es un trozo de
/// un libro, y lo único que la identifica es dónde está. Así que se cita
/// señalándola, no nombrándola, y el enlace vive en su propia tabla en lugar de
/// derivarse del texto.
///
/// La asimetría no es un descuido: los dos referentes son distintos, y forzar la
/// misma sintaxis obligaría a escribir un identificador que nadie teclea.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la nota o la anotación no existen.
#[tauri::command(async)]
pub fn cite_annotation(
    state: State<'_, AppState>,
    note_id: String,
    annotation_id: String,
) -> NbResult<()> {
    let conn = state.db.connection()?;
    notes::link_annotation(&conn, &note_id, &annotation_id)
}

/// Deshace la cita. Que no existiera no es un error.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la operación falla.
#[tauri::command(async)]
pub fn uncite_annotation(
    state: State<'_, AppState>,
    note_id: String,
    annotation_id: String,
) -> NbResult<()> {
    let conn = state.db.connection()?;
    notes::unlink_annotation(&conn, &note_id, &annotation_id)
}

/// Los pasajes que una nota cita, con el libro del que salió cada uno.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: los pasajes que cita una nota.
#[tauri::command(async)]
pub fn cited_annotations(
    state: State<'_, AppState>,
    note_id: String,
) -> NbResult<Vec<annotations::LibraryAnnotation>> {
    let conn = state.db.connection()?;
    annotations::for_note(&conn, &note_id)
}

/// Notas que citan una anotación.
///
/// Es el retroenlace visto desde el documento, y como todos los retroenlaces de
/// este proyecto **no se guarda: se consulta**. Guardarlo aparte permitiría que
/// las dos direcciones dejaran de coincidir.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las notas que citan una anotación.
#[tauri::command(async)]
pub fn notes_citing(
    state: State<'_, AppState>,
    annotation_id: String,
) -> NbResult<Vec<notes::Note>> {
    let conn = state.db.connection()?;
    notes::notes_for_annotation(&conn, &annotation_id)
}

/// Quién generaría las funciones de estudio ahora, y si puede.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si las preferencias no se pueden leer.
#[tauri::command(async)]
pub fn study_availability(
    state: State<'_, AppState>,
) -> NbResult<crate::ai::subsistema::DisponibilidadDeEstudio> {
    state.ia.disponibilidad_de_estudio(&state.db, &state.net)
}

/// Hace una función de estudio sobre una parte de un documento, con quien eligió
/// la persona en Ajustes.
///
/// Tarda: con un modelo local, un par de minutos. Corre fuera del hilo de la
/// ventana, y [`cancel_study`] la corta.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si no hay quien genere.
/// - [`NbError::ConsentRequired`] si quien genera es externo y no se ha autorizado
///   salir a él: no sale nada, y la interfaz enseña a dónde y qué saldría.
/// - [`NbError::Cancelled`] si se canceló.
/// - [`NbError::DocumentNotFound`] si el alcance no tiene texto, y los de abrir el
///   documento o generar.
#[tauri::command(async)]
pub fn generate_study(
    state: State<'_, AppState>,
    function: crate::ai::estudio::Funcion,
    scope: crate::ai::estudio::AlcanceDeEstudio,
) -> NbResult<crate::ai::estudio::Generacion> {
    let documentos = crate::ai::generacion::DeLaBiblioteca {
        db: state.db.clone(),
        registry: std::sync::Arc::clone(&state.readers),
    };
    state.ia.estudiar(&state.db, &documentos, function, &scope)
}

/// Estima el texto que saldría para una parte de un documento, en caracteres y
/// tokens aproximados.
///
/// # Errors
///
/// Los de abrir el documento.
#[tauri::command(async)]
pub fn estimate_study_scope(
    state: State<'_, AppState>,
    scope: crate::ai::estudio::AlcanceDeEstudio,
) -> NbResult<crate::ai::estudio::EstimacionDeAlcance> {
    let documentos = crate::ai::generacion::DeLaBiblioteca {
        db: state.db.clone(),
        registry: std::sync::Arc::clone(&state.readers),
    };
    state.ia.estimar_alcance(&state.db, &documentos, &scope)
}

/// Corta la generación en curso, si la hay.
#[tauri::command(async)]
pub fn cancel_study(state: State<'_, AppState>) {
    state.ia.cancelar_estudio();
}

/// Guarda tarjetas y preguntas aceptadas. Todas o ninguna.
///
/// Cota: `cuaderno::MAXIMO_POR_GUARDADO` identificadores, los de las que se mandan,
/// que el runtime rechaza por encima.
///
/// # Errors
///
/// - [`NbError::Internal`] si alguna no cumple.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn save_study_cards(
    state: State<'_, AppState>,
    cards: Vec<crate::ai::cuaderno::NuevaTarjeta>,
) -> NbResult<Vec<String>> {
    let mut conn = state.db.connection()?;
    crate::ai::cuaderno::guardar_tarjetas(&mut conn, &cards)
}

/// Guarda una tarjeta o una pregunta escrita a mano.
///
/// # Errors
///
/// - [`NbError::Internal`] si no cumple.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn create_study_card(
    state: State<'_, AppState>,
    card: crate::ai::cuaderno::TarjetaPropia,
) -> NbResult<crate::ai::cuaderno::Tarjeta> {
    let mut conn = state.db.connection()?;
    crate::ai::cuaderno::crear_propia(&mut conn, card)
}

/// Una tanda de retos con lo que se ha marcado y consultado.
///
/// Cota: `practica::MAXIMO_DE_RETOS`, pida lo que pida la interfaz.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn study_challenges(
    state: State<'_, AppState>,
    seed: u32,
    limit: u32,
) -> NbResult<Vec<crate::practica::Reto>> {
    let conn = state.db.connection()?;
    crate::practica::retos(&conn, u64::from(seed), limit)
}

/// Los repasos de las últimas semanas y lo que toca en esta.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn study_progress(state: State<'_, AppState>) -> NbResult<crate::practica::Progreso> {
    let conn = state.db.connection()?;
    crate::practica::progreso(&conn)
}

/// Las tarjetas y preguntas guardadas, de un libro o de todos.
///
/// Si `due_only` es `Some(true)`, filtra por las que tocan hoy.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn study_cards(
    state: State<'_, AppState>,
    edition_id: Option<String>,
    due_only: Option<bool>,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<crate::ai::cuaderno::Tarjeta>> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::tarjetas(
        &conn,
        edition_id.as_deref(),
        due_only.unwrap_or(false),
        acotar(limit),
        offset,
    )
}

/// Registra la respuesta de repaso de una tarjeta o pregunta, recalculando
/// su intervalo, facilidad y próxima fecha según SM-2 determinista.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si no existe.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn review_study_card(
    state: State<'_, AppState>,
    id: String,
    rating: crate::ai::repaso_espaciado::CalificacionRepaso,
) -> NbResult<crate::ai::cuaderno::Tarjeta> {
    let mut conn = state.db.connection()?;
    crate::ai::cuaderno::responder_tarjeta(&mut conn, &id, rating)
}

/// Edita una tarjeta o una pregunta. Su procedencia no cambia.
///
/// # Errors
///
/// - [`NbError::Internal`] si no cumple.
/// - [`NbError::DocumentNotFound`] si no existe.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn edit_study_card(
    state: State<'_, AppState>,
    id: String,
    edit: crate::ai::cuaderno::EdicionDeTarjeta,
) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::editar_tarjeta(&conn, &id, &edit)
}

/// Descarta una tarjeta o una pregunta guardada.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn delete_study_card(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::borrar_tarjeta(&conn, &id)
}

/// Guarda conceptos aceptados. Uno que ya estaba en el libro junta sus fuentes.
///
/// Cota: `cuaderno::MAXIMO_POR_GUARDADO` identificadores, como `save_study_cards`.
///
/// # Errors
///
/// - [`NbError::Internal`] si alguno no cumple.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn save_concepts(
    state: State<'_, AppState>,
    concepts: Vec<crate::ai::cuaderno::NuevoConcepto>,
) -> NbResult<Vec<String>> {
    let mut conn = state.db.connection()?;
    crate::ai::cuaderno::guardar_conceptos(&mut conn, &concepts)
}

/// Los conceptos guardados, de un libro o de todos.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn concepts(
    state: State<'_, AppState>,
    edition_id: Option<String>,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<crate::ai::cuaderno::Concepto>> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::conceptos(&conn, edition_id.as_deref(), acotar(limit), offset)
}

/// Edita un concepto. Su procedencia no cambia.
///
/// # Errors
///
/// - [`NbError::Internal`] si no cumple.
/// - [`NbError::DocumentNotFound`] si no existe.
/// - [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn edit_concept(
    state: State<'_, AppState>,
    id: String,
    name: String,
    kind: crate::ai::salidas::TipoDeConcepto,
    description: String,
) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::editar_concepto(&conn, &id, &name, kind, &description)
}

/// Borra un concepto guardado.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn delete_concept(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::ai::cuaderno::borrar_concepto(&conn, &id)
}

/// Cuánto cabe en un tablero.
///
/// Lo decide el runtime y no la interfaz: es lo que ata el tablero al
/// presupuesto de nodos, y una interfaz que lo eligiera podría pintar un lienzo
/// infinito con otro nombre. La interfaz lo usa para dejar de ofrecer una columna
/// o una tarjeta más cuando ya no caben, en lugar de ofrecerla y fallar.
#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct BoardLimits {
    pub columns: u32,
    pub cards: u32,
}

/// Cuánto cabe en un tablero.
#[tauri::command(async)]
#[must_use]
pub const fn board_limits() -> BoardLimits {
    BoardLimits {
        columns: crate::boards::MAXIMO_DE_COLUMNAS as u32,
        cards: crate::boards::MAXIMO_DE_TARJETAS as u32,
    }
}

/// Los tableros que hay.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn boards_list(
    state: State<'_, AppState>,
    limit: u32,
    offset: u32,
) -> NbResult<Vec<crate::boards::Board>> {
    let conn = state.db.connection()?;
    crate::boards::listar(&conn, acotar(limit), offset)
}

/// Crea un tablero con sus primeras columnas, que nombra la interfaz en su idioma.
///
/// # Errors
///
/// - [`NbError::Internal`] si el nombre viene vacío o sobran columnas.
/// - [`NbError::StorageFailure`] si no se puede escribir.
#[tauri::command(async)]
pub fn boards_create(
    state: State<'_, AppState>,
    title: String,
    columns: Vec<String>,
) -> NbResult<crate::boards::Board> {
    let mut conn = state.db.connection()?;
    crate::boards::crear(&mut conn, &title, &columns)
}

/// Borra un tablero. **Las notas siguen donde estaban.**
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
#[tauri::command(async)]
pub fn boards_delete(state: State<'_, AppState>, id: String) -> NbResult<bool> {
    let conn = state.db.connection()?;
    crate::boards::borrar(&conn, &id)
}

/// Las columnas de un tablero con sus tarjetas, en orden.
///
/// Es la única lectura del tablero: las columnas y la lista equivalente se pintan
/// de esta misma respuesta, así que la lista no es un resumen.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: `boards::MAXIMO_DE_COLUMNAS` columnas y `boards::MAXIMO_DE_TARJETAS`
/// tarjetas, que el runtime no deja pasar al escribir.
#[tauri::command(async)]
pub fn board_columns(
    state: State<'_, AppState>,
    board_id: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let conn = state.db.connection()?;
    crate::boards::contenido(&conn, &board_id)
}

/// Añade una columna al final del tablero.
///
/// # Errors
///
/// - [`NbError::Internal`] si el nombre viene vacío o no caben más columnas.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_add_column(
    state: State<'_, AppState>,
    board_id: String,
    title: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::anadir_columna(&mut conn, &board_id, &title)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Cambia el nombre de una columna.
///
/// # Errors
///
/// - [`NbError::Internal`] si el nombre viene vacío o la columna no es del tablero.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_rename_column(
    state: State<'_, AppState>,
    board_id: String,
    column_id: String,
    title: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let conn = state.db.connection()?;
    crate::boards::renombrar_columna(&conn, &board_id, &column_id, &title)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Borra una columna y sus tarjetas. **Las notas siguen existiendo.**
///
/// # Errors
///
/// - [`NbError::Internal`] si la columna no es del tablero.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_delete_column(
    state: State<'_, AppState>,
    board_id: String,
    column_id: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::borrar_columna(&mut conn, &board_id, &column_id)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Lleva una columna a otro lugar del tablero.
///
/// # Errors
///
/// - [`NbError::Internal`] si la columna no es del tablero.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_move_column(
    state: State<'_, AppState>,
    board_id: String,
    column_id: String,
    position: u32,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::mover_columna(&mut conn, &board_id, &column_id, position as usize)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Pone una nota al final de una columna; si ya estaba en el tablero, la mueve.
///
/// # Errors
///
/// - [`NbError::Internal`] si la columna no es del tablero o no caben más tarjetas.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_add_note(
    state: State<'_, AppState>,
    board_id: String,
    column_id: String,
    note_id: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::poner_nota(&mut conn, &board_id, &column_id, &note_id)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Pone al final de una columna un enlace a otro tablero.
///
/// # Errors
///
/// - [`NbError::Internal`] si la columna no es del tablero, no caben más tarjetas
///   o el tablero se enlaza a sí mismo.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_add_link(
    state: State<'_, AppState>,
    board_id: String,
    column_id: String,
    links_to: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::poner_enlace(&mut conn, &board_id, &column_id, &links_to)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Crea una nota y la pone al final de una columna, en una sola escritura.
///
/// # Errors
///
/// - [`NbError::Internal`] si la columna no es del tablero o no caben más tarjetas.
/// - Lo que devuelva crear la nota.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_create_note(
    state: State<'_, AppState>,
    board_id: String,
    column_id: String,
    title: String,
    body: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::crear_nota_en(&mut conn, &board_id, &column_id, &title, &body)?;
    crate::boards::contenido(&conn, &board_id)
}

/// Lleva una tarjeta a un lugar de una columna, la misma u otra.
///
/// # Errors
///
/// - [`NbError::Internal`] si la tarjeta o la columna no son del tablero.
/// - [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_move_card(
    state: State<'_, AppState>,
    board_id: String,
    card_id: String,
    column_id: String,
    position: u32,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::mover_tarjeta(
        &mut conn,
        &board_id,
        &card_id,
        &column_id,
        position as usize,
    )?;
    crate::boards::contenido(&conn, &board_id)
}

/// Quita una tarjeta del tablero. La nota sigue existiendo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
///
/// Cota: la de `board_columns`.
#[tauri::command(async)]
pub fn board_remove_card(
    state: State<'_, AppState>,
    board_id: String,
    card_id: String,
) -> NbResult<Vec<crate::boards::BoardColumn>> {
    let mut conn = state.db.connection()?;
    crate::boards::quitar_tarjeta(&mut conn, &board_id, &card_id)?;
    crate::boards::contenido(&conn, &board_id)
}
