//! Funciones entre apps de la suite (todas opcionales y apagadas de fábrica).
//!
//! Siguen el mismo patrón que el puente de precios de NB Capital: archivos de solo lectura en
//! `nb-digital/puentes/nb.books/` (hermana de la carpeta del tablero), escritos de forma
//! atómica y borrados al desactivarlos. No pasan por la red ni dependen de NB Hub.
//!
//! | Puente | Archivo / vía | Quién lo usa |
//! | --- | --- | --- |
//! | `habitos` | `lectura-v1.json`: minutos y páginas de hoy, racha, meta diaria | NB SelfCare (hábito «Leer») |
//! | `lecturas` | lee `nb.selfcare/lecturas-v1.json` (temas de salud) | NB Books propone libros de la biblioteca por tema |
//! | `compras` | `compras-v1.json`: libros comprados (título, importe, decimales ISO 4217, moneda, fecha) | NB Capital (gasto en «Libros») |
//! | `musica` | orden `alternar` al buzón de NB Sound (acción anunciada por NB Sound) | NB Sound (música de lectura) |
//! | `agenda` | `datos.agenda` del tablero (repasos) | NB Hub (Agenda de Vida) |
//! | `vault` | — | NB Vault aún no existe: deshabilitado |
//!
//! Un puente solo se puede activar si la otra app está presente: su archivo de presencia
//! `nb-digital/apps/<app>.json` (esquema 1, ADR-017 de NB Capital) con un `ejecutable` que existe,
//! o su instantánea en el tablero. NB Books publica el suyo al arrancar ([`publicar_presencia`]).

use std::path::{Path, PathBuf};

use nb_suite::tablero;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ahora;
use crate::error::{NbError, NbResult};

/// Puentes conocidos y la app con la que conectan.
pub const PUENTES: [(&str, &str); 6] = [
    ("habitos", "nb.selfcare"),
    ("lecturas", "nb.selfcare"),
    ("compras", "nb.capital"),
    ("musica", "nb.sound"),
    ("agenda", "nb.hub"),
    ("vault", "nb.vault"),
];

/// Una compra de libro anotada para NB Capital.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CompraLibro {
    pub titulo: String,
    /// Importe en la unidad menor de la moneda según ISO 4217 (`decimales_iso`).
    #[ts(type = "number")]
    pub importe: i64,
    /// Código ISO 4217.
    pub moneda: String,
    /// Segundos UNIX.
    #[ts(type = "number")]
    pub fecha: u64,
}

/// Decimales de la unidad menor según ISO 4217 (tabla A.1). `COP` vale 2 en ISO aunque en la
/// práctica se escriba sin decimales: NB Books envía siempre el importe con estos decimales.
#[must_use]
pub fn decimales_iso(moneda: &str) -> u8 {
    match moneda {
        "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF" | "UGX"
        | "UYI" | "VND" | "VUV" | "XAF" | "XOF" | "XPF" => 0,
        "BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        "CLF" | "UYW" => 4,
        _ => 2,
    }
}

impl CompraLibro {
    fn valida(&self) -> bool {
        let t = self.titulo.trim();
        !t.is_empty()
            && t.chars().count() <= 300
            && self.importe > 0
            && self.moneda.len() == 3
            && self.moneda.bytes().all(|b| b.is_ascii_uppercase())
    }
}

/// Estado de un puente para Ajustes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoPuente {
    pub id: String,
    pub app: String,
    /// La otra app está presente en este equipo.
    pub disponible: bool,
    pub activo: bool,
}

/// Preferencias guardadas (solo qué puentes están activos, meta y compras).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferencias {
    pub activos: Vec<String>,
    pub meta_minutos: u32,
    pub compras: Vec<CompraLibro>,
}

/// Carpeta común de la suite (`…/nb-digital`).
fn base() -> Option<PathBuf> {
    tablero::carpeta().and_then(|t| t.parent().map(Path::to_path_buf))
}

/// Carpeta de los puentes de NB Books.
#[must_use]
pub fn carpeta() -> Option<PathBuf> {
    base().map(|b| b.join("puentes").join("nb.books"))
}

