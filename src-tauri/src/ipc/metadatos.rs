//! Comandos IPC del dominio `metadatos`.

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::error::{NbError, NbResult};
use crate::events::DomainEvent;
use crate::AppState;

/// Autoriza el catálogo abierto de metadatos desde la propia ficha.
///
/// Sin esto, "Completar desde un catálogo" se quedaba en "Falta autorizar. Se hace
/// en Ajustes", cuando Descubrir ofrece "Autorizar" en el sitio. El anfitrión es
/// fijo y no un parámetro: la interfaz no puede pedir permiso para otro.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn allow_metadata_host(state: State<'_, AppState>) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::net::grant(
        &conn,
        crate::metadata_online::HOST_CATALOGO,
        crate::net::Purpose::Metadata,
    )?;
    tracing::info!("el usuario autorizó el catálogo de metadatos");
    Ok(())
}

/// Qué pasó al aplicar un candidato del catálogo.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct EnrichReport {
    /// Campos que se escribieron: el usuario no había decidido ninguno.
    pub applied: u32,
    /// Campos que **no** se escribieron porque había una edición manual, y
    /// quedaron como propuesta para que la interfaz pueda ofrecerlos.
    pub suggested: u32,
    /// Campos en los que no había nada que cambiar, o cuyo valor ya se rechazó.
    pub unchanged: u32,
}

