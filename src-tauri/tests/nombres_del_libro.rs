//! Los nombres del libro, con dónde aparecen: local y sin IA.
//!
//! El criterio: sin llamar a ningún modelo; con la IA apagada funciona igual; mirar
//! no escribe ni una fila; y **lo que no se ha leído no se nombra**. Lo único que se
//! guarda es lo que la persona corrige, y se deshace.

mod comun;

use std::sync::Arc;

use nb_books_lib::db::catalog::StorageMode;
use nb_books_lib::db::Database;
use nb_books_lib::events::EventBus;
use nb_books_lib::library::{import_document, ImportContext, ImportOutcome, ImportRequest};
use nb_books_lib::mundo::{Ajuste, Ajustes, NameChange, Recorrido};
use nb_books_lib::reader::epub::EpubFactory;
use nb_books_lib::reader::progress::ProgressTracker;
use nb_books_lib::reader::{DocumentProvider, ProviderFactory, ProviderRegistry, SessionStore};

const CONTENEDOR: &str = r#"<?xml version="1.0"?><container version="1.0"
  xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles>
  <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles></container>"#;

const PAQUETE: &str = r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Una familia</dc:title></metadata>
  <manifest>
    <item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/>
    <item id="c2" href="c2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine><itemref idref="c1"/><itemref idref="c2"/></spine></package>"#;

/// Texto propio, con nombres que se repiten, un nombre compuesto con conector, una
/// palabra que solo va a principio de frase y otra que se nombra una vez.
const CAPITULO_1: &str = r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><body>
  <p>Hacía calor cuando José Arcadio Buendía llegó al pueblo con Úrsula de la Vega.</p>
  <p>Entonces el pueblo se llamó Macondo, y en Macondo no llovía nunca.</p>
  <p>Mañana lloverá, dijo José Arcadio Buendía. Mañana, repitió.</p>
  <p>Úrsula de la Vega no le creyó. Un gitano llamado Melquíades pasó por allí.</p>
</body></html>"#;

const CAPITULO_2: &str = r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><body>
  <p>Años después, José Arcadio Buendia volvió a Macondo sin su tilde.</p>
  <p>Y Úrsula de la Vega le esperaba. Mañana, pensó, mañana.</p>
</body></html>"#;

struct Libro {
    dir: std::path::PathBuf,
    db: Database,
    archivo: String,
    registro: ProviderRegistry,
}

