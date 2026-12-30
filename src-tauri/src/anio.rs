//! Tu año de lectura: un año entero en una sola respuesta.
//!
//! Sale de lo que ya se guardaba -sesiones, progreso, anotaciones y palabras
//! consultadas-, sin red y sin IA. **Cuenta lo que pasó y nada más**: no compara con
//! otros años ni con otras personas, no pone metas y no dice que se podría haber
//! leído más. Contrato: `docs/adr/013-information-architecture.md`, quinta enmienda.
//!
//! Los días y los meses son los del reloj de la persona, no los de UTC: lo leído la
//! noche del 31 de diciembre es de ese año.

use rusqlite::{Connection, Params};
use serde::Serialize;
use ts_rs::TS;

use crate::error::{NbError, NbResult};
use crate::home::{cifra, minutos, MINUTOS_DE_SESION};
use crate::reader::Locator;

/// Cuántos libros terminados se nombran. La cuenta va aparte y es la entera.
pub const MAXIMO_DE_TERMINADOS: u32 = 60;

/// Cuántos libros y autores se destacan.
const PUESTOS: u32 = 5;

/// Lo que mide un pasaje para poder ser la frase del año: que diga algo y que quepa.
const FRASE: std::ops::RangeInclusive<usize> = 30..=220;

/// Un libro del año.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "YearBook")]
pub struct LibroDelAnio {
    pub edition_id: String,
    pub title: String,
    pub authors: Option<String>,
    pub has_cover: bool,
    /// Minutos leídos en el año.
    pub minutes: u32,
    /// El día que se terminó, `AAAA-MM-DD`, si fue este año.
    pub finished_on: Option<String>,
}

/// Con quién se pasó más tiempo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "YearAuthor")]
pub struct AutorDelAnio {
    pub name: String,
    pub minutes: u32,
    pub books: u32,
}

/// Un pasaje que la persona marcó ese año.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "YearQuote")]
pub struct FraseDelAnio {
    pub text: String,
    pub title: String,
    pub authors: Option<String>,
}

/// El día que más se leyó.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "YearDay")]
pub struct DiaDelAnio {
    pub date: String,
    pub minutes: u32,
}

/// Un año de lectura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "ReadingYear")]
pub struct AnioDeLectura {
    pub year: i32,
    /// Los años con alguna sesión, del más reciente al más antiguo.
    pub years: Vec<i32>,
    /// Minutos de cada día del año, del 1 de enero al 31 de diciembre.
    pub days: Vec<u32>,
    /// Minutos de cada mes.
    pub months: Vec<u32>,
    pub total_minutes: u32,
    pub active_days: u32,
    /// Libros en los que se leyó algo.
    pub books: u32,
    /// Libros que se terminaron este año, todos.
    pub finished: u32,
    /// Los terminados, en el orden en que se terminaron. Cota:
    /// [`MAXIMO_DE_TERMINADOS`], los más recientes.
    pub finished_books: Vec<LibroDelAnio>,
    /// Los de más tiempo.
    pub top_books: Vec<LibroDelAnio>,
    pub top_authors: Vec<AutorDelAnio>,
    pub best_day: Option<DiaDelAnio>,
    /// La hora del día en que más se leyó, de 0 a 23.
    pub best_hour: Option<u32>,
    /// El día de la semana en que más se leyó, 0 = lunes.
    pub best_weekday: Option<u32>,
    /// Pasajes marcados: resaltados y subrayados.
    pub highlights: u32,
    pub notes: u32,
    pub words: u32,
    /// Audiolibros escuchados hasta el final.
    pub listened: u32,
    /// Un pasaje marcado ese año, distinto con cada semilla.
    pub quote: Option<FraseDelAnio>,
}

fn fallo(error: &rusqlite::Error) -> NbError {
    // El mensaje puede citar un título, que es dato del usuario.
    tracing::error!(clase = %error, "consulta del año de lectura fallida");
    NbError::StorageFailure
}

const AUTORES: &str = "(SELECT group_concat(c.name, ', ') FROM
       (SELECT c.name FROM edition_contributors ec
          JOIN contributors c ON c.id = ec.contributor_id
         WHERE ec.edition_id = e.id AND ec.role = 'author'
         ORDER BY ec.position) c)";