/// Busca en el catálogo abierto candidatos para completar una edición.
///
/// **Explícita, nunca automática al importar.** Es el criterio: una
/// biblioteca de ciento cincuenta mil obras que consultara sola al importar
/// haría ciento cincuenta mil peticiones que nadie pidió.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si la edición no existe.
/// - [`NbError::NetworkDisabled`], [`NbError::ConsentRequired`] o
///   [`NbError::NetworkFailure`] según lo que diga la puerta.
///
/// Cota: los candidatos que devuelve el proveedor, que los acota él.
#[tauri::command(async)]
pub fn search_online_metadata(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<Vec<crate::metadata_online::Candidate>> {
    let conn = state.db.connection()?;

    // Se busca por lo que ya se sabe del libro, que sale del catálogo local y no
    // de la interfaz: lo que se manda fuera tiene que ser lo que hay, no lo que
    // el webview diga que hay.
    let (titulo, autor): (String, Option<String>) = conn
        .query_row(
            "SELECT e.title,
                    (SELECT c.name FROM edition_contributors ec
                       JOIN contributors c ON c.id = ec.contributor_id
                      WHERE ec.edition_id = e.id AND ec.role = 'author'
                      ORDER BY ec.position LIMIT 1)
               FROM editions e WHERE e.id = ?1",
            [&edition_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map(Some)
        .or_else(|error| match error {
            rusqlite::Error::QueryReturnedNoRows => Ok(None),
            otro => Err(otro),
        })
        .map_err(|error| {
            tracing::error!(error = %error, "no se pudo leer la edición");
            NbError::StorageFailure
        })?
        .ok_or(NbError::DocumentNotFound)?;

    drop(conn);
    crate::metadata_online::buscar(&state.db, &state.net, &titulo, autor.as_deref())
}

/// Aplica un candidato a una edición, campo por campo.
///
/// **Nada de esto sobrescribe una edición manual**: cada campo pasa por la regla
/// de procedencia, que lo deja como propuesta en lugar de escribirlo.
/// Y lo que el usuario rechazó no se vuelve a ofrecer.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
#[tauri::command(async)]
pub fn apply_online_metadata(
    state: State<'_, AppState>,
    edition_id: String,
    candidate: crate::metadata_online::Candidate,
) -> NbResult<EnrichReport> {
    let conn = state.db.connection()?;
    let resultados = crate::metadata_online::aplicar(&conn, &edition_id, &candidate)?;
    drop(conn);

    let mut informe = EnrichReport {
        applied: 0,
        suggested: 0,
        unchanged: 0,
    };
    for (_, resultado) in resultados {
        match resultado {
            crate::metadata::Outcome::Applied => informe.applied += 1,
            crate::metadata::Outcome::Suggested(_) => informe.suggested += 1,
            crate::metadata::Outcome::Unchanged => informe.unchanged += 1,
        }
    }
    if informe.applied > 0 {
        state.bus.emit(DomainEvent::MetadataUpdated { edition_id });
    }
    Ok(informe)
}

/// Los campos de una edición que el usuario puede corregir a mano desde la ficha.
///
/// Lista cerrada y en el runtime: el nombre viaja como texto desde el webview, y
/// lo que no esté aquí no se escribe. El autor no está porque no es un campo de
/// la edición sino un contribuidor compartido con otras obras; corregirlo aquí
/// renombraría a esa persona en toda la biblioteca.
fn campo_editable(nombre: &str) -> Option<crate::metadata::Field> {
    use crate::metadata::Field;
    Some(match nombre {
        "title" => Field::Title,
        "subtitle" => Field::Subtitle,
        "publisher" => Field::Publisher,
        "published_date" => Field::PublishedDate,
        "language" => Field::Language,
        "series_title" => Field::SeriesTitle,
        "series_index" => Field::SeriesIndex,
        "description" => Field::Description,
        _ => return None,
    })
}

/// Corrige a mano un campo de una edición.
///
/// Lo escrito por el usuario gana siempre, sobre lo extraído del archivo, lo de
/// Calibre y lo que llegue en línea (`metadata::set_manual`), y retira las
/// propuestas vivas de ese campo. Un valor vacío deja el campo vacío, salvo el
/// título, que una obra no puede perder.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si el campo no es de los editables o se intenta
///   dejar el título vacío.
/// - [`NbError::StorageFailure`] si la edición no existe o la escritura falla.
#[tauri::command(async)]
pub fn edit_edition_field(
    state: State<'_, AppState>,
    edition_id: String,
    field: String,
    value: Option<String>,
) -> NbResult<()> {
    let campo = campo_editable(&field).ok_or(NbError::PathNotAllowed)?;
    let valor = value.as_deref().map(str::trim).filter(|v| !v.is_empty());
    if valor.is_none() && campo == crate::metadata::Field::Title {
        return Err(NbError::PathNotAllowed);
    }
    let conn = state.db.connection()?;
    crate::metadata::set_manual(&conn, &edition_id, campo, valor)?;
    drop(conn);
    state.bus.emit(DomainEvent::MetadataUpdated { edition_id });
    Ok(())
}

/// Descarga la portada de un candidato y la deja registrada en la edición.
///
/// # Errors
///
/// - [`NbError::PathNotAllowed`] si la dirección no es del anfitrión de
///   portadas. Se comprueba en el runtime: la dirección viene del webview.
/// - Los de la puerta de red, o [`NbError::StorageFailure`] al escribir.
#[tauri::command(async)]
pub fn fetch_online_cover(
    state: State<'_, AppState>,
    edition_id: String,
    url: String,
) -> NbResult<String> {
    let portada = crate::metadata_online::descargar_portada(
        &state.db,
        &state.net,
        &crate::metadata_online::carpeta_de_portadas(&state.paths.cache),
        &edition_id,
        &url,
    )?;
    crate::portadas::invalidar_libro(&state.paths, &edition_id);
    state.bus.emit(DomainEvent::MetadataUpdated { edition_id });
    Ok(portada)
}

/// La ficha de una edición: editorial, fecha, idioma, materias y copias.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla, y
/// [`NbError::DocumentNotFound`] si la edición no existe.
///
/// Cota: `browse::MAXIMO_DE_MATERIAS` materias y `browse::MAXIMO_DE_COPIAS` copias.
#[tauri::command(async)]
pub fn edition_details(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<crate::browse::EditionDetails> {
    let conn = state.db.connection()?;
    crate::browse::details(&conn, &edition_id)
}

/// Propuestas vivas de una edición.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
///
/// Cota: las sugerencias pendientes de una edición.
#[tauri::command(async)]
pub fn pending_suggestions(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<Vec<crate::metadata::Suggestion>> {
    let conn = state.db.connection()?;
    crate::metadata::pending(&conn, crate::metadata::EntityType::Edition, &edition_id)
}

/// Acepta una propuesta: la decisión pasa a ser del usuario.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no existe o ya estaba resuelta.
#[tauri::command(async)]
pub fn accept_suggestion(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    let edition_id = crate::metadata::accept(&conn, &id)?;
    drop(conn);
    state.bus.emit(DomainEvent::MetadataUpdated { edition_id });
    Ok(())
}

/// Descarta una propuesta. **No se vuelve a ofrecer.**
///
/// # Errors
///
/// [`NbError::DocumentNotFound`] si no existe o ya estaba resuelta.
#[tauri::command(async)]
pub fn reject_suggestion(state: State<'_, AppState>, id: String) -> NbResult<()> {
    let conn = state.db.connection()?;
    crate::metadata::reject(&conn, &id)
}

/// Resuelve retratos de autores en caché y, si está permitido, desde Wikidata y Commons.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede abrir la base de datos.
///
/// Cota: como mucho [`crate::autores::MAXIMO_LOTE`] autores por petición.
#[tauri::command(async)]
pub fn author_photos_lookup(
    state: State<'_, AppState>,
    names: Vec<String>,
    language: String,
) -> NbResult<crate::autores::AuthorPhotosLookup> {
    crate::autores::resolver_lote(&state.db, &state.net, &state.paths, &names, &language)
}

/// Autoriza los anfitriones de Wikimedia para descargar retratos de autores.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si falla la escritura de consentimientos.
#[tauri::command(async)]
pub fn allow_author_photos(state: State<'_, AppState>) -> NbResult<()> {
    crate::autores::autorizar_anfitriones(&state.db)?;
    // Lo que se buscó sin permiso o con un rechazo transitorio se reintenta ya.
    crate::autores::purgar_negativas(&state.paths);
    Ok(())
}

/// Elimina las fotos de autores guardadas en la caché local.
#[tauri::command(async)]
pub fn clear_author_photos(state: State<'_, AppState>) {
    crate::autores::limpiar_cache(&state.paths);
}

#[cfg(test)]
mod pruebas_de_la_ficha {
    use super::campo_editable;

    #[test]
    fn solo_se_editan_a_mano_los_campos_de_la_edicion_que_ofrece_la_ficha() {
        for campo in [
            "title",
            "series_title",
            "series_index",
            "publisher",
            "published_date",
            "language",
            "description",
        ] {
            assert!(campo_editable(campo).is_some(), "{campo}");
        }
        // El autor es un contribuidor compartido, y lo demás no es de la edición.
        for campo in [
            "name",
            "canonical_title",
            "cover_path",
            "title; DROP TABLE editions",
        ] {
            assert!(campo_editable(campo).is_none(), "{campo}");
        }
    }
}
