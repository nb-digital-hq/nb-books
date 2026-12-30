//! Escuchar un audiolibro: la estantería, sus frases, sus capítulos y por dónde se
//! iba.
//!
//! Preparar el audio vive en [`super::preparacion`]; aquí está lo que hace falta
//! después. No abre el documento ni toca la voz: un audiolibro preparado se escucha
//! aunque el libro esté en un disco desconectado.
//!
//! Contrato: `docs/architecture/voice-services.md`, sección 5.3.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use ts_rs::TS;

use crate::db::{write_transaction, Database};
use crate::error::{NbError, NbResult};
use crate::reader::provider::{Marca, Navigation, NavigationEntry};
use crate::reader::{Locator, TextContext};

/// Cuántos audiolibros o frases se piden de una vez, como mucho.
pub const MAXIMO_POR_PAGINA: u32 = 500;

/// Lo que falta para el final y ya cuenta como terminado: los créditos y la
/// licencia del final no los escucha nadie entero.
const MARGEN_DEL_FINAL_MS: u64 = 15_000;

/// Las frases que caben en una marca, de sobra: un fragmento son 1.920 caracteres.
const MAXIMO_POR_MARCA: u32 = 960;

/// Cómo empieza un selector que cuenta caracteres (ADR-004).
const EN_CARACTERES: &str = "#char=";

fn fallo(_: rusqlite::Error) -> NbError {
    NbError::StorageFailure
}

/// Un audiolibro en la estantería. El título, los autores y la portada los pone
/// quien cruza el puente, con la misma ficha que la biblioteca.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "AudiobookEntry"
)]
pub struct EnEstanteria {
    pub section_id: String,
    pub edition_id: String,
    /// Cómo se llama lo preparado: el capítulo, o el libro.
    pub title: String,
    /// Si es el libro entero y no un capítulo.
    pub whole: bool,
    pub voice: String,
    /// `ready` o `partial`.
    pub status: String,
    #[ts(type = "number")]
    pub duration_ms: u64,
    /// Por dónde se va. Nulo si no se ha empezado.
    #[ts(type = "number | null")]
    pub position_ms: Option<u64>,
    pub finished: bool,
    /// Cuándo se escuchó por última vez.
    pub listened_at: Option<String>,
}

/// Un capítulo dentro del audio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "AudiobookChapter"
)]
pub struct CapituloDeAudio {
    pub title: String,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
}

/// Lo que hace falta para sonar.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "Audiobook")]
pub struct Audiolibro {
    pub section_id: String,
    pub edition_id: String,
    pub title: String,
    pub whole: bool,
    pub voice: String,
    pub status: String,
    pub path: String,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number")]
    pub position_ms: u64,
    /// Cuántas frases tiene. Cero en lo preparado antes de la V49.
    pub lines: u32,
    /// Cota: las del índice del documento.
    pub chapters: Vec<CapituloDeAudio>,
    /// Cota: `MAXIMO_DE_FRAGMENTOS` al prepararlo.
    pub marks: Vec<Marca>,
}

/// Una frase del audio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "AudiobookLine"
)]
pub struct LineaDeAudio {
    pub ordinal: u32,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    pub text: String,
    pub paragraph: bool,
    /// Dónde cae en su recurso, en caracteres, si el documento se cuenta así. Se
    /// deduce de las frases anteriores de su marca, así que puede desviarse en lo
    /// que ocupe un salto de párrafo: quien abra ahí lleva también el texto, y el
    /// lector lo corrobora.
    pub offset: Option<u32>,
}

