//! Pruebas del crate.

use super::*;

#[test]
fn sin_caracteristicas_la_fachada_compila_y_dice_que_falta() {
    let m = modulos();
    assert_eq!(m.mesh, cfg!(feature = "mesh"));
    assert_eq!(requerir(m.mesh).is_ok(), cfg!(feature = "mesh"));
    assert_eq!(requerir(false), Err(Error::ModuloAusente));
}

#[test]
fn cada_app_pide_su_presencia_y_solo_sus_ambitos() {
    let s = ambitos_de("nb.sound");
    assert!(s.contains(&Scope::presence()));
    assert!(s.contains(&Scope::new("nb.sound", "playback.remote")));
    assert!(!s.iter().any(|x| x.app == "nb.books"));
    assert!(Scope::list_valid(&s));
    assert_eq!(ambitos_de("nb.capital").len(), 2);
}

#[test]
fn spotlight_fusiona_ordena_deduplica_y_limita() {
    use spotlight::*;
    assert!(Consulta::nueva("   ", 10).is_none());
    let c = Consulta::nueva(" lluvia ", 2).unwrap();
    assert_eq!(c.texto, "lluvia");
    let r = |app: &str, t: &str, p: f32, a: &str| Resultado {
        app: app.into(),
        tipo: "x".into(),
        titulo: t.into(),
        detalle: String::new(),
        accion: a.into(),
        puntuacion: p,
    };
    let f = fusionar(
        &c,
        vec![
            vec![
                r("nb.sound", "Lluvia", 0.9, "nb-sound://pista/1"),
                r("nb.sound", "Lluvia", 0.9, "nb-sound://pista/1"),
            ],
            vec![
                r("nb.books", "Lluvia de ideas", 0.95, "nb-books://nota/2"),
                r("nb.books", "mal", f32::NAN, "nb-books://x"),
            ],
            vec![r("nb.selfcare", "Día lluvioso", 0.5, "javascript:x")],
        ],
    );
    assert_eq!(f.len(), 2);
    assert_eq!(f[0].app, "nb.books");
    assert_eq!(f[1].app, "nb.sound");
    // El enlace debe ser de la propia app y llevar ruta.
    assert_eq!(prefijo_accion("nb.books").as_deref(), Some("nb-books://"));
    assert!(valido(&r("nb.books", "a", 0.5, "nb-books://libro/123")));
    assert!(!valido(&r("nb.books", "a", 0.5, "libro/123")));
    assert!(!valido(&r("nb.books", "a", 0.5, "nb-sound://pista/1")));
    assert!(!valido(&r("nb.books", "a", 0.5, "nb-books://")));
    assert!(!valido(&r("nb.books", "a", 1.5, "nb-books://libro/1")));
    assert!(!valido(&r("nb.books", "a", 0.5, "nb-books://libro 1")));
}

#[test]
fn la_agenda_muestra_solo_lo_vigente_de_cada_app_en_orden() {
    use agenda::*;
    let evento = |uid: &str, app: &str, inicio: u64, fin: Option<u64>, dia: bool| Evento {
        uid: uid.into(),
        app: app.into(),
        titulo: format!("Evento {uid}"),
        descripcion: String::new(),
        inicio,
        fin,
        dia_completo: dia,
    };
    let ahora = 1_798_200_000;
    let instantanea = |app: &str, eventos: Vec<Evento>| tablero::Instantanea {
        app: app.into(),
        revision: 1,
        actualizado: ahora,
        datos: serde_json::json!({ "agenda": eventos }),
        acciones: vec![],
    };
    let todas = de_instantaneas(&[
        instantanea(
            "nb.selfcare",
            vec![
                evento(
                    "cita",
                    "nb.selfcare",
                    ahora + 3_600,
                    Some(ahora + 7_200),
                    false,
                ),
                // Ya pasó.
                evento(
                    "vieja",
                    "nb.selfcare",
                    ahora - 7_200,
                    Some(ahora - 3_600),
                    false,
                ),
                // Una app no publica en nombre de otra.
                evento("ajena", "nb.capital", ahora + 60, None, false),
            ],
        ),
        instantanea(
            "nb.capital",
            vec![
                // Día completo que empezó hoy: sigue vigente hasta medianoche.
                evento("corte", "nb.capital", ahora - 3_600, None, true),
                evento("corte", "nb.capital", ahora - 3_600, None, true),
                // Ayer en UTC, pero todavía hoy en América: se conserva para que la interfaz
                // decida con el huso local.
                evento("ayer", "nb.capital", ahora - 30 * 3_600, None, true),
                // Ya acabó en todos los husos.
                evento("anteayer", "nb.capital", ahora - 40 * 3_600, None, true),
                evento("pago", "nb.capital", ahora + 86_400, None, false),
            ],
        ),
    ]);
    assert_eq!(todas.len(), 7, "la ajena se descarta al reunir");
    let v = proximos(todas, ahora, 10);
    let uids: Vec<&str> = v.iter().map(|e| e.uid.as_str()).collect();
    assert_eq!(uids, ["ayer", "corte", "cita", "pago"]);
    assert_eq!(proximos(v, ahora, 2).len(), 2);
}