/// Carpeta de archivos de presencia (`…/nb-digital/apps`).
#[must_use]
pub fn carpeta_apps() -> Option<PathBuf> {
    base().map(|b| b.join("apps"))
}

/// Si `dir/<app>.json` es un archivo de presencia válido con un ejecutable que existe.
#[must_use]
pub fn presencia_valida(dir: &Path, app: &str) -> bool {
    let Ok(b) = std::fs::read(dir.join(format!("{app}.json"))) else {
        return false;
    };
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b) else {
        return false;
    };
    v["esquema"] == 1
        && v["app"] == app
        && v["ejecutable"]
            .as_str()
            .map(Path::new)
            .is_some_and(|e| e.is_absolute() && e.is_file())
}

/// Escribe `apps/nb.books.json` (esquema 1) de forma atómica.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
pub fn publicar_presencia(dir: &Path, ejecutable: &Path) -> NbResult<()> {
    let v = serde_json::json!({
        "esquema": 1,
        "app": super::APP,
        "version": env!("CARGO_PKG_VERSION"),
        "ejecutable": ejecutable.to_string_lossy(),
        "actualizado": ahora(),
    });
    escribir(dir, "nb.books.json", Some(&v))
}

/// Si la app está presente: archivo de presencia válido o instantánea en el tablero.
#[must_use]
pub fn app_presente(dir_tablero: &Path, app: &str) -> bool {
    match app {
        "nb.vault" => false,
        "nb.hub" => dir_tablero.is_dir(),
        _ => {
            // En tests no se leen las presencias reales del equipo (ensayos herméticos).
            (!cfg!(test) && carpeta_apps().is_some_and(|d| presencia_valida(&d, app)))
                || tablero::leer_todas(dir_tablero)
                    .iter()
                    .any(|i| i.app == app)
        }
    }
}

/// Un tema de salud de NB SelfCare con los libros de la biblioteca que encajan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LecturaPorTema {
    pub clave: String,
    pub nombre: String,
    pub libros: Vec<LibroPropuesto>,
}

/// Libro propuesto para un tema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct LibroPropuesto {
    pub titulo: String,
    pub autor: String,
    pub file_id: String,
}

/// Palabras de búsqueda (ES/EN/PT) de cada clave de `lecturas-v1.json`.
fn palabras(clave: &str) -> &'static [&'static str] {
    match clave {
        "habitos" => &["hábito", "habito", "habit", "rutina", "routine"],
        "nutricion" => &["nutrici", "aliment", "nutrition", "diet", "comida", "food"],
        "ayuno" => &["ayuno", "fasting", "jejum"],
        "sueno" => &["sueño", "sueno", "sleep", "sono", "dormir"],
        "prevencion" => &["prevenci", "salud", "health", "saúde", "saude", "medicin"],
        "ejercicio" => &[
            "ejercicio",
            "exercise",
            "fitness",
            "deporte",
            "sport",
            "exercício",
        ],
        _ => &[],
    }
}

/// Lee los temas que publica NB SelfCare: `temas[{clave, nombre}]` (esquema 1, como mucho 64 KiB).
#[must_use]
pub fn temas_selfcare(dir_puentes: &Path) -> Vec<(String, String)> {
    let Ok(b) = std::fs::read(dir_puentes.join("nb.selfcare").join("lecturas-v1.json")) else {
        return vec![];
    };
    if b.len() > 64 * 1024 {
        return vec![];
    }
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(&b) else {
        return vec![];
    };
    if v["esquema"] != 1 || v["propietario"] != "nb.selfcare" {
        return vec![];
    }
    v["temas"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    let clave = t["clave"].as_str()?;
                    let nombre = t["nombre"].as_str()?;
                    (!palabras(clave).is_empty() && nombre.chars().count() <= 80)
                        .then(|| (clave.to_owned(), nombre.to_owned()))
                })
                .take(16)
                .collect()
        })
        .unwrap_or_default()
}

