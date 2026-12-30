//! Buzón local del tablero de NB Hub: instantánea, órdenes, Spotlight NB y Agenda de Vida.
//!
//! Contrato `integracion-suite.md`, secciones «Tablero», «Spotlight NB» y «Agenda de Vida»:
//!
//! - Publica `nb.books.json` con [`nb_suite::tablero::publicar`] solo cuando cambia algo
//!   visible y como máximo una vez por segundo.
//! - Anuncia las acciones `abrir` y `buscar`; toma las órdenes cada 500 ms y las valida.
//! - Responde las consultas de Spotlight en el mismo sondeo, muy por debajo de los 900 ms.
//! - Añade a `datos.agenda` los repasos de tarjetas de estudio de los próximos siete días.
//!
//! Solo agregados y títulos: nunca rutas, texto de los libros ni anotaciones. Se apaga en
//! Ajustes → NB Hub; apagado, se retira la instantánea para que el tablero no muestre datos
//! viejos.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use nb_suite::{agenda, spotlight, tablero};
use rusqlite::{Connection, OptionalExtension};
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

use super::{ahora, APP};
use crate::db::Database;
use crate::error::{NbError, NbResult};
use crate::idioma::t;
use crate::settings::{self, SettingKey, SettingValue};

/// Acciones que NB Books acepta del tablero.
pub const ACCIONES: [&str; 2] = ["abrir", "buscar"];
/// Prefijo de las rutas internas que entiende NB Books al abrirse.
pub const ESQUEMA: &str = "nb-books://";

const SONDEO: Duration = Duration::from_millis(250);
const ORDENES: Duration = Duration::from_millis(500);
const PUBLICACION: Duration = Duration::from_secs(2);

static ACTIVO: AtomicBool = AtomicBool::new(true);

fn fallo(e: &rusqlite::Error) -> NbError {
    tracing::error!(error = %e, "consulta del tablero");
    NbError::StorageFailure
}

/// Si la publicación está activa según Ajustes.
pub fn activo_en(conn: &Connection) -> bool {
    !matches!(
        settings::get(conn, SettingKey::SuiteBoard),
        Ok(SettingValue::Flag(false))
    )
}

/// Enciende o apaga la publicación en caliente.
pub fn fijar_activo(activo: bool) {
    ACTIVO.store(activo, Ordering::Release);
    if !activo {
        if let Some(dir) = tablero::carpeta() {
            retirar(&dir);
        }
    }
}

fn retirar(dir: &Path) {
    for sufijo in ["json", "orden.json", "consulta.json", "resultados.json"] {
        let _ = std::fs::remove_file(dir.join(format!("{APP}.{sufijo}")));
    }
}

fn frecuencia(dias: u32) -> &'static str {
    match dias {
        1 => "diaria",
        7 => "semanal",
        30 => "mensual",
        _ => "desactivada",
    }
}

/// Los `datos` de la instantánea de NB Books según el esquema del contrato.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si alguna consulta falla.
pub fn datos(conn: &Connection) -> NbResult<Value> {
    let actual: Option<(String, Option<String>, Option<f64>)> = conn
        .query_row(
            "SELECT e.title,
                    (SELECT group_concat(name, ', ') FROM (
                        SELECT c.name FROM edition_contributors ec
                          JOIN contributors c ON c.id = ec.contributor_id
                         WHERE ec.edition_id = e.id AND ec.role = 'author'
                         ORDER BY ec.position)),
                    json_extract(p.locator, '$.locations.totalProgression')
               FROM progress p JOIN editions e ON e.id = p.edition_id
              WHERE p.profile = 'default'
              ORDER BY p.updated_at DESC
              LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(|e| fallo(&e))?;

    // Páginas: diferencia de posición de las sesiones cerradas hoy. Las sesiones de un
    // documento sin paginación fija no tienen `position` y no suman.
    let paginas_hoy: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(max(0,
                    json_extract(end_locator, '$.locations.position')
                  - json_extract(start_locator, '$.locations.position'))), 0)
               FROM reading_sessions
              WHERE profile = 'default' AND end_locator IS NOT NULL
                AND date(started_at, 'localtime') = date('now', 'localtime')",
            [],
            |r| r.get(0),
        )
        .map_err(|e| fallo(&e))?;

    let repasos: i64 = conn
        .query_row(
            "SELECT count(*) FROM study_cards
              WHERE due_at <= strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            [],
            |r| r.get(0),
        )
        .map_err(|e| fallo(&e))?;

    let lectura = crate::home::lectura(conn)?;
    let cada_dias = crate::copia_seguridad::leer_frecuencia(conn)?;
    let ultima: Option<i64> = match settings::get(conn, SettingKey::BackupLastAt)? {
        SettingValue::Text(iso) if !iso.trim().is_empty() => conn
            .query_row("SELECT CAST(strftime('%s', ?1) AS INTEGER)", [iso], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| fallo(&e))?
            .flatten(),
        _ => None,
    };

    let mut d = json!({
        "paginasHoy": paginas_hoy.max(0),
        "minutosHoy": lectura.minutes_today,
        "rachaDias": lectura.streak_days,
        "enCurso": lectura.in_progress,
        "repasosPendientes": repasos.max(0),
        "copia": { "ultima": ultima, "frecuencia": frecuencia(cada_dias) },
        "agenda": agenda_de_repasos(conn)?,
    });
    if let Some((libro, autor, progreso)) = actual {
        d["libro"] = Value::String(libro);
        d["autor"] = Value::String(autor.unwrap_or_default());
        d["progreso"] = json!(progreso.unwrap_or(0.0).clamp(0.0, 1.0));
    }
    Ok(d)
}