#[test]
fn el_buzon_del_tablero_publica_lee_y_solo_acepta_ordenes_anunciadas() {
    use tablero::*;
    let d = tempfile::tempdir().unwrap();
    let i = Instantanea {
        app: "nb.sound".into(),
        revision: 3,
        actualizado: 10,
        datos: serde_json::json!({"titulo":"Canción","reproduciendo":true}),
        acciones: vec!["alternar".into(), "siguiente".into()],
    };
    publicar(d.path(), &i).unwrap();
    std::fs::write(d.path().join("nb.books.json"), b"{roto").unwrap();
    std::fs::write(d.path().join("ajena.json"), b"{}").unwrap();
    assert_eq!(leer_todas(d.path()), vec![i]);
    let o = Orden {
        id: "1".into(),
        accion: "alternar".into(),
        argumento: None,
        creada: 11,
    };
    ordenar(d.path(), "nb.sound", &o).unwrap();
    let mala = Orden {
        accion: "borrar_todo".into(),
        ..o.clone()
    };
    assert_eq!(ordenar(d.path(), "nb.sound", &mala), Err(Error::Invalido));
    assert_eq!(tomar_orden(d.path(), "nb.sound"), Some(o));
    assert_eq!(tomar_orden(d.path(), "nb.sound"), None);
    let otra = Instantanea {
        app: "otra".into(),
        revision: 0,
        actualizado: 0,
        datos: serde_json::Value::Null,
        acciones: vec![],
    };
    assert_eq!(publicar(d.path(), &otra), Err(Error::Invalido));
}

#[test]
fn spotlight_por_buzon_reune_respuestas_de_las_apps_que_buscan() {
    use spotlight::*;
    use tablero::*;
    let d = tempfile::tempdir().unwrap();
    for app in ["nb.sound", "nb.books"] {
        publicar(
            d.path(),
            &Instantanea {
                app: app.into(),
                revision: 1,
                actualizado: 1,
                datos: serde_json::Value::Null,
                acciones: vec!["buscar".into()],
            },
        )
        .unwrap();
    }
    let dir = d.path().to_owned();
    let app_sonido = std::thread::spawn(move || {
        for _ in 0..200 {
            if let Some(c) = tomar_consulta(&dir, "nb.sound") {
                responder(
                    &dir,
                    "nb.sound",
                    &[Resultado {
                        app: "nb.sound".into(),
                        tipo: "pista".into(),
                        titulo: format!("Resultado de {}", c.texto),
                        detalle: String::new(),
                        accion: "nb-sound://pista/7".into(),
                        puntuacion: 0.8,
                    }],
                )
                .unwrap();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });
    let r = consultar_buzon(
        d.path(),
        &Consulta::nueva("mar", 10).unwrap(),
        std::time::Duration::from_millis(600),
    );
    app_sonido.join().unwrap();
    // NB Books no respondió: no bloquea y solo llega lo de NB Sound.
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].titulo, "Resultado de mar");
}

#[test]
fn la_senal_de_instalacion_solo_vale_si_el_ejecutable_existe() {
    use presencia::*;
    let d = tempfile::tempdir().unwrap();
    let exe = d.path().join("nb-capital");
    std::fs::write(&exe, b"x").unwrap();
    anunciar_en(d.path(), "nb.capital", "1.1.0", &exe).unwrap();
    assert_eq!(leer_en(d.path(), "nb.capital").unwrap().version, "1.1.0");
    assert!(anunciar_en(d.path(), "nb.otra", "1", &exe).is_err());
    assert!(leer_en(d.path(), "nb.sound").is_none());
    std::fs::remove_file(&exe).unwrap();
    assert!(leer_en(d.path(), "nb.capital").is_none());
}