/// Libros de la biblioteca por tema (título o materia), como máximo 5 por tema.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn lecturas(
    conn: &rusqlite::Connection,
    temas: &[(String, String)],
) -> NbResult<Vec<LecturaPorTema>> {
    let mut st = conn
        .prepare(
            "SELECT e.title,
                    COALESCE((SELECT group_concat(name, ', ') FROM (
                        SELECT c.name FROM edition_contributors ec
                          JOIN contributors c ON c.id = ec.contributor_id
                         WHERE ec.edition_id = e.id AND ec.role = 'author'
                         ORDER BY ec.position)), ''),
                    (SELECT f.id FROM files f
                      WHERE f.edition_id = e.id AND f.availability = 'available' LIMIT 1)
               FROM editions e
              WHERE lower(e.title) LIKE ?1
                 OR e.id IN (SELECT es.edition_id FROM edition_subjects es
                               JOIN subjects s ON s.id = es.subject_id
                              WHERE lower(s.label) LIKE ?1)
              ORDER BY e.title LIMIT 5",
        )
        .map_err(|_| NbError::StorageFailure)?;
    let mut salida = vec![];
    for (clave, nombre) in temas {
        let mut libros: Vec<LibroPropuesto> = vec![];
        for p in palabras(clave) {
            let filas = st
                .query_map([format!("%{}%", p.to_lowercase())], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                    ))
                })
                .map_err(|_| NbError::StorageFailure)?;
            for f in filas {
                let (titulo, autor, archivo) = f.map_err(|_| NbError::StorageFailure)?;
                if let Some(file_id) = archivo {
                    if libros.len() < 5 && !libros.iter().any(|l| l.file_id == file_id) {
                        libros.push(LibroPropuesto {
                            titulo,
                            autor,
                            file_id,
                        });
                    }
                }
            }
        }
        salida.push(LecturaPorTema {
            clave: clave.clone(),
            nombre: nombre.clone(),
            libros,
        });
    }
    Ok(salida)
}

fn escribir(dir: &Path, nombre: &str, valor: Option<&serde_json::Value>) -> NbResult<()> {
    let destino = dir.join(nombre);
    let Some(v) = valor else {
        let _ = std::fs::remove_file(&destino);
        return Ok(());
    };
    std::fs::create_dir_all(dir).map_err(|_| NbError::StorageFailure)?;
    let tmp = destino.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, serde_json::to_vec(v).map_err(|_| NbError::Internal)?)
        .map_err(|_| NbError::StorageFailure)?;
    std::fs::rename(&tmp, &destino).map_err(|_| NbError::StorageFailure)
}