/// Repasos de tarjetas de los próximos siete días, uno por día (los vencidos cuentan hoy).
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn agenda_de_repasos(conn: &Connection) -> NbResult<Vec<Value>> {
    let mut st = conn
        .prepare(
            // El día es el de quien lee; `inicio`, la medianoche UTC de esa fecha,
            // que es como NB Hub espera los eventos de día completo.
            "SELECT max(date(due_at, 'localtime'), date('now', 'localtime')) AS dia,
                    CAST(strftime('%s', max(date(due_at, 'localtime'),
                                            date('now', 'localtime'))) AS INTEGER),
                    count(*)
               FROM study_cards
              WHERE date(due_at, 'localtime') < date('now', 'localtime', '+8 days')
              GROUP BY dia ORDER BY dia",
        )
        .map_err(|e| fallo(&e))?;
    let filas = st
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })
        .map_err(|e| fallo(&e))?;
    let mut eventos = vec![];
    for fila in filas {
        let (dia, inicio, n) = fila.map_err(|e| fallo(&e))?;
        let evento = agenda::Evento {
            uid: format!("repaso-{}", dia.replace('-', "")),
            app: APP.to_owned(),
            titulo: format!(
                "{} ({n})",
                t(
                    "Tarjetas para repasar",
                    "Cards to review",
                    "Cartões para rever"
                )
            ),
            descripcion: String::new(),
            inicio: u64::try_from(inicio).unwrap_or(0),
            fin: None,
            dia_completo: true,
        };
        eventos.push(serde_json::to_value(evento).map_err(|_| NbError::Internal)?);
    }
    Ok(eventos)
}

/// Codifica un Locator en hexadecimal para una ruta `nb-books://pasaje/…`.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Busca en la biblioteca para Spotlight NB: títulos y autores primero, luego pasajes.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn buscar(
    conn: &Connection,
    consulta: &spotlight::Consulta,
) -> NbResult<Vec<spotlight::Resultado>> {
    let limite = usize::from(consulta.limite);
    let patron = format!(
        "%{}%",
        consulta
            .texto
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let mut st = conn
        .prepare(
            "SELECT e.title,
                    COALESCE((SELECT group_concat(name, ', ') FROM (
                        SELECT c.name FROM edition_contributors ec
                          JOIN contributors c ON c.id = ec.contributor_id
                         WHERE ec.edition_id = e.id AND ec.role = 'author'
                         ORDER BY ec.position)), ''),
                    (SELECT f.id FROM files f
                      WHERE f.edition_id = e.id AND f.availability = 'available' LIMIT 1),
                    e.title LIKE ?1 ESCAPE '\\'
               FROM editions e
              WHERE e.title LIKE ?1 ESCAPE '\\'
                 OR e.id IN (SELECT ec.edition_id FROM edition_contributors ec
                               JOIN contributors c ON c.id = ec.contributor_id
                              WHERE c.name LIKE ?1 ESCAPE '\\')
              ORDER BY 4 DESC, e.title
              LIMIT ?2",
        )
        .map_err(|e| fallo(&e))?;
    let filas = st
        .query_map(rusqlite::params![patron, limite as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, bool>(3)?,
            ))
        })
        .map_err(|e| fallo(&e))?;
    let mut v = vec![];
    for fila in filas {
        let (titulo, autor, archivo, por_titulo) = fila.map_err(|e| fallo(&e))?;
        let Some(archivo) = archivo else { continue };
        v.push(spotlight::Resultado {
            app: APP.to_owned(),
            tipo: "libro".to_owned(),
            titulo,
            detalle: autor,
            accion: format!("{ESQUEMA}libro/{archivo}"),
            puntuacion: if por_titulo { 0.9 } else { 0.7 },
        });
    }
    if v.len() < limite {
        if let Ok(hits) = crate::search::search_corpus(conn, &consulta.texto, limite - v.len(), 0) {
            for h in hits {
                let Some(archivo) = h.file_id else { continue };
                let locator = serde_json::to_vec(&h.locator).unwrap_or_default();
                let mut accion = format!("{ESQUEMA}pasaje/{archivo}/{}", hex(&locator));
                if accion.len() > 1024 {
                    accion = format!("{ESQUEMA}libro/{archivo}");
                }
                let detalle: String = h
                    .snippet
                    .replace(crate::search::MARCA_INICIO, "")
                    .replace(crate::search::MARCA_FIN, "")
                    .chars()
                    .take(200)
                    .collect();
                v.push(spotlight::Resultado {
                    app: APP.to_owned(),
                    tipo: "pasaje".to_owned(),
                    titulo: h.title.chars().take(300).collect(),
                    detalle,
                    accion,
                    puntuacion: 0.5,
                });
            }
        }
    }
    v.truncate(limite);
    Ok(v)
}

