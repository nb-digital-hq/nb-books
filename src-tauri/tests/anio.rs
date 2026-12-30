//! Tu año de lectura: que cada cosa cae en su año y su día, y que nada se inventa.

use nb_books_lib::anio;
use nb_books_lib::db::catalog::{Edition, NewEdition, NewWork, Work};
use nb_books_lib::db::Database;

fn edicion(db: &Database, titulo: &str, autor: &str) -> String {
    let conn = db.connection().expect("conexión");
    let obra = Work::create(
        &conn,
        &NewWork {
            canonical_title: titulo.to_owned(),
            original_language: None,
        },
    )
    .expect("obra");
    let id = Edition::create(
        &conn,
        &NewEdition {
            work_id: obra.id,
            title: titulo.to_owned(),
            subtitle: None,
            publisher: None,
            published_date: None,
            edition_statement: None,
            language: None,
            series_title: None,
            series_index: None,
        },
    )
    .expect("edición")
    .id;
    conn.execute(
        "INSERT OR IGNORE INTO contributors (id, name) VALUES (?1, ?1)",
        [autor],
    )
    .expect("autor");
    conn.execute(
        "INSERT INTO edition_contributors (edition_id, contributor_id, role, position)
         VALUES (?1, ?2, 'author', 0)",
        [&id, autor],
    )
    .expect("autoría");
    id
}

/// Una sesión que empieza a mediodía UTC, para que ninguna zona la cambie de día
/// salvo las de los extremos, y dura lo que se diga.
fn leer(db: &Database, edicion: &str, dia: &str, minutos: u32, hasta: f64) {
    let conn = db.connection().expect("conexión");
    let locator = |p: f64| {
        format!(
            r#"{{"version":1,"href":"c1.xhtml","mediaType":"application/xhtml+xml","locations":{{"fragments":[],"totalProgression":{p}}}}}"#
        )
    };
    conn.execute(
        "INSERT INTO reading_sessions (edition_id, started_at, ended_at, start_locator, end_locator)
         VALUES (?1, ?2 || 'T12:00:00.000Z',
                 strftime('%Y-%m-%dT%H:%M:%fZ', ?2 || 'T12:00:00.000Z', '+' || ?3 || ' minutes'),
                 ?4, ?5)",
        rusqlite::params![edicion, dia, minutos, locator(0.0), locator(hasta)],
    )
    .expect("sesión");
}

#[test]
fn cada_cosa_cae_en_su_anio() {
    let db = Database::open_in_memory().expect("base");
    let corto = edicion(&db, "El corto", "Ana Ruiz");
    let largo = edicion(&db, "El largo", "Berta Sanz");
    leer(&db, &corto, "2024-06-10", 30, 0.5);
    leer(&db, &corto, "2025-01-15", 40, 1.0);
    // Releer el final no lo termina otra vez.
    leer(&db, &corto, "2025-03-02", 5, 1.0);
    leer(&db, &largo, "2025-03-02", 90, 0.4);

    let conn = db.connection().expect("conexión");
    let anio = anio::anio(&conn, None, 0).expect("año");
    assert_eq!(anio.year, 2025, "sin pedirlo, el más reciente con lectura");
    assert_eq!(anio.years, [2025, 2024]);
    assert_eq!(anio.days.len(), 365);
    assert_eq!(anio.total_minutes, 135);
    assert_eq!(anio.days.iter().sum::<u32>(), 135);
    assert_eq!((anio.months[0], anio.months[2]), (40, 95));
    assert_eq!((anio.active_days, anio.books), (2, 2));
    let mejor = anio.best_day.expect("mejor día");
    assert_eq!((mejor.date.as_str(), mejor.minutes), ("2025-03-02", 95));

    assert_eq!(anio.finished, 1);
    assert_eq!(anio.finished_books.len(), 1);
    assert_eq!(anio.finished_books[0].title, "El corto");
    assert_eq!(anio.finished_books[0].minutes, 45, "solo los de este año");
    assert_eq!(
        anio.finished_books[0].finished_on.as_deref(),
        Some("2025-01-15")
    );
    let puestos: Vec<_> = anio.top_books.iter().map(|l| l.title.as_str()).collect();
    assert_eq!(puestos, ["El largo", "El corto"]);
    assert_eq!(anio.top_books[0].finished_on, None);
    assert_eq!(anio.top_authors[0].name, "Berta Sanz");

    let anterior = anio::anio(&conn, Some(2024), 0).expect("año");
    assert_eq!(anterior.days.len(), 366, "2024 fue bisiesto");
    assert_eq!((anterior.total_minutes, anterior.finished), (30, 0));
}

#[test]
fn un_anio_sin_nada_no_inventa_nada() {
    let db = Database::open_in_memory().expect("base");
    let conn = db.connection().expect("conexión");
    let anio = anio::anio(&conn, Some(2023), 7).expect("año");
    assert_eq!((anio.total_minutes, anio.finished, anio.books), (0, 0, 0));
    assert!(anio.years.is_empty() && anio.top_books.is_empty());
    assert_eq!(anio.best_day, None);
    assert_eq!(anio.best_hour, None);
    assert_eq!(anio.quote, None);
}

#[test]
fn la_imagen_solo_se_guarda_si_es_un_png() {
    let dir =
        nb_books_lib::paths::temporal_de_pruebas().join(format!("nb-anio-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("carpeta");
    let destino = dir.join("anio.png");
    assert!(anio::guardar_imagen(&destino, b"<html>").is_err());
    assert!(!destino.exists());
    anio::guardar_imagen(&destino, b"\x89PNG\r\n\x1a\nresto").expect("guardada");
    assert!(destino.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn un_dia_que_no_llega_al_minuto_se_ve_en_el_calendario() {
    let db = Database::open_in_memory().expect("base");
    let corto = edicion(&db, "El corto", "Ana Ruiz");
    leer(&db, &corto, "2025-01-15", 30, 0.5);
    let conn = db.connection().expect("conexión");
    conn.execute(
        "INSERT INTO reading_sessions (edition_id, started_at, ended_at, start_locator, end_locator)
         SELECT edition_id, '2025-01-16T12:00:00.000Z', '2025-01-16T12:00:20.000Z', start_locator, end_locator
         FROM reading_sessions",
        [],
    )
    .expect("sesión corta");
    let anio = anio::anio(&conn, None, 0).expect("año");
    assert_eq!(anio.active_days, 2);
    assert_eq!(anio.days[14..16], [30, 1]);
}