impl Drop for Libro {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn libro(nombre: &str) -> Libro {
    let dir = nb_books_lib::paths::temporal_de_pruebas()
        .join(format!("nb-nombres-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let origen = dir.join("origen");
    std::fs::create_dir_all(&origen).expect("origen");
    let ruta = origen.join("familia.epub");
    std::fs::write(
        &ruta,
        comun::zip_sin_comprimir(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTENEDOR.as_bytes()),
            ("OEBPS/content.opf", PAQUETE.as_bytes()),
            ("OEBPS/c1.xhtml", CAPITULO_1.as_bytes()),
            ("OEBPS/c2.xhtml", CAPITULO_2.as_bytes()),
        ]),
    )
    .expect("libro");
    let db = Database::open(&dir.join("nb.sqlite")).expect("base");
    let archivo = {
        let mut conn = db.connection().expect("conexión");
        match import_document(
            &mut conn,
            &ImportContext {
                scope: &origen,
                library: &dir.join("biblioteca"),
                bus: &EventBus::new(),
            },
            &ImportRequest {
                source: ruta,
                storage_mode: StorageMode::Referenced,
                root: None,
            },
        )
        .expect("importación")
        {
            ImportOutcome::Imported(d) => d.file.id.clone(),
            ImportOutcome::AlreadyInLibrary(f) | ImportOutcome::Duplicate(f) => f.id.clone(),
        }
    };
    let mut registro = ProviderRegistry::new();
    registro.register(Box::new(EpubFactory::solo_texto()));
    Libro {
        dir,
        db,
        archivo,
        registro,
    }
}

/// Cuántas veces ha escrito **otra** conexión en la base desde que esta se abrió.
///
/// `data_version` cambia cuando otra conexión confirma una escritura, que es
/// exactamente lo que se quiere saber: si construir el índice escribió algo.
fn escrituras_ajenas(conn: &rusqlite::Connection) -> i64 {
    conn.query_row("PRAGMA data_version", [], |f| f.get(0))
        .expect("versión")
}

fn documento(libro: &Libro) -> Box<dyn DocumentProvider> {
    EpubFactory::solo_texto()
        .open(&libro.dir.join("origen/familia.epub"))
        .expect("abierto")
}

#[test]
fn los_nombres_salen_del_texto_y_mirarlos_no_escribe_nada() {
    let libro = libro("mundo");
    let almacen = SessionStore::new(Arc::new(ProgressTracker::new(libro.db.clone())));
    let sesion = almacen
        .open(&libro.db, &libro.registro, &libro.archivo)
        .expect("abierta");

    let testigo = libro.db.connection().expect("conexión");
    let antes = escrituras_ajenas(&testigo);
    let mundo = sesion.world(true).expect("mundo");
    let nombres: Vec<(&str, u32)> = mundo
        .names
        .iter()
        .map(|e| (e.name.as_str(), e.mentions))
        .collect();
    // El compuesto con su conector es uno, y la forma sin tilde cuenta como él.
    assert!(
        nombres.contains(&("José Arcadio Buendía", 3)),
        "{nombres:?}"
    );
    assert!(nombres.contains(&("Úrsula de la Vega", 3)), "{nombres:?}");
    assert!(nombres.contains(&("Macondo", 3)), "{nombres:?}");
    // "Mañana" solo va a principio de frase o en minúscula: no es un nombre. Y
    // Melquíades aparece una vez: por debajo del mínimo.
    assert!(!nombres.iter().any(|(n, _)| *n == "Mañana"), "{nombres:?}");
    assert!(
        !nombres.iter().any(|(n, _)| *n == "Melquíades"),
        "{nombres:?}"
    );
    for nombre in &mundo.names {
        assert_eq!(nombre.strip.iter().sum::<u32>(), nombre.mentions);
        assert_eq!(nombre.first.href, "OEBPS/c1.xhtml");
    }
    // Los tres coinciden en los dos capítulos.
    assert_eq!(mundo.links.len(), 3);
    assert!(mundo.links.iter().all(|l| l.together == 2 && l.a < l.b));

    let pasajes = sesion
        .world_passages("José Arcadio Buendía", Some("Macondo"), true)
        .expect("pasajes");
    let capitulos: Vec<&str> = pasajes.iter().map(|p| p.locator.href.as_str()).collect();
    assert_eq!(capitulos, ["OEBPS/c1.xhtml", "OEBPS/c2.xhtml"]);
    assert!(pasajes[1].text.contains("Buendia"), "{}", pasajes[1].text);

    assert_eq!(
        escrituras_ajenas(&testigo),
        antes,
        "mirar el mundo de un libro no escribe nada: no cuesta disco"
    );
}

/// Lo que no se ha leído no se nombra, ni en la lista ni en los pasajes.
#[test]
fn lo_que_falta_por_leer_no_se_cuenta() {
    let libro = libro("sin-destripar");
    let almacen = SessionStore::new(Arc::new(ProgressTracker::new(libro.db.clone())));
    let sesion = almacen
        .open(&libro.db, &libro.registro, &libro.archivo)
        .expect("abierta");
    let recien = sesion.world(false).expect("mundo");
    assert!(recien.names.is_empty(), "al empezar no hay nada que contar");
    assert!(recien.until < 0.01);
    assert!(sesion
        .world_passages("Macondo", None, false)
        .expect("pasajes")
        .is_empty());

    // En el segundo capítulo ya se cuenta el primero, y solo él. Con dos menciones
    // vistas ningún nombre llega al mínimo, salvo que se unan dos.
    let documento = documento(&libro);
    let recorrido = Recorrido::de(&*documento).expect("recorrido");
    assert!(recorrido
        .mundo(Some(0.95), &Ajustes::new())
        .names
        .is_empty());
    let unidos: Ajustes = [(
        "ursula de la vega".to_owned(),
        Ajuste::Unir("jose arcadio buendia".to_owned()),
    )]
    .into();
    let a_medias = recorrido.mundo(Some(0.95), &unidos);
    assert_eq!(a_medias.names.len(), 1);
    assert_eq!(a_medias.names[0].mentions, 4, "solo las del primero");
    // Con el libro leído se cuenta todo.
    assert_eq!(recorrido.mundo(Some(0.995), &Ajustes::new()).names.len(), 3);
}

/// Unir, quitar y devolver nombres se guarda, y deshacerlo deja el libro como estaba.
#[test]
fn corregir_un_nombre_se_guarda_y_se_deshace() {
    let libro = libro("corregir");
    let almacen = SessionStore::new(Arc::new(ProgressTracker::new(libro.db.clone())));
    let sesion = almacen
        .open(&libro.db, &libro.registro, &libro.archivo)
        .expect("abierta");
    let original = sesion.world(true).expect("mundo");

    let unir = |a: &str, b: &str| sesion.change_name(a, &NameChange::Merge { into: b.to_owned() });
    unir("Macondo", "Úrsula de la Vega").expect("unir");
    // Unir el destino a un tercero se lleva a los que ya tenía.
    unir("Úrsula de la Vega", "José Arcadio Buendía").expect("unir");
    assert!(
        unir("José Arcadio Buendía", "Macondo").is_err(),
        "sería unirlo a sí mismo"
    );
    let unidos = sesion.world(true).expect("mundo");
    assert_eq!(unidos.names.len(), 1);
    assert_eq!(unidos.names[0].name, "José Arcadio Buendía");
    assert_eq!(unidos.names[0].mentions, 9);
    let mut dentro = unidos.names[0].merged.clone();
    dentro.sort();
    assert_eq!(dentro, ["Macondo", "Úrsula de la Vega"]);

    sesion
        .change_name("José Arcadio Buendía", &NameChange::Reset)
        .expect("separar");
    assert_eq!(sesion.world(true).expect("mundo"), original);

    sesion
        .change_name("Macondo", &NameChange::Hide)
        .expect("quitar");
    let sin = sesion.world(true).expect("mundo");
    assert!(!sin.names.iter().any(|n| n.name == "Macondo"));
    assert_eq!(sin.hidden, ["Macondo"]);
    sesion
        .change_name("Macondo", &NameChange::Reset)
        .expect("devolver");
    assert_eq!(sesion.world(true).expect("mundo"), original);
}

/// Volver atrás a mirar un pasaje no quita a nadie de la lista, y saltar adelante a
/// mirar y volver no los adelanta.
#[test]
fn lo_leido_no_baja_al_volver_ni_sube_al_asomarse() {
    let libro = libro("alcance");
    let almacen = SessionStore::new(Arc::new(ProgressTracker::new(libro.db.clone())));
    let sesion = almacen
        .open(&libro.db, &libro.registro, &libro.archivo)
        .expect("abierta");
    let principio = sesion.current().expect("posición");
    let en = |progresion: f64| {
        let mut l = principio.clone();
        l.locations.total_progression = Some(progresion);
        l
    };
    let hasta = || sesion.world(false).expect("mundo").until;
    for paso in 1..=10 {
        sesion.go_to(&en(f64::from(paso) * 0.04)).expect("leer");
    }
    assert!((hasta() - 0.4).abs() < 1e-9);
    sesion.go_to(&en(0.05)).expect("volver");
    assert!((hasta() - 0.4).abs() < 1e-9, "volver no lo baja");
    sesion.go_to(&en(0.9)).expect("asomarse");
    sesion.go_to(&en(0.1)).expect("volver");
    assert!((hasta() - 0.4).abs() < 1e-9, "asomarse no lo sube");
}