/// Lo que se pide a la interfaz al recibir una orden del tablero.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "tipo", rename_all = "camelCase")]
pub enum Peticion {
    /// Mostrar la ventana y, si viene, abrir la ruta interna.
    Abrir { ruta: Option<String> },
    /// Mostrar la ventana y buscar el texto en la biblioteca.
    Buscar { texto: String },
}

/// Valida una orden del tablero. Las no anunciadas o mal formadas se descartan.
#[must_use]
pub fn interpretar(orden: &tablero::Orden) -> Option<Peticion> {
    let arg = orden.argumento.as_ref();
    match orden.accion.as_str() {
        "abrir" => {
            let ruta = arg
                .and_then(|a| a.get("ruta").or(a.get("accion")))
                .and_then(Value::as_str)
                .filter(|r| r.starts_with(ESQUEMA) && r.len() <= 1024)
                .map(str::to_owned);
            Some(Peticion::Abrir { ruta })
        }
        "buscar" => {
            let texto = arg
                .and_then(|a| a.get("texto").or(a.get("q")))
                .and_then(Value::as_str)?;
            let c = spotlight::Consulta::nueva(texto, 1)?;
            Some(Peticion::Buscar { texto: c.texto })
        }
        _ => None,
    }
}

/// Estado del publicador entre vueltas: solo publica cuando cambian los datos.
#[derive(Default)]
pub struct Publicador {
    ultimo: Option<Value>,
    revision: u64,
}

impl Publicador {
    /// Publica si los datos cambiaron. Devuelve si escribió.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si no se puede escribir el buzón.
    pub fn publicar(&mut self, dir: &Path, datos: Value) -> NbResult<bool> {
        if self.ultimo.as_ref() == Some(&datos) {
            return Ok(false);
        }
        self.revision += 1;
        let i = tablero::Instantanea {
            app: APP.to_owned(),
            revision: self.revision,
            actualizado: ahora(),
            datos: datos.clone(),
            acciones: ACCIONES.iter().map(|a| (*a).to_owned()).collect(),
        };
        tablero::publicar(dir, &i).map_err(|_| NbError::StorageFailure)?;
        self.ultimo = Some(datos);
        Ok(true)
    }

    /// Olvida lo publicado (tras retirarlo), para volver a publicar al reactivar.
    pub fn olvidar(&mut self) {
        self.ultimo = None;
    }
}

/// Responde una consulta pendiente de Spotlight, si la hay.
pub fn atender_consulta(dir: &Path, db: &Database) {
    let Some(consulta) = spotlight::tomar_consulta(dir, APP) else {
        return;
    };
    let Some(consulta) = spotlight::Consulta::nueva(&consulta.texto, consulta.limite) else {
        let _ = spotlight::responder(dir, APP, &[]);
        return;
    };
    let resultados = db
        .connection()
        .and_then(|c| buscar(&c, &consulta))
        .unwrap_or_default();
    if let Err(e) = spotlight::responder(dir, APP, &resultados) {
        tracing::warn!(error = %e, "no se pudo responder a Spotlight NB");
    }
}

/// Arranca el hilo del buzón. Sin carpeta de tablero (sin `HOME`), no hace nada.
pub fn iniciar(app: AppHandle, db: Database, preferencias_puentes: PathBuf) {
    let Some(dir) = tablero::carpeta() else {
        tracing::info!("sin carpeta del tablero de NB Hub");
        return;
    };
    if let Ok(conn) = db.connection() {
        ACTIVO.store(activo_en(&conn), Ordering::Release);
    }
    let _ = std::thread::Builder::new()
        .name("nb-tablero".to_owned())
        .spawn(move || bucle(&app, &db, &dir, &preferencias_puentes));
}

