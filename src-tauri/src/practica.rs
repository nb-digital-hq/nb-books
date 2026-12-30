//! Practicar lo leído: los retos y lo que se lleva andado.
//!
//! Contrato: `docs/adr/013-information-architecture.md`, cuarta enmienda.
//!
//! Los retos los compone el motor de lectura; aquí se lee de la base con qué.
//!
//! # El progreso cuenta lo hecho, no lo que falta
//!
//! Los repasos por día, cuántas tarjetas ya se saben y qué toca esta semana. Un día
//! sin repasar es un hueco en la gráfica, sin más.

use nb_books_lector::retos::{componer, Definicion, Pasaje};
pub use nb_books_lector::retos::{ClaseDeReto, Reto, HUECO, MAXIMO_DE_RETOS};
use rusqlite::Connection;
use serde::Serialize;
use ts_rs::TS;

use crate::error::{NbError, NbResult};
use crate::reader::Locator;

/// De cuántos pasajes marcados se parte. Cota: con los más recientes sobra para una
/// tanda, y leerlos todos en una biblioteca de años no la haría más variada.
const PASAJES_DE_PARTIDA: u32 = 400;

/// Cuántos días enseña la gráfica de repasos.
pub const DIAS_DE_PROGRESO: u32 = 28;

/// Cuántos días se adelantan, contando hoy.
const DIAS_POR_VENIR: u32 = 7;

/// A partir de cuántos días de intervalo una tarjeta se da por sabida.
///
/// Tres semanas es la frontera que usan los programas de repaso espaciado entre lo
/// reciente y lo asentado; no es una nota, es una forma de repartir la barra.
const DIAS_DE_SABIDA: u32 = 21;

/// Los repasos de un día.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "StudyDay")]
pub struct DiaDeEstudio {
    /// `AAAA-MM-DD`, en la hora de este equipo.
    pub date: String,
    pub reviews: u32,
    /// Los que se recordaron: todos menos los de «Otra vez».
    pub remembered: u32,
}

/// Cuántas tarjetas tocan un día.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "UpcomingDay")]
pub struct DiaPorVenir {
    pub date: String,
    pub cards: u32,
}

/// Lo que se lleva andado en Estudio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "StudyProgress"
)]
pub struct Progreso {
    /// Los últimos [`DIAS_DE_PROGRESO`] días, con los vacíos incluidos.
    pub days: Vec<DiaDeEstudio>,
    /// Hoy y los seis siguientes. Lo atrasado cuenta como de hoy.
    pub upcoming: Vec<DiaPorVenir>,
    /// Tarjetas que nunca se han repasado.
    pub fresh: u32,
    /// Tarjetas que ya se repasan, con un intervalo corto todavía.
    pub learning: u32,
    /// Tarjetas que se recuerdan a tres semanas vista o más.
    pub known: u32,
    /// Tarjetas que tocan ahora mismo.
    pub due: u32,
}

fn fallo(error: &rusqlite::Error) -> NbError {
    tracing::error!(error = %error, "fallo al preparar la práctica");
    NbError::StorageFailure
}

/// Lo que se lleva andado.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
pub fn progreso(conn: &Connection) -> NbResult<Progreso> {
    let mut stmt = conn
        .prepare(&format!(
            "WITH RECURSIVE dias(d) AS (
                 SELECT date('now', 'localtime', '-{atras} days')
                 UNION ALL SELECT date(d, '+1 day') FROM dias WHERE d < date('now', 'localtime')
             ),
             hechos AS (
                 SELECT date(repasado_en, 'localtime') AS d, count(*) AS n,
                        sum(calificacion <> 'again') AS bien
                   FROM registro_de_repasos
                  WHERE repasado_en >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-{margen} days')
                  GROUP BY 1
             )
             SELECT dias.d, coalesce(h.n, 0), coalesce(h.bien, 0)
               FROM dias LEFT JOIN hechos h ON h.d = dias.d ORDER BY dias.d",
            atras = DIAS_DE_PROGRESO - 1,
            // Un día más: el corte va en hora universal y la gráfica en la local.
            margen = DIAS_DE_PROGRESO + 1,
        ))
        .map_err(|e| fallo(&e))?;
    let days = stmt
        .query_map([], |f| {
            Ok(DiaDeEstudio {
                date: f.get(0)?,
                reviews: f.get(1)?,
                remembered: f.get(2)?,
            })
        })
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;

    let mut stmt = conn
        .prepare(&format!(
            "WITH RECURSIVE dias(d) AS (
                 SELECT date('now', 'localtime')
                 UNION ALL SELECT date(d, '+1 day') FROM dias
                            WHERE d < date('now', 'localtime', '+{} days')
             ),
             tocan AS (
                 SELECT max(date(due_at, 'localtime'), date('now', 'localtime')) AS d,
                        count(*) AS n
                   FROM study_cards GROUP BY 1
             )
             SELECT dias.d, coalesce(t.n, 0)
               FROM dias LEFT JOIN tocan t ON t.d = dias.d ORDER BY dias.d",
            DIAS_POR_VENIR - 1
        ))
        .map_err(|e| fallo(&e))?;
    let upcoming = stmt
        .query_map([], |f| {
            Ok(DiaPorVenir {
                date: f.get(0)?,
                cards: f.get(1)?,
            })
        })
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;

    let (fresh, learning, known, due) = conn
        .query_row(
            "SELECT coalesce(sum(last_reviewed_at IS NULL), 0),
                    coalesce(sum(last_reviewed_at IS NOT NULL AND interval_days < ?1), 0),
                    coalesce(sum(last_reviewed_at IS NOT NULL AND interval_days >= ?1), 0),
                    coalesce(sum(due_at <= strftime('%Y-%m-%dT%H:%M:%fZ', 'now')), 0)
               FROM study_cards",
            [DIAS_DE_SABIDA],
            |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?, f.get(3)?)),
        )
        .map_err(|e| fallo(&e))?;

    Ok(Progreso {
        days,
        upcoming,
        fresh,
        learning,
        known,
        due,
    })
}

