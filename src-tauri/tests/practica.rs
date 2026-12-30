//! Practicar lo leído: retos sin modelo, progreso sin nota y tarjetas propias.

use nb_books_lib::ai::cuaderno::{self, TarjetaPropia};
use nb_books_lib::ai::repaso_espaciado::CalificacionRepaso;
use nb_books_lib::annotations::{self, NewAnnotation};
use nb_books_lib::db::catalog::AnnotationKind;
use nb_books_lib::db::catalog::{Edition, NewEdition, NewWork, Work};
use nb_books_lib::db::Database;
use nb_books_lib::practica::{self, ClaseDeReto, HUECO};
use nb_books_lib::reader::{Locations, Locator, TextContext};

const PASAJES: [(&str, &str); 4] = [
    (
        "La casa del puerto",
        "Aquella mañana los marineros encontraron la vieja lámpara encendida junto al muelle",
    ),
    (
        "El jardín de invierno",
        "Nadie recordaba cuándo habían plantado aquellos naranjos detrás del invernadero",
    ),
    (
        "Cartas desde el faro",
        "Escribía despacio, midiendo cada palabra como quien cuenta monedas prestadas",
    ),
    (
        "La última estación",
        "El tren llegaba siempre cuando los relojes del pueblo marcaban la medianoche",
    ),
];

fn edicion(db: &Database, titulo: &str) -> String {
    let conn = db.connection().expect("conexión");
    let obra = Work::create(
        &conn,
        &NewWork {
            canonical_title: titulo.to_owned(),
            original_language: None,
        },
    )
    .expect("obra");
    Edition::create(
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
    .id
}

fn marcar(db: &Database, edicion: &str, cita: &str) {
    let destino = Locator::new(
        "c1.xhtml",
        "application/xhtml+xml",
        Locations {
            progression: Some(0.5),
            ..Locations::default()
        },
        Some(TextContext {
            before: None,
            highlight: cita.to_owned(),
            after: None,
        }),
    )
    .expect("localizador");
    let conn = db.connection().expect("conexión");
    annotations::create(
        &conn,
        &NewAnnotation {
            edition_id: edicion.to_owned(),
            kind: AnnotationKind::Highlight,
            body: None,
            target: destino,
            payload: None,
        },
    )
    .expect("resaltado");
}

fn propia(edicion: &str, frente: &str) -> TarjetaPropia {
    TarjetaPropia {
        edition_id: edicion.to_owned(),
        front: frente.to_owned(),
        back: "La respuesta".to_owned(),
        options: None,
        correct: None,
        source: None,
    }
}

/// Con pasajes de varios libros hay retos, cada uno con su respuesta entre las
/// opciones, y la misma semilla da la misma tanda.
#[test]
fn los_retos_salen_de_lo_marcado_y_siempre_tienen_respuesta() {
    let db = Database::open_in_memory().expect("base");
    for (titulo, cita) in PASAJES {
        marcar(&db, &edicion(&db, titulo), cita);
    }
    let conn = db.connection().expect("conexión");
    let mut clases = Vec::new();
    for semilla in 0..12 {
        let tanda = practica::retos(&conn, semilla, 10).expect("retos");
        assert_eq!(tanda.len(), PASAJES.len(), "un reto por pasaje");
        assert_eq!(tanda, practica::retos(&conn, semilla, 10).expect("retos"));
        for reto in tanda {
            assert_eq!(reto.options.len(), 4);
            let correcta = &reto.options[reto.correct as usize];
            let (_, cita) = PASAJES
                .iter()
                .find(|(t, _)| *t == reto.title)
                .expect("el libro del pasaje");
            match reto.kind {
                ClaseDeReto::Completar => {
                    assert_eq!(&reto.text.replace(HUECO, correcta), cita);
                    assert!(!reto.text.contains(correcta.as_str()));
                }
                ClaseDeReto::Libro => {
                    assert_eq!(correcta, &reto.title);
                    assert_eq!(&reto.text, cita);
                }
                ClaseDeReto::Palabra => panic!("no hay vocabulario"),
            }
            assert!(reto.locator.is_some(), "se puede volver al pasaje");
            clases.push(reto.kind);
        }
    }
    assert!(clases.contains(&ClaseDeReto::Completar));
    assert!(clases.contains(&ClaseDeReto::Libro));
}

/// Sin nada marcado no hay retos a medias, y los retos no tocan los repasos.
#[test]
fn sin_material_no_se_inventa_nada() {
    let db = Database::open_in_memory().expect("base");
    let libro = edicion(&db, "La casa del puerto");
    let conn = db.connection().expect("conexión");
    assert!(practica::retos(&conn, 1, 10).expect("retos").is_empty());
    drop(conn);
    marcar(&db, &libro, "Corto");
    let conn = db.connection().expect("conexión");
    assert!(practica::retos(&conn, 1, 10).expect("retos").is_empty());
}

/// La gráfica trae todos sus días, y las tarjetas se reparten sin perder ninguna.
#[test]
fn el_progreso_cuenta_lo_hecho_y_lo_que_viene() {
    let db = Database::open_in_memory().expect("base");
    let libro = edicion(&db, "La casa del puerto");
    let mut conn = db.connection().expect("conexión");
    let vacio = practica::progreso(&conn).expect("progreso");
    assert_eq!(vacio.days.len(), practica::DIAS_DE_PROGRESO as usize);
    assert_eq!(vacio.upcoming.len(), 7);
    assert_eq!(
        (vacio.fresh, vacio.learning, vacio.known, vacio.due),
        (0, 0, 0, 0)
    );

    let ids: Vec<String> = ["Una", "Dos", "Tres", "Cuatro"]
        .iter()
        .map(|f| {
            cuaderno::crear_propia(&mut conn, propia(&libro, f))
                .expect("tarjeta")
                .id
        })
        .collect();
    cuaderno::responder_tarjeta(&mut conn, &ids[0], CalificacionRepaso::Good).expect("repaso");
    cuaderno::responder_tarjeta(&mut conn, &ids[1], CalificacionRepaso::Again).expect("repaso");
    conn.execute(
        "UPDATE study_cards SET interval_days = 40, last_reviewed_at = created_at,
                due_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '+40 days') WHERE id = ?1",
        [&ids[2]],
    )
    .expect("una sabida");

    let p = practica::progreso(&conn).expect("progreso");
    let hoy = p.days.last().expect("hoy");
    assert_eq!((hoy.reviews, hoy.remembered), (2, 1));
    assert_eq!((p.fresh, p.learning, p.known), (1, 2, 1));
    assert!(p.upcoming[0].cards >= 1, "la nueva toca hoy");
    assert!(p.upcoming.iter().map(|d| d.cards).sum::<u32>() <= 3);
}

/// Lo que escribe la persona queda dicho como suyo, y no hace falta plantilla.
#[test]
fn una_tarjeta_propia_dice_que_es_propia() {
    let db = Database::open_in_memory().expect("base");
    let libro = edicion(&db, "La casa del puerto");
    let mut conn = db.connection().expect("conexión");
    let hecha = cuaderno::crear_propia(&mut conn, propia(&libro, "¿Quién encendió la lámpara?"))
        .expect("tarjeta");
    assert_eq!(hecha.provider, cuaderno::PROVEEDOR_PROPIO);
    assert_eq!(hecha.template, cuaderno::PLANTILLA_PROPIA);
    assert!(hecha.sources.is_empty());
    assert!(
        cuaderno::crear_propia(&mut conn, propia(&libro, "la respuesta")).is_err(),
        "una tarjeta que se contesta a sí misma no vale"
    );
}