/// Cuándo se terminó cada libro: el cierre de la primera sesión que llegó al final.
/// Volver a abrirlo después no lo cambia. Sin sesión que lo diga -un libro terminado
/// en el teléfono antes de vincularlo-, cuándo se guardó su posición.
const TERMINADOS: &str = "SELECT edition_id, min(cuando) AS dia FROM (
        SELECT edition_id, date(COALESCE(ended_at, started_at), 'localtime') AS cuando
          FROM reading_sessions
         WHERE profile = 'default'
           AND json_extract(end_locator, '$.locations.totalProgression') >= 0.99
        UNION ALL
        SELECT p.edition_id, date(p.updated_at, 'localtime') FROM progress p
         WHERE p.profile = 'default'
           AND json_extract(p.locator, '$.locations.totalProgression') >= 0.99
      ) GROUP BY edition_id";

fn lista<T>(
    conn: &Connection,
    sql: &str,
    params: impl Params,
    fila: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> NbResult<Vec<T>> {
    let mut stmt = conn.prepare(sql).map_err(|e| fallo(&e))?;
    let filas = stmt
        .query_map(params, fila)
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;
    Ok(filas)
}

fn libro(f: &rusqlite::Row<'_>) -> rusqlite::Result<LibroDelAnio> {
    Ok(LibroDelAnio {
        edition_id: f.get(0)?,
        title: f.get(1)?,
        authors: f.get(2)?,
        has_cover: f.get(3)?,
        minutes: minutos(f.get::<_, f64>(4)?),
        finished_on: f.get(5)?,
    })
}

/// La casilla con más minutos, si alguna tiene.
fn mayor(casillas: &[f64]) -> Option<usize> {
    let mut mejor: Option<(usize, f64)> = None;
    for (i, m) in casillas.iter().enumerate() {
        if *m >= 0.5 && mejor.is_none_or(|(_, hasta)| *m > hasta) {
            mejor = Some((i, *m));
        }
    }
    mejor.map(|(i, _)| i)
}

/// El año pedido, o el más reciente con lectura si no se dice cuál.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
pub fn anio(conn: &Connection, pedido: Option<i32>, semilla: u32) -> NbResult<AnioDeLectura> {
    let years: Vec<i32> = lista(
        conn,
        "SELECT DISTINCT CAST(strftime('%Y', started_at, 'localtime') AS INTEGER)
           FROM reading_sessions WHERE profile = 'default' ORDER BY 1 DESC",
        [],
        |f| f.get(0),
    )?;
    let year = match pedido.or_else(|| years.first().copied()) {
        Some(y) => y,
        None => conn
            .query_row(
                "SELECT CAST(strftime('%Y', 'now', 'localtime') AS INTEGER)",
                [],
                |f| f.get(0),
            )
            .map_err(|e| fallo(&e))?,
    };
    let texto = format!("{year:04}");

    // Una sola pasada por las sesiones del año, y las cuentas en memoria: son miles
    // de filas como mucho, y así días, meses, horas y semana no pueden discrepar.
    let sesiones: Vec<(usize, usize, usize, usize, f64, String)> = lista(
        conn,
        &format!(
            "SELECT CAST(strftime('%j', rs.started_at, 'localtime') AS INTEGER) - 1,
                    CAST(strftime('%m', rs.started_at, 'localtime') AS INTEGER) - 1,
                    CAST(strftime('%H', rs.started_at, 'localtime') AS INTEGER),
                    (CAST(strftime('%w', rs.started_at, 'localtime') AS INTEGER) + 6) % 7,
                    {MINUTOS_DE_SESION}, rs.edition_id
               FROM reading_sessions rs
              WHERE rs.profile = 'default' AND strftime('%Y', rs.started_at, 'localtime') = ?1"
        ),
        [&texto],
        |f| {
            let casilla = |i: usize| -> rusqlite::Result<usize> {
                Ok(usize::try_from(f.get::<_, i64>(i)?).unwrap_or(0))
            };
            Ok((
                casilla(0)?,
                casilla(1)?,
                casilla(2)?,
                casilla(3)?,
                f.get(4)?,
                f.get(5)?,
            ))
        },
    )?;
    let bisiesto = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let mut por_dia = vec![0.0_f64; if bisiesto { 366 } else { 365 }];
    let mut por_mes = vec![0.0_f64; 12];
    let mut por_hora = vec![0.0_f64; 24];
    let mut por_semana = vec![0.0_f64; 7];
    let mut con_lectura = std::collections::BTreeSet::new();
    let mut leidos = std::collections::BTreeSet::new();
    let mut total = 0.0;
    for (dia, mes, hora, semana, m, edicion) in &sesiones {
        for (casillas, i) in [
            (&mut por_dia, dia),
            (&mut por_mes, mes),
            (&mut por_hora, hora),
            (&mut por_semana, semana),
        ] {
            if let Some(hueco) = casillas.get_mut(*i) {
                *hueco += m;
            }
        }
        total += m;
        con_lectura.insert(*dia);
        leidos.insert(edicion.as_str());
    }

    let best_day = match mayor(&por_dia) {
        None => None,
        Some(i) => Some(DiaDelAnio {
            date: conn
                .query_row(
                    "SELECT date(?1 || '-01-01', '+' || ?2 || ' days')",
                    rusqlite::params![texto, i64::try_from(i).unwrap_or(0)],
                    |f| f.get(0),
                )
                .map_err(|e| fallo(&e))?,
            minutes: minutos(por_dia[i]),
        }),
    };

    let cuenta = |sql: &str| -> NbResult<u32> {
        conn.query_row(sql, [&texto], |f| f.get(0))
            .map(cifra)
            .map_err(|e| fallo(&e))
    };

    let tiempo = format!(
        "COALESCE((SELECT sum({MINUTOS_DE_SESION}) FROM reading_sessions rs
                    WHERE rs.edition_id = e.id AND rs.profile = 'default'
                      AND strftime('%Y', rs.started_at, 'localtime') = ?1), 0.0)"
    );
    let mut finished_books = lista(
        conn,
        &format!(
            "SELECT e.id, e.title, {AUTORES}, e.cover_path IS NOT NULL, {tiempo}, t.dia
               FROM ({TERMINADOS}) t JOIN editions e ON e.id = t.edition_id
              WHERE substr(t.dia, 1, 4) = ?1
              ORDER BY t.dia DESC, e.title COLLATE NOCASE DESC
              LIMIT {MAXIMO_DE_TERMINADOS}"
        ),
        [&texto],
        libro,
    )?;
    finished_books.reverse();

    let top_books = lista(
        conn,
        &format!(
            "SELECT e.id, e.title, {AUTORES}, e.cover_path IS NOT NULL, s.m,
                    CASE WHEN substr(t.dia, 1, 4) = ?1 THEN t.dia END
               FROM (SELECT rs.edition_id, sum({MINUTOS_DE_SESION}) AS m FROM reading_sessions rs
                      WHERE rs.profile = 'default'
                        AND strftime('%Y', rs.started_at, 'localtime') = ?1
                      GROUP BY rs.edition_id) s
               JOIN editions e ON e.id = s.edition_id
               LEFT JOIN ({TERMINADOS}) t ON t.edition_id = e.id
              WHERE s.m >= 0.5
              ORDER BY s.m DESC, e.title COLLATE NOCASE
              LIMIT {PUESTOS}"
        ),
        [&texto],
        libro,
    )?;

    let top_authors = lista(
        conn,
        &format!(
            "SELECT c.name, sum({MINUTOS_DE_SESION}) AS m, count(DISTINCT rs.edition_id)
               FROM reading_sessions rs
               JOIN edition_contributors ec ON ec.edition_id = rs.edition_id AND ec.role = 'author'
               JOIN contributors c ON c.id = ec.contributor_id
              WHERE rs.profile = 'default' AND strftime('%Y', rs.started_at, 'localtime') = ?1
              GROUP BY c.id
             HAVING m >= 0.5
              ORDER BY m DESC, c.name COLLATE NOCASE
              LIMIT {PUESTOS}"
        ),
        [&texto],
        |f| {
            Ok(AutorDelAnio {
                name: f.get(0)?,
                minutes: minutos(f.get::<_, f64>(1)?),
                books: cifra(f.get(2)?),
            })
        },
    )?;

    Ok(AnioDeLectura {
        year,
        years,
        // Un día con lectura se ve aunque no llegue al minuto: también cuenta en el total.
        days: por_dia
            .iter()
            .enumerate()
            .map(|(i, m)| minutos(*m).max(u32::from(con_lectura.contains(&i))))
            .collect(),
        months: por_mes.iter().copied().map(minutos).collect(),
        total_minutes: minutos(total),
        active_days: u32::try_from(con_lectura.len()).unwrap_or(u32::MAX),
        books: u32::try_from(leidos.len()).unwrap_or(u32::MAX),
        finished: cuenta(&format!(
            "SELECT count(*) FROM ({TERMINADOS}) WHERE substr(dia, 1, 4) = ?1"
        ))?,
        finished_books,
        top_books,
        top_authors,
        best_day,
        best_hour: mayor(&por_hora).and_then(|i| u32::try_from(i).ok()),
        best_weekday: mayor(&por_semana).and_then(|i| u32::try_from(i).ok()),
        highlights: cuenta(
            "SELECT count(*) FROM annotations
              WHERE kind IN ('highlight', 'underline') AND deleted_at IS NULL
                AND strftime('%Y', created_at, 'localtime') = ?1",
        )?,
        notes: cuenta(
            "SELECT count(*) FROM annotations
              WHERE kind = 'note' AND deleted_at IS NULL
                AND strftime('%Y', created_at, 'localtime') = ?1",
        )?,
        words: cuenta(
            "SELECT count(*) FROM vocabulary WHERE strftime('%Y', created_at, 'localtime') = ?1",
        )?,
        listened: cuenta(
            "SELECT count(DISTINCT edition_id) FROM audio_listening
              WHERE finished = 1 AND strftime('%Y', updated_at, 'localtime') = ?1",
        )?,
        quote: frase(conn, &texto, semilla)?,
    })
}