/// Lee las preferencias de `ruta` (o las de fábrica: todo apagado).
#[must_use]
pub fn leer(ruta: &Path) -> Preferencias {
    std::fs::read(ruta)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

/// Guarda las preferencias.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
pub fn guardar(ruta: &Path, p: &Preferencias) -> NbResult<()> {
    let dir = ruta.parent().ok_or(NbError::StorageFailure)?;
    let nombre = ruta
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("puentes.json");
    escribir(
        dir,
        nombre,
        Some(&serde_json::to_value(p).map_err(|_| NbError::Internal)?),
    )
}

/// Estado de todos los puentes.
#[must_use]
pub fn estado(dir_tablero: &Path, p: &Preferencias) -> Vec<EstadoPuente> {
    PUENTES
        .iter()
        .map(|(id, app)| {
            let disponible = app_presente(dir_tablero, app);
            EstadoPuente {
                id: (*id).to_owned(),
                app: (*app).to_owned(),
                disponible,
                activo: disponible && p.activos.iter().any(|a| a == id),
            }
        })
        .collect()
}

/// Activa o desactiva un puente. Solo se activa si la otra app está presente.
///
/// # Errors
///
/// [`NbError::ComponentUnavailable`] si el puente no existe o la otra app no está.
pub fn fijar(dir_tablero: &Path, p: &mut Preferencias, id: &str, activo: bool) -> NbResult<()> {
    let (_, app) = PUENTES
        .iter()
        .find(|(i, _)| *i == id)
        .ok_or(NbError::ComponentUnavailable)?;
    if activo && !app_presente(dir_tablero, app) {
        return Err(NbError::ComponentUnavailable);
    }
    p.activos.retain(|a| a != id);
    if activo {
        p.activos.push(id.to_owned());
    }
    Ok(())
}

fn activo(p: &Preferencias, id: &str) -> bool {
    p.activos.iter().any(|a| a == id)
}

/// Escribe (o borra) los archivos de los puentes según las preferencias y los datos del
/// tablero ya calculados.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
pub fn publicar(dir: &Path, p: &Preferencias, datos: &serde_json::Value) -> NbResult<()> {
    let lectura = activo(p, "habitos").then(|| {
        serde_json::json!({
            "version": 1,
            "app": "nb.books",
            "actualizado": ahora(),
            "minutosHoy": datos.get("minutosHoy").cloned().unwrap_or(0.into()),
            "paginasHoy": datos.get("paginasHoy").cloned().unwrap_or(0.into()),
            "rachaDias": datos.get("rachaDias").cloned().unwrap_or(0.into()),
            "metaMinutos": p.meta_minutos,
            "cumplida": p.meta_minutos > 0
                && datos.get("minutosHoy").and_then(serde_json::Value::as_u64).unwrap_or(0)
                    >= u64::from(p.meta_minutos),
        })
    });
    escribir(dir, "lectura-v1.json", lectura.as_ref())?;
    let compras = activo(p, "compras").then(|| {
        serde_json::json!({
            "version": 1,
            "app": "nb.books",
            "categoria": "libros",
            "compras": p.compras.iter().map(|c| serde_json::json!({
                "titulo": c.titulo,
                "importe": c.importe,
                "decimales": decimales_iso(&c.moneda),
                "moneda": c.moneda,
                "fecha": c.fecha,
            })).collect::<Vec<_>>(),
        })
    });
    escribir(dir, "compras-v1.json", compras.as_ref())
}

/// Anota una compra (máximo 500, se descartan las más antiguas).
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si la compra no es válida; [`NbError::ComponentUnavailable`]
/// si el puente de compras está apagado.
pub fn anotar_compra(p: &mut Preferencias, c: CompraLibro) -> NbResult<()> {
    if !activo(p, "compras") {
        return Err(NbError::ComponentUnavailable);
    }
    if !c.valida() {
        return Err(NbError::PathNotAllowed);
    }
    p.compras.push(CompraLibro {
        titulo: c.titulo.trim().to_owned(),
        ..c
    });
    let sobra = p.compras.len().saturating_sub(500);
    p.compras.drain(..sobra);
    Ok(())
}

/// Pide a NB Sound que alterne la música (orden `alternar` del contrato del tablero).
///
/// # Errors
///
/// [`NbError::ComponentUnavailable`] si el puente está apagado o NB Sound no anuncia la acción.
pub fn musica(dir_tablero: &Path, p: &Preferencias) -> NbResult<()> {
    if !activo(p, "musica") {
        return Err(NbError::ComponentUnavailable);
    }
    let orden = tablero::Orden {
        id: format!("nbb{:x}", ahora()),
        accion: "alternar".to_owned(),
        argumento: None,
        creada: ahora(),
    };
    tablero::ordenar(dir_tablero, "nb.sound", &orden).map_err(|_| NbError::ComponentUnavailable)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn sound(dir: &Path) {
        tablero::publicar(
            dir,
            &tablero::Instantanea {
                app: "nb.sound".into(),
                revision: 1,
                actualizado: 1,
                datos: serde_json::json!({}),
                acciones: vec!["alternar".into()],
            },
        )
        .unwrap();
    }

    #[test]
    fn un_puente_solo_se_activa_con_la_otra_app_presente_y_vault_nunca() {
        let dir = std::env::temp_dir().join(format!("nbb-puentes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Preferencias::default();
        assert!(estado(&dir, &p).iter().all(|e| !e.activo));
        assert_eq!(
            fijar(&dir, &mut p, "musica", true),
            Err(NbError::ComponentUnavailable)
        );
        assert_eq!(musica(&dir, &p), Err(NbError::ComponentUnavailable));
        sound(&dir);
        fijar(&dir, &mut p, "musica", true).unwrap();
        musica(&dir, &p).unwrap();
        assert_eq!(
            tablero::tomar_orden(&dir, "nb.sound").unwrap().accion,
            "alternar"
        );
        assert_eq!(
            fijar(&dir, &mut p, "vault", true),
            Err(NbError::ComponentUnavailable)
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn los_decimales_siguen_iso_4217() {
        assert_eq!(decimales_iso("COP"), 2);
        assert_eq!(decimales_iso("EUR"), 2);
        assert_eq!(decimales_iso("JPY"), 0);
        assert_eq!(decimales_iso("KWD"), 3);
        assert_eq!(decimales_iso("CLF"), 4);
    }

    #[test]
    fn la_presencia_exige_esquema_app_y_ejecutable_existente() {
        let dir = std::env::temp_dir().join(format!("nbb-presencia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let exe = std::env::current_exe().unwrap();
        publicar_presencia(&dir, &exe).unwrap();
        assert!(presencia_valida(&dir, "nb.books"));
        assert!(!presencia_valida(&dir, "nb.capital"));
        publicar_presencia(&dir, Path::new("/no/existe/nb-books")).unwrap();
        assert!(!presencia_valida(&dir, "nb.books"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn los_temas_de_selfcare_proponen_libros_por_titulo_o_materia() {
        let dir = std::env::temp_dir().join(format!("nbb-lecturas-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("nb.selfcare")).unwrap();
        std::fs::write(
            dir.join("nb.selfcare/lecturas-v1.json"),
            r#"{"esquema":1,"propietario":"nb.selfcare","temas":[{"clave":"sueno","nombre":"Sueño"},{"clave":"otra","nombre":"X"}]}"#,
        )
        .unwrap();
        let temas = temas_selfcare(&dir);
        assert_eq!(temas, vec![("sueno".to_owned(), "Sueño".to_owned())]);
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE editions (id TEXT, title TEXT);
             CREATE TABLE files (id TEXT, edition_id TEXT, availability TEXT);
             CREATE TABLE contributors (id TEXT, name TEXT);
             CREATE TABLE edition_contributors (edition_id TEXT, contributor_id TEXT, role TEXT, position INT);
             CREATE TABLE subjects (id TEXT, label TEXT);
             CREATE TABLE edition_subjects (edition_id TEXT, subject_id TEXT);
             INSERT INTO editions VALUES ('e1', 'Dormir mejor'), ('e2', 'Novela'), ('e3', 'Manual');
             INSERT INTO files VALUES ('f1','e1','available'), ('f2','e2','available'), ('f3','e3','available');
             INSERT INTO subjects VALUES ('s1', 'Sleep science');
             INSERT INTO edition_subjects VALUES ('e3', 's1');",
        )
        .unwrap();
        let l = lecturas(&conn, &temas).unwrap();
        let ids: Vec<_> = l[0].libros.iter().map(|b| b.file_id.as_str()).collect();
        assert_eq!(ids, vec!["f3", "f1"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn los_archivos_se_escriben_solo_activos_y_se_borran_al_apagar() {
        let dir = std::env::temp_dir().join(format!("nbb-puentes-arch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut p = Preferencias {
            activos: vec!["habitos".into(), "compras".into()],
            meta_minutos: 20,
            compras: vec![],
        };
        assert_eq!(
            anotar_compra(
                &mut p,
                CompraLibro {
                    titulo: " ".into(),
                    importe: 1,
                    moneda: "EUR".into(),
                    fecha: 1
                }
            ),
            Err(NbError::PathNotAllowed)
        );
        anotar_compra(
            &mut p,
            CompraLibro {
                titulo: "Libro".into(),
                importe: 1599,
                moneda: "EUR".into(),
                fecha: 1,
            },
        )
        .unwrap();
        publicar(
            &dir,
            &p,
            &serde_json::json!({"minutosHoy": 25, "paginasHoy": 10, "rachaDias": 3}),
        )
        .unwrap();
        let l: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("lectura-v1.json")).unwrap()).unwrap();
        assert_eq!(l["cumplida"], true);
        let c: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.join("compras-v1.json")).unwrap()).unwrap();
        assert_eq!(c["compras"][0]["importe"], 1599);
        assert_eq!(c["compras"][0]["decimales"], 2);
        p.activos.clear();
        publicar(&dir, &p, &serde_json::json!({})).unwrap();
        assert!(!dir.join("lectura-v1.json").exists());
        assert!(!dir.join("compras-v1.json").exists());
        let _ = std::fs::remove_dir_all(dir);
    }
}