/// Los audiolibros preparados: primero lo que se está escuchando, después lo
/// último preparado. De cada alcance, solo la preparación más reciente.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
pub fn estanteria(
    conn: &Connection,
    carpeta: &Path,
    limite: u32,
    desde: u32,
) -> NbResult<Vec<EnEstanteria>> {
    let mut consulta = conn
        .prepare_cached(
            "SELECT s.id, s.edition_id, s.title, s.scope_key = '', s.voice, s.status,
                    s.duration_ms, l.position_ms, l.finished, l.updated_at, s.file_name,
                    l.section_id = s.id, l.anchor
               FROM audio_sections s
               LEFT JOIN audio_listening l
                 ON l.edition_id = s.edition_id AND l.scope_key = s.scope_key
              WHERE s.id = (SELECT o.id FROM audio_sections o
                             WHERE o.edition_id = s.edition_id AND o.scope_key = s.scope_key
                             ORDER BY o.created_at DESC, o.id LIMIT 1)
              ORDER BY l.updated_at IS NULL, l.updated_at DESC, s.created_at DESC, s.id
              LIMIT ?1 OFFSET ?2",
        )
        .map_err(fallo)?;
    let filas = consulta
        .query_map([limite.min(MAXIMO_POR_PAGINA), desde], |f| {
            Ok((
                EnEstanteria {
                    section_id: f.get(0)?,
                    edition_id: f.get(1)?,
                    title: f.get(2)?,
                    whole: f.get(3)?,
                    voice: f.get(4)?,
                    status: f.get(5)?,
                    duration_ms: f.get::<_, i64>(6)?.unsigned_abs(),
                    position_ms: f.get::<_, Option<i64>>(7)?.map(i64::unsigned_abs),
                    finished: f.get::<_, Option<bool>>(8)?.unwrap_or(false),
                    listened_at: f.get(9)?,
                },
                f.get::<_, String>(10)?,
                f.get::<_, Option<bool>>(11)?.unwrap_or(false),
                f.get::<_, Option<String>>(12)?,
            ))
        })
        .map_err(fallo)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(fallo)?;

    let mut salida = Vec::with_capacity(filas.len());
    for (mut libro, archivo, misma, ancla) in filas {
        if !carpeta.join(&archivo).is_file() {
            continue;
        }
        // Lo apuntado con otra preparación está en otro tiempo: se traduce.
        if let (false, Some(ancla)) = (misma, ancla) {
            libro.position_ms = Some(instante_de(&marcas(conn, &libro.section_id)?, &ancla));
        }
        salida.push(libro);
    }
    Ok(salida)
}

/// Lo que suena de una preparación, con los capítulos que tenga guardados.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
pub fn abrir(conn: &Connection, carpeta: &Path, seccion: &str) -> NbResult<Option<Audiolibro>> {
    let fila = conn
        .query_row(
            "SELECT s.edition_id, s.title, s.scope_key = '', s.voice, s.status, s.file_name,
                    s.duration_ms, l.position_ms, l.finished, l.section_id = s.id, l.anchor,
                    (SELECT count(*) FROM audio_lines a WHERE a.section_id = s.id)
               FROM audio_sections s
               LEFT JOIN audio_listening l
                 ON l.edition_id = s.edition_id AND l.scope_key = s.scope_key
              WHERE s.id = ?1",
            [seccion],
            |f| {
                Ok((
                    Audiolibro {
                        section_id: seccion.to_owned(),
                        edition_id: f.get(0)?,
                        title: f.get(1)?,
                        whole: f.get(2)?,
                        voice: f.get(3)?,
                        status: f.get(4)?,
                        path: carpeta
                            .join(f.get::<_, String>(5)?)
                            .to_string_lossy()
                            .into_owned(),
                        duration_ms: f.get::<_, i64>(6)?.unsigned_abs(),
                        position_ms: f.get::<_, Option<i64>>(7)?.unwrap_or(0).unsigned_abs(),
                        lines: f.get(11)?,
                        chapters: Vec::new(),
                        marks: Vec::new(),
                    },
                    f.get::<_, Option<bool>>(8)?.unwrap_or(false),
                    f.get::<_, Option<bool>>(9)?.unwrap_or(false),
                    f.get::<_, Option<String>>(10)?,
                ))
            },
        )
        .optional()
        .map_err(fallo)?;
    let Some((mut libro, terminado, misma, ancla)) = fila else {
        return Ok(None);
    };
    if !Path::new(&libro.path).is_file() {
        return Ok(None);
    }
    libro.marks = marcas(conn, seccion)?;
    libro.chapters = conn
        .prepare_cached(
            "SELECT title, start_ms, end_ms FROM audio_chapters
              WHERE section_id = ?1 ORDER BY ordinal",
        )
        .map_err(fallo)?
        .query_map([seccion], |f| {
            Ok(CapituloDeAudio {
                title: f.get(0)?,
                start_ms: f.get::<_, i64>(1)?.unsigned_abs(),
                end_ms: f.get::<_, i64>(2)?.unsigned_abs(),
            })
        })
        .map_err(fallo)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(fallo)?;
    if terminado {
        // Quien vuelve a abrir uno terminado quiere escucharlo otra vez.
        libro.position_ms = 0;
    } else if let (false, Some(ancla)) = (misma, ancla) {
        let marca = instante_de(&libro.marks, &ancla);
        libro.position_ms = frase_de(conn, seccion, marca, &ancla)?.unwrap_or(marca);
    }
    Ok(Some(libro))
}