fn bucle(app: &AppHandle, db: &Database, dir: &Path, preferencias_puentes: &Path) {
    let mut publicador = Publicador::default();
    let mut proxima_pub = Instant::now();
    let mut proxima_orden = Instant::now();
    loop {
        if ACTIVO.load(Ordering::Acquire) {
            let ahora = Instant::now();
            if ahora >= proxima_pub {
                proxima_pub = ahora + PUBLICACION;
                match db.connection().and_then(|c| datos(&c)) {
                    Ok(d) => {
                        if let Some(puentes) = super::puentes::carpeta() {
                            let p = super::puentes::leer(preferencias_puentes);
                            if let Err(e) = super::puentes::publicar(&puentes, &p, &d) {
                                tracing::warn!(code = e.code(), "puentes de la suite");
                            }
                        }
                        if let Err(e) = publicador.publicar(dir, d) {
                            tracing::warn!(code = e.code(), "no se pudo publicar en el tablero");
                        }
                    }
                    Err(e) => tracing::warn!(code = e.code(), "datos del tablero"),
                }
            }
            atender_consulta(dir, db);
            if ahora >= proxima_orden {
                proxima_orden = ahora + ORDENES;
                if let Some(orden) = tablero::tomar_orden(dir, APP) {
                    if let Some(p) = interpretar(&orden) {
                        crate::bandeja::mostrar_ventana(app);
                        let _ = app.emit("suite:peticion", &p);
                    }
                }
            }
        } else {
            publicador.olvidar();
        }
        std::thread::sleep(SONDEO);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_esquema_de_las_rutas_es_el_prefijo_de_spotlight_del_contrato() {
        assert_eq!(spotlight::prefijo_accion(APP).as_deref(), Some(ESQUEMA));
    }

    fn orden(accion: &str, argumento: Option<Value>) -> tablero::Orden {
        tablero::Orden {
            id: "1".into(),
            accion: accion.into(),
            argumento,
            creada: 1,
        }
    }

    #[test]
    fn solo_se_aceptan_las_acciones_anunciadas_y_rutas_propias() {
        assert_eq!(
            interpretar(&orden("abrir", None)),
            Some(Peticion::Abrir { ruta: None })
        );
        assert_eq!(
            interpretar(&orden(
                "abrir",
                Some(json!({"ruta": "nb-books://archivo/abc"}))
            )),
            Some(Peticion::Abrir {
                ruta: Some("nb-books://archivo/abc".into())
            })
        );
        assert_eq!(
            interpretar(&orden("abrir", Some(json!({"ruta": "file:///etc/passwd"})))),
            Some(Peticion::Abrir { ruta: None })
        );
        assert_eq!(
            interpretar(&orden("buscar", Some(json!({"texto": "  Quijote "})))),
            Some(Peticion::Buscar {
                texto: "Quijote".into()
            })
        );
        assert_eq!(interpretar(&orden("buscar", None)), None);
        assert_eq!(interpretar(&orden("borrar", None)), None);
    }

    #[test]
    fn el_publicador_solo_escribe_cuando_cambian_los_datos() {
        let dir = std::env::temp_dir().join(format!("nbb-tablero-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = Publicador::default();
        assert!(p.publicar(&dir, json!({"progreso": 0.5})).unwrap());
        assert!(!p.publicar(&dir, json!({"progreso": 0.5})).unwrap());
        assert!(p.publicar(&dir, json!({"progreso": 0.6})).unwrap());
        let todas = tablero::leer_todas(&dir);
        assert_eq!(todas.len(), 1);
        assert_eq!(todas[0].app, "nb.books");
        assert_eq!(todas[0].revision, 2);
        assert_eq!(todas[0].acciones, vec!["abrir", "buscar"]);
        // El tablero solo puede dejar órdenes anunciadas.
        let o = orden("abrir", None);
        assert!(tablero::ordenar(&dir, APP, &o).is_ok());
        assert!(tablero::ordenar(&dir, APP, &orden("borrar", None)).is_err());
        assert_eq!(tablero::tomar_orden(&dir, APP), Some(o));
        retirar(&dir);
        assert!(tablero::leer_todas(&dir).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn la_frecuencia_usa_los_nombres_del_contrato() {
        assert_eq!(frecuencia(0), "desactivada");
        assert_eq!(frecuencia(1), "diaria");
        assert_eq!(frecuencia(7), "semanal");
        assert_eq!(frecuencia(30), "mensual");
    }
}
