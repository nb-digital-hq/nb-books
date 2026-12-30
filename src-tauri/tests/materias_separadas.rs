//! Las materias que un EPUB trae pegadas en una sola etiqueta: la migración que separa las
//! que ya estaban y la función que separa las nuevas tienen que hacer lo mismo.

use nb_books_lib::db::catalog::Subject;
use nb_books_lib::db::Database;
use rusqlite::Connection;

const MIGRACION: &str = include_str!("../migrations/V52__materias_separadas.sql");

const ETIQUETAS: &[&str] = &[
    "Novela, Fantástico, Infantil, Juvenil",
    "Ensayo; Historia ;Política",
    "Relato, Épico",
    "Novela",
    "Novela,",
    "Novela, Novela",
    "Historia, 1939-1945",
    "Tolkien, J. R. R.",
    "United States--History, Military",
    "Kings and rulers, in literature",
    "Arte, ética",
];

fn materias(conn: &Connection, edicion: &str) -> Vec<String> {
    let mut v: Vec<String> = Subject::list_for_edition(conn, edicion)
        .expect("materias")
        .into_iter()
        .map(|s| s.label)
        .collect();
    v.sort();
    v
}

#[test]
fn separa_listas_y_respeta_los_encabezamientos() {
    assert_eq!(
        Subject::separar(" Novela, Fantástico, Infantil "),
        ["Novela", "Fantástico", "Infantil"]
    );
    for entera in &ETIQUETAS[6..] {
        assert_eq!(Subject::separar(entera), [*entera]);
    }
}

#[test]
fn la_migracion_hace_lo_mismo_que_la_importacion() {
    let db = Database::open_in_memory().expect("base");
    let conn = db.connection().expect("conexión");
    conn.execute_batch("INSERT INTO works (id, canonical_title) VALUES ('w', 'Obra');")
        .expect("obra");
    for (i, etiqueta) in ETIQUETAS.iter().enumerate() {
        let edicion = format!("e{i}");
        conn.execute(
            "INSERT INTO editions (id, work_id, title) VALUES (?1, 'w', ?1)",
            [&edicion],
        )
        .expect("edición");
        let materia = Subject::ensure(&conn, "local", etiqueta).expect("materia");
        Subject::link(&conn, &edicion, &materia.id).expect("enlace");
    }
    // Lo que escribe la persona no se toca, y un teléfono sigue con los mismos libros.
    let suya = Subject::ensure(&conn, "tag", "Playa, Verano").expect("etiqueta");
    Subject::link(&conn, "e3", &suya.id).expect("enlace");
    let pegada = Subject::ensure(&conn, "local", ETIQUETAS[0]).expect("materia");
    conn.execute(
        "INSERT INTO dispositivos (id, nombre, plataforma, huella_del_token)
         VALUES ('d', 'Teléfono', 'android', ?1)",
        ["a".repeat(64)],
    )
    .expect("teléfono");
    conn.execute(
        "INSERT INTO seleccion_de_dispositivos (dispositivo_id, tipo, clave) VALUES ('d', 'materia', ?1)",
        [&pegada.id],
    )
    .expect("selección");

    conn.execute_batch(MIGRACION).expect("migración");

    for (i, etiqueta) in ETIQUETAS.iter().enumerate() {
        let mut esperadas: Vec<String> = Subject::separar(etiqueta)
            .into_iter()
            .map(str::to_owned)
            .collect();
        if i == 3 {
            esperadas.push("Playa, Verano".to_owned());
        }
        esperadas.sort();
        assert_eq!(materias(&conn, &format!("e{i}")), esperadas, "{etiqueta}");
    }
    let elegido: Vec<(String, String)> = conn
        .prepare("SELECT tipo, clave FROM seleccion_de_dispositivos")
        .and_then(|mut c| c.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect())
        .expect("selección");
    assert_eq!(elegido, [("edicion".to_owned(), "e0".to_owned())]);
    // Los contadores de las estanterías siguen cuadrando con lo que hay.
    let descuadradas: i64 = conn
        .query_row(
            "SELECT count(*) FROM shelf_counts c
              WHERE c.kind = 'subject'
                AND c.tally <> (SELECT count(*) FROM edition_subjects es WHERE es.subject_id = c.shelf_key)",
            [],
            |f| f.get(0),
        )
        .expect("contadores");
    assert_eq!(descuadradas, 0);

    // Repetirla no cambia nada.
    conn.execute_batch(MIGRACION).expect("otra vez");
    assert_eq!(materias(&conn, "e2"), ["Relato", "Épico"]);
}