/// Una ventana de frases, en el orden en que se dicen.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
pub fn lineas(
    conn: &Connection,
    seccion: &str,
    desde: u32,
    limite: u32,
) -> NbResult<Vec<LineaDeAudio>> {
    conn.prepare_cached(
        "WITH cerca AS (
            SELECT ordinal, mark, start_ms, end_ms, text, paragraph,
                   sum(length(text) + 1) OVER (PARTITION BY mark ORDER BY ordinal)
                     - length(text) - 1 AS dentro
              FROM audio_lines
             WHERE section_id = ?1 AND ordinal >= ?2 - ?4 AND ordinal < ?2 + ?3)
         SELECT c.ordinal, c.start_ms, c.end_ms, c.text, c.paragraph, c.dentro,
                json_extract(m.anchor, '$.locations.fragments[0]')
           FROM cerca c
           LEFT JOIN audio_marks m ON m.section_id = ?1 AND m.ordinal = c.mark
          WHERE c.ordinal >= ?2 ORDER BY c.ordinal",
    )
    .map_err(fallo)?
    .query_map(
        rusqlite::params![
            seccion,
            desde,
            limite.min(MAXIMO_POR_PAGINA),
            MAXIMO_POR_MARCA
        ],
        |f| {
            let marca = f
                .get::<_, Option<String>>(6)?
                .and_then(|a| a.strip_prefix(EN_CARACTERES)?.parse::<u32>().ok());
            let dentro = f.get::<_, u32>(5)?;
            Ok(LineaDeAudio {
                ordinal: f.get(0)?,
                start_ms: f.get::<_, i64>(1)?.unsigned_abs(),
                end_ms: f.get::<_, i64>(2)?.unsigned_abs(),
                text: f.get(3)?,
                paragraph: f.get(4)?,
                offset: marca.map(|m| m.saturating_add(dentro)),
            })
        },
    )
    .map_err(fallo)?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(fallo)
}

/// El número de la frase que suena en un instante, para saber qué ventana pedir.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
pub fn linea_en(conn: &Connection, seccion: &str, ms: u64) -> NbResult<u32> {
    conn.query_row(
        "SELECT coalesce(max(ordinal), 0) FROM audio_lines
          WHERE section_id = ?1 AND start_ms <= ?2",
        rusqlite::params![seccion, i64::try_from(ms).unwrap_or(i64::MAX)],
        |f| f.get(0),
    )
    .map_err(fallo)
}

/// Guarda los capítulos de una preparación, en lugar de los que tuviera.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
pub fn guardar_capitulos(
    db: &Database,
    seccion: &str,
    capitulos: &[CapituloDeAudio],
) -> NbResult<()> {
    let mut conn = db.connection()?;
    let tx = write_transaction(&mut conn)?;
    tx.execute(
        "DELETE FROM audio_chapters WHERE section_id = ?1",
        [seccion],
    )
    .map_err(fallo)?;
    for (orden, capitulo) in capitulos.iter().enumerate() {
        tx.execute(
            "INSERT INTO audio_chapters (section_id, ordinal, title, start_ms, end_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                seccion,
                i64::try_from(orden).unwrap_or(i64::MAX),
                capitulo.title,
                i64::try_from(capitulo.start_ms).unwrap_or(i64::MAX),
                i64::try_from(capitulo.end_ms).unwrap_or(i64::MAX),
            ],
        )
        .map_err(fallo)?;
    }
    tx.commit().map_err(fallo)
}