fn pasajes(conn: &Connection) -> NbResult<Vec<Pasaje>> {
    let mut stmt = conn
        .prepare(
            "SELECT a.target, e.title, e.work_id,
                    (SELECT min(f.id) FROM files f
                      WHERE f.edition_id = e.id AND f.availability = 'available')
               FROM annotations a JOIN editions e ON e.id = a.edition_id
              WHERE a.deleted_at IS NULL AND a.kind IN ('highlight', 'underline', 'note')
              ORDER BY a.created_at DESC, a.id DESC LIMIT ?1",
        )
        .map_err(|e| fallo(&e))?;
    let filas = stmt
        .query_map([PASAJES_DE_PARTIDA], |f| {
            Ok((
                f.get::<_, String>(0)?,
                f.get::<_, String>(1)?,
                f.get::<_, String>(2)?,
                f.get::<_, Option<String>>(3)?,
            ))
        })
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;
    Ok(filas
        .into_iter()
        .filter_map(|(destino, titulo, obra, archivo)| {
            // Un ancla ilegible no da reto; quien la enseña ya lo dice en su sitio.
            let locator: Locator = serde_json::from_str(&destino).ok()?;
            let texto = locator.text.as_ref()?.highlight.clone();
            Some(Pasaje {
                texto,
                titulo,
                obra,
                archivo,
                locator,
            })
        })
        .collect())
}

/// Los libros abiertos alguna vez o con algo marcado: preguntar por uno que nunca
/// se ha tocado lo descartaría a la primera.
fn titulos_conocidos(conn: &Connection) -> NbResult<Vec<(String, String)>> {
    let mut stmt = conn
        .prepare(
            "SELECT e.work_id, min(e.title) FROM editions e
              WHERE e.id IN (SELECT edition_id FROM reading_sessions
                             UNION SELECT edition_id FROM annotations WHERE deleted_at IS NULL)
              GROUP BY e.work_id ORDER BY e.work_id LIMIT 500",
        )
        .map_err(|e| fallo(&e))?;
    let titulos = stmt
        .query_map([], |f| Ok((f.get(0)?, f.get(1)?)))
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;
    Ok(titulos)
}

/// Las tarjetas del vocabulario: ya llevan la palabra en su contexto delante y la
/// definición detrás, así que el reto no vuelve a preguntar al diccionario.
fn definiciones(conn: &Connection) -> NbResult<Vec<Definicion>> {
    let mut stmt = conn
        .prepare(
            "SELECT c.front, c.back, c.sources, e.title,
                    (SELECT min(f.id) FROM files f
                      WHERE f.edition_id = e.id AND f.availability = 'available')
               FROM study_cards c JOIN editions e ON e.id = c.edition_id
              WHERE c.template = ?1 AND c.kind = 'flashcard'
              ORDER BY c.created_at DESC, c.id DESC LIMIT ?2",
        )
        .map_err(|e| fallo(&e))?;
    let filas = stmt
        .query_map(
            rusqlite::params![crate::vocabulary::PLANTILLA, PASAJES_DE_PARTIDA],
            |f| {
                Ok(Definicion {
                    anverso: f.get(0)?,
                    reverso: f.get(1)?,
                    locator: crate::ai::cuaderno::leer_fuentes(&f.get::<_, String>(2)?)
                        .into_iter()
                        .next(),
                    titulo: f.get(3)?,
                    archivo: f.get(4)?,
                })
            },
        )
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;
    Ok(filas)
}

/// Una tanda de retos. La misma semilla da la misma tanda.
///
/// Aquí solo se lee la base: componerlos es del motor de lectura
/// ([`nb_books_lector::retos`]), para que el teléfono pregunte lo mismo.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
pub fn retos(conn: &Connection, semilla: u64, limite: u32) -> NbResult<Vec<Reto>> {
    Ok(componer(
        pasajes(conn)?,
        &titulos_conocidos(conn)?,
        definiciones(conn)?,
        semilla,
        limite,
    ))
}