/// Uno de los pasajes marcados ese año que se sostienen solos. Cota: se elige entre
/// los 200 más recientes.
fn frase(conn: &Connection, texto: &str, semilla: u32) -> NbResult<Option<FraseDelAnio>> {
    let marcados: Vec<(String, String, Option<String>)> = lista(
        conn,
        &format!(
            "SELECT a.target, e.title, {AUTORES}
               FROM annotations a JOIN editions e ON e.id = a.edition_id
              WHERE a.kind IN ('highlight', 'underline') AND a.deleted_at IS NULL
                AND strftime('%Y', a.created_at, 'localtime') = ?1
              ORDER BY a.created_at DESC, a.id
              LIMIT 200"
        ),
        [texto],
        |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)),
    )?;
    let candidatas: Vec<FraseDelAnio> = marcados
        .into_iter()
        .filter_map(|(destino, title, authors)| {
            let cita = serde_json::from_str::<Locator>(&destino)
                .ok()?
                .text?
                .highlight;
            let text = cita.split_whitespace().collect::<Vec<_>>().join(" ");
            FRASE
                .contains(&text.chars().count())
                .then_some(FraseDelAnio {
                    text,
                    title,
                    authors,
                })
        })
        .collect();
    if candidatas.is_empty() {
        return Ok(None);
    }
    let elegida = semilla as usize % candidatas.len();
    Ok(candidatas.into_iter().nth(elegida))
}

/// Lo que puede pesar la imagen como mucho.
const PESO_DE_LA_IMAGEN: usize = 16 * 1024 * 1024;

/// Escribe la imagen compuesta por la ventana, si lo es.
///
/// # Errors
///
/// - [`NbError::Internal`] si no es un PNG o pesa demasiado.
/// - [`NbError::StorageFailure`] si la escritura falla.
pub fn guardar_imagen(destino: &std::path::Path, imagen: &[u8]) -> NbResult<()> {
    if imagen.len() > PESO_DE_LA_IMAGEN || !imagen.starts_with(b"\x89PNG\r\n\x1a\n") {
        tracing::error!(
            bytes = imagen.len(),
            "la imagen del año no es la que se esperaba"
        );
        return Err(NbError::Internal);
    }
    std::fs::write(destino, imagen).map_err(|error| {
        tracing::error!(error = %error, "no se pudo guardar la imagen del año");
        NbError::StorageFailure
    })
}