/// Apunta por dónde se va escuchando.
///
/// `cuando` es el instante en que se escuchó, si no fue ahora: lo manda el
/// teléfono, que apunta sin conexión y lo cuenta después. Un apunte más viejo que
/// el guardado no lo pisa.
///
/// # Errors
///
/// - [`NbError::DocumentNotFound`] si la preparación ya no existe.
/// - [`NbError::StorageFailure`] si la base no responde.
pub fn apuntar(conn: &Connection, seccion: &str, ms: u64, cuando: Option<&str>) -> NbResult<()> {
    let instante = i64::try_from(ms).unwrap_or(i64::MAX);
    let ancla = ancla_en(conn, seccion, ms)?;
    let final_desde = i64::try_from(MARGEN_DEL_FINAL_MS).unwrap_or(0);
    let hechas = conn
        .execute(
            "INSERT INTO audio_listening
                (edition_id, scope_key, section_id, anchor, position_ms, finished, updated_at)
             SELECT s.edition_id, s.scope_key, s.id, ?5, min(?2, s.duration_ms),
                    ?2 > 0 AND ?2 >= s.duration_ms - min(?3, s.duration_ms / 20),
                    coalesce(?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
               FROM audio_sections s
              WHERE s.id = ?1 AND ?5 IS NOT NULL
             ON CONFLICT (edition_id, scope_key) DO UPDATE SET
                section_id = excluded.section_id, anchor = excluded.anchor,
                position_ms = excluded.position_ms, finished = excluded.finished,
                updated_at = excluded.updated_at
              WHERE ?4 IS NULL OR excluded.updated_at > audio_listening.updated_at",
            rusqlite::params![seccion, instante, final_desde, cuando, ancla],
        )
        .map_err(fallo)?;
    if hechas == 0 && cuando.is_none() {
        return Err(NbError::DocumentNotFound);
    }
    Ok(())
}

/// Qué parte del documento suena en un instante: la frase, si se sabe, y si no el
/// fragmento, que puede haber empezado minuto y medio antes.
fn ancla_en(conn: &Connection, seccion: &str, ms: u64) -> NbResult<Option<String>> {
    let marca: Option<String> = conn
        .query_row(
            "SELECT anchor FROM audio_marks
              WHERE section_id = ?1 AND (start_ms <= ?2 OR ordinal = 0)
              ORDER BY ordinal DESC LIMIT 1",
            rusqlite::params![seccion, i64::try_from(ms).unwrap_or(i64::MAX)],
            |f| f.get(0),
        )
        .optional()
        .map_err(fallo)?;
    let Some(marca) = marca else {
        return Ok(None);
    };
    let suena = linea_en(conn, seccion, ms)?;
    let linea = lineas(conn, seccion, suena, 1)?.pop();
    let (Ok(mut locator), Some((offset, texto))) = (
        serde_json::from_str::<Locator>(&marca),
        linea.and_then(|l| Some((l.offset?, l.text))),
    ) else {
        return Ok(Some(marca));
    };
    locator.locations.fragments = vec![format!("{EN_CARACTERES}{offset}")];
    locator.text = Some(TextContext {
        before: None,
        highlight: texto,
        after: None,
    });
    serde_json::to_string(&locator)
        .map(Some)
        .map_err(|_| NbError::Internal)
}

/// Las marcas de una preparación, en orden. Cota: las que tiene, que las acota
/// prepararla.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base no responde.
fn marcas(conn: &Connection, seccion: &str) -> NbResult<Vec<Marca>> {
    let filas = conn
        .prepare_cached(
            "SELECT start_ms, end_ms, anchor FROM audio_marks
              WHERE section_id = ?1 ORDER BY ordinal",
        )
        .map_err(fallo)?
        .query_map([seccion], |f| {
            Ok((
                f.get::<_, i64>(0)?,
                f.get::<_, i64>(1)?,
                f.get::<_, String>(2)?,
            ))
        })
        .map_err(fallo)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(fallo)?;
    Ok(filas
        .into_iter()
        .filter_map(|(desde, hasta, ancla)| {
            Some(Marca {
                start_ms: desde.unsigned_abs(),
                end_ms: hasta.unsigned_abs(),
                locator: serde_json::from_str(&ancla).ok()?,
            })
        })
        .collect())
}

fn instante_de(marcas: &[Marca], ancla: &str) -> u64 {
    serde_json::from_str::<Locator>(ancla)
        .ok()
        .and_then(|locator| marca_de(marcas, &locator))
        .and_then(|i| marcas.get(i))
        .map_or(0, |m| m.start_ms)
}

/// El instante de la misma frase en otra preparación, la más cercana a su marca.
fn frase_de(conn: &Connection, seccion: &str, marca: u64, ancla: &str) -> NbResult<Option<u64>> {
    let Some(cita) = serde_json::from_str::<Locator>(ancla)
        .ok()
        .and_then(|l| l.text)
        .map(|t| t.highlight)
    else {
        return Ok(None);
    };
    conn.query_row(
        "SELECT start_ms FROM audio_lines WHERE section_id = ?1 AND text = ?2
          ORDER BY abs(start_ms - ?3) LIMIT 1",
        rusqlite::params![seccion, cita, i64::try_from(marca).unwrap_or(i64::MAX)],
        |f| f.get::<_, i64>(0).map(i64::unsigned_abs),
    )
    .optional()
    .map_err(fallo)
}

fn sin_ancla(href: &str) -> &str {
    href.split('#').next().unwrap_or(href)
}

/// La marca que contiene una posición del documento, si está en este audio.
fn marca_de(marcas: &[Marca], donde: &Locator) -> Option<usize> {
    if let Some(pagina) = donde.locations.position {
        return marcas
            .iter()
            .position(|m| m.locator.locations.position.is_some_and(|p| p >= pagina));
    }
    let recurso = sin_ancla(&donde.href);
    let avance = donde.locations.progression.unwrap_or(0.0) + 0.000_1;
    let primera = marcas
        .iter()
        .position(|m| sin_ancla(&m.locator.href) == recurso)?;
    let dentro = marcas
        .iter()
        .skip(primera)
        .take_while(|m| sin_ancla(&m.locator.href) == recurso)
        .take_while(|m| m.locator.locations.progression.unwrap_or(0.0) <= avance)
        .count();
    Some(primera + dentro.saturating_sub(1))
}

/// Los capítulos del índice, situados en el audio.
///
/// Dos entradas que caen en el mismo instante -un «Parte I» y su primer capítulo-
/// se quedan en la última, que es la más concreta.
#[must_use]
pub fn capitulos(indice: &Navigation, marcas: &[Marca], duracion_ms: u64) -> Vec<CapituloDeAudio> {
    fn aplanar<'a>(entradas: &'a [NavigationEntry], salida: &mut Vec<&'a NavigationEntry>) {
        for entrada in entradas {
            salida.push(entrada);
            aplanar(&entrada.children, salida);
        }
    }
    let mut planas = Vec::new();
    aplanar(&indice.entries, &mut planas);

    let mut situados: Vec<(u64, String)> = Vec::new();
    for entrada in planas {
        let Some(marca) = marca_de(marcas, &entrada.locator).and_then(|i| marcas.get(i)) else {
            continue;
        };
        let titulo = entrada.title.trim();
        if titulo.is_empty() {
            continue;
        }
        match situados.last_mut() {
            Some((desde, anterior)) if *desde == marca.start_ms => titulo.clone_into(anterior),
            // Un índice desordenado no puede hacer que un capítulo acabe antes de
            // empezar.
            Some((desde, _)) if *desde > marca.start_ms => {}
            _ => situados.push((marca.start_ms, titulo.to_owned())),
        }
    }
    let finales: Vec<u64> = situados
        .iter()
        .skip(1)
        .map(|(desde, _)| *desde)
        .chain([duracion_ms])
        .collect();
    situados
        .into_iter()
        .zip(finales)
        .map(|((start_ms, title), end_ms)| CapituloDeAudio {
            title,
            start_ms,
            end_ms,
        })
        .collect()
}
