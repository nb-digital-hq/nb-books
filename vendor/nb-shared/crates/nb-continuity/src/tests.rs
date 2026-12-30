//! Pruebas del crate.

use super::*;
use nb_protocol::mesh::Scope;

#[test]
fn cada_mensaje_viaja_por_su_ambito_y_se_rechaza_por_otro() {
    let m = Mensaje::Clipboard {
        text: "hola".into(),
    };
    let cuerpo = m.cuerpo().unwrap();
    assert_eq!(m.ambito(), Scope::new("nb.hub", "continuity.clipboard"));
    assert!(m.ambito().known());
    assert_eq!(Mensaje::desde(&m.ambito(), &cuerpo).unwrap(), m);
    assert_eq!(
        Mensaje::desde(&Scope::new("nb.hub", "continuity.input"), &cuerpo),
        Err(Error::Ambito)
    );
    // Todos los ámbitos que usa el vocabulario existen en el catálogo de NB Mesh.
    let ejemplos = [
        Mensaje::Pointer { dx: 1.0, dy: 2.0 },
        Mensaje::Find { ring: true },
        Mensaje::Battery {
            level: 50,
            charging: false,
        },
        Mensaje::CommandListRequest,
        Mensaje::MediaRequest,
        Mensaje::Link {
            url: "https://example.org".into(),
        },
        Mensaje::Dictation {
            text: "x".into(),
            terminado: true,
        },
        Mensaje::NotificationDismiss { id: "a".into() },
        Mensaje::FileAccept { id: "abc".into() },
    ];
    for e in ejemplos {
        assert!(e.ambito().known(), "{e:?}");
        e.validar().unwrap();
    }
}

#[test]
fn la_validacion_acota_tamanos_rangos_y_enlaces() {
    assert!(
        Mensaje::Battery {
            level: 101,
            charging: true
        }
        .validar()
        .is_err()
    );
    assert!(
        Mensaje::Pointer {
            dx: f64::NAN,
            dy: 0.0
        }
        .validar()
        .is_err()
    );
    assert!(Mensaje::Pointer { dx: 1e9, dy: 0.0 }.validar().is_err());
    assert!(
        Mensaje::Click {
            button: Boton::Izquierdo,
            count: 0
        }
        .validar()
        .is_err()
    );
    assert!(
        Mensaje::Clipboard {
            text: "x".repeat(40_000)
        }
        .validar()
        .is_err()
    );
    assert!(!url_valida("javascript:alert(1)"));
    assert!(!url_valida("file:///etc/passwd"));
    assert!(!url_valida("https://"));
    assert!(!url_valida("https://a b"));
    assert!(url_valida("https://nbdigitallabs.lat/descargas?x=1"));
    assert!(Mensaje::CommandRun { id: "../x".into() }.validar().is_err());
    let raro = serde_json::json!({"t":"clipboard","text":"a","extra":1});
    assert!(Mensaje::desde(&Scope::new("nb.hub", "continuity.clipboard"), &raro).is_err());
}

#[test]
fn el_formato_json_es_estable_para_el_telefono() {
    let m = Mensaje::MediaControl {
        action: AccionMedios::Volumen { porcentaje: 40 },
    };
    assert_eq!(
        m.cuerpo().unwrap(),
        serde_json::json!({"t":"media_control","action":{"a":"volumen","porcentaje":40}})
    );
    let k = Mensaje::Key {
        key: Tecla::Enter,
        modifiers: vec![Modificador::Ctrl],
    };
    assert_eq!(
        k.cuerpo().unwrap(),
        serde_json::json!({"t":"key","key":"enter","modifiers":["ctrl"]})
    );
    let d = Mensaje::Dictation {
        text: "hola".into(),
        terminado: false,
    };
    assert_eq!(d.cuerpo().unwrap()["final"], false);
}

#[test]
fn saldos_y_dictado_para_apps_viajan_por_sus_ambitos() {
    let capital = Scope::new("nb.capital", "balances.read");
    let pedir = serde_json::json!({"t":"balances_request"});
    assert_eq!(
        Mensaje::desde(&capital, &pedir).unwrap(),
        Mensaje::BalancesRequest
    );
    assert!(Mensaje::desde(&Scope::presence(), &pedir).is_err());
    let saldos = Mensaje::Balances {
        datos: serde_json::json!({"moneda":"EUR","saldoTotal":10}),
        actualizado: 5,
    };
    assert_eq!(saldos.ambito(), capital);
    assert!(saldos.validar().is_ok());
    let enorme = Mensaje::Balances {
        datos: serde_json::json!({"x":"a".repeat(SALDOS_MAX)}),
        actualizado: 0,
    };
    assert!(enorme.validar().is_err());
    let agenda = Scope::new("nb.hub", "agenda.sync");
    let pedir_agenda = serde_json::json!({"t":"agenda_request"});
    assert_eq!(
        Mensaje::desde(&agenda, &pedir_agenda).unwrap(),
        Mensaje::AgendaRequest
    );
    assert!(Mensaje::desde(&capital, &pedir_agenda).is_err());
    let evento = serde_json::json!({"uid":"cita","app":"nb.selfcare","titulo":"Cita","inicio":1});
    let respuesta = Mensaje::Agenda {
        eventos: serde_json::json!([evento]),
    };
    assert_eq!(respuesta.ambito(), agenda);
    assert!(respuesta.validar().is_ok());
    let demasiados = Mensaje::Agenda {
        eventos: serde_json::Value::Array(vec![evento; AGENDA_EVENTOS_MAX + 1]),
    };
    assert!(demasiados.validar().is_err());
    let no_lista = Mensaje::Agenda {
        eventos: serde_json::json!({"uid":"x"}),
    };
    assert!(no_lista.validar().is_err());
    let dictado =
        serde_json::json!({"t":"app_dictation","app":"nb.capital","text":"gasto 20 cafe"});
    let m = Mensaje::desde(&Scope::new("nb.hub", "continuity.dictation"), &dictado).unwrap();
    assert!(matches!(m, Mensaje::AppDictation { .. }));
    let ajena = serde_json::json!({"t":"app_dictation","app":"nb.otra","text":"x"});
    assert!(Mensaje::desde(&Scope::new("nb.hub", "continuity.dictation"), &ajena).is_err());
}

#[test]
fn un_archivo_viaja_por_bloques_y_llega_identico_con_nombre_libre() {
    let origen = tempfile::tempdir().unwrap();
    let destino = tempfile::tempdir().unwrap();
    let ruta = origen.path().join("informe final.pdf");
    let datos: Vec<u8> = (0..(archivos::BLOQUE * 3 + 17))
        .map(|i| (i % 251) as u8)
        .collect();
    std::fs::write(&ruta, &datos).unwrap();
    std::fs::write(destino.path().join("informe final.pdf"), b"ya existia").unwrap();
    let (mut emisor, oferta) = archivos::Emisor::abrir(&ruta).unwrap();
    oferta.validar().unwrap();
    let mut receptor = archivos::Receptor::nuevo(destino.path(), &oferta).unwrap();
    let mut bloques = 0;
    loop {
        match emisor.siguiente().unwrap() {
            Some(Mensaje::FileChunk { index, data, .. }) => {
                Mensaje::FileChunk {
                    id: emisor.id.clone(),
                    index,
                    data: data.clone(),
                }
                .validar()
                .unwrap();
                receptor.bloque(index, &data).unwrap();
                bloques += 1;
            }
            Some(Mensaje::FileDone { .. }) => break,
            otro => panic!("inesperado {otro:?}"),
        }
    }
    assert_eq!(bloques, 4);
    assert!(emisor.siguiente().unwrap().is_none());
    let final_ = receptor.terminar().unwrap();
    assert_eq!(final_.file_name().unwrap(), "informe final (1).pdf");
    assert_eq!(std::fs::read(final_).unwrap(), datos);
}

#[test]
fn un_bloque_fuera_de_orden_o_una_huella_distinta_no_dejan_archivo() {
    let destino = tempfile::tempdir().unwrap();
    let oferta = Mensaje::FileOffer {
        id: "abc123".into(),
        name: "../../etc/passwd".into(),
        size: 3,
        sha256: "0".repeat(64),
        dest: None,
    };
    let mut r = archivos::Receptor::nuevo(destino.path(), &oferta).unwrap();
    assert_eq!(r.nombre, "passwd");
    assert!(r.bloque(1, "YWJj").is_err());
    r.bloque(0, "YWJj").unwrap();
    assert_eq!(r.terminar(), Err(Error::Integridad));
    assert_eq!(std::fs::read_dir(destino.path()).unwrap().count(), 0);
}

#[test]
fn los_nombres_peligrosos_se_neutralizan() {
    assert_eq!(archivos::nombre_seguro("C:\\x\\..\\a.txt"), "a.txt");
    assert_eq!(archivos::nombre_seguro("CON.txt"), "archivo");
    assert_eq!(archivos::nombre_seguro(".."), "archivo");
    assert_eq!(archivos::nombre_seguro("a?b*.txt"), "ab.txt");
}

#[test]
fn los_comandos_se_guardan_publican_solo_nombre_y_no_admiten_controles() {
    let d = tempfile::tempdir().unwrap();
    let ruta = d.path().join("comandos.json");
    let mut r = comandos::Registro::abrir(&ruta).unwrap();
    let c = r
        .guardar(comandos::Comando {
            id: String::new(),
            nombre: "Bloquear pantalla".into(),
            programa: "loginctl".into(),
            argumentos: vec!["lock-session".into()],
        })
        .unwrap();
    assert_eq!(
        r.publicos(),
        vec![ComandoPublico {
            id: c.id.clone(),
            nombre: "Bloquear pantalla".into()
        }]
    );
    assert!(
        r.guardar(comandos::Comando {
            id: String::new(),
            nombre: "x\n".into(),
            programa: "sh".into(),
            argumentos: vec![],
        })
        .is_err()
    );
    let r2 = comandos::Registro::abrir(&ruta).unwrap();
    assert_eq!(r2.todos().len(), 1);
    assert_eq!(r2.ejecutar("no-existe"), Err(Error::NoEncontrado));
    let mut r2 = r2;
    r2.quitar(&c.id).unwrap();
    assert!(comandos::Registro::abrir(&ruta).unwrap().todos().is_empty());
}

#[test]
fn los_modulos_anunciados_reflejan_las_caracteristicas_compiladas() {
    let m = modulos();
    assert!(m.contains(&"clipboard".to_owned()));
    assert_eq!(m.contains(&"input".to_owned()), cfg!(feature = "entrada"));
}

#[cfg(all(feature = "entrada", target_os = "linux"))]
mod entrada_linux {
    use crate::entrada::*;
    use crate::*;

    #[test]
    fn los_eventos_se_traducen_a_keysyms_codigos_y_ordenes_de_ydotool() {
        assert_eq!(keysym_caracter('a'), 0x61);
        assert_eq!(keysym_caracter('ñ'), 0xf1);
        assert_eq!(keysym_caracter('€'), 0x0100_20ac);
        assert_eq!(keysym(Tecla::Enter), 0xff0d);
        assert_eq!(codigo_evdev(Tecla::Enter), 28);
        assert_eq!(ascii_us('A'), Some((30, true)));
        assert_eq!(ascii_us('?'), Some((53, true)));
        assert_eq!(ascii_us('ñ'), None);
        assert_eq!(
            ydotool_args(&Evento::Clic {
                boton: Boton::Derecho,
                veces: 2
            }),
            vec![vec![
                "click".to_owned(),
                "-r".into(),
                "2".into(),
                "0xC1".into()
            ]]
        );
        assert_eq!(
            ydotool_args(&Evento::Mover { dx: 3.4, dy: -2.6 }),
            vec![vec![
                "mousemove".to_owned(),
                "-x".into(),
                "3".into(),
                "-y".into(),
                "-3".into()
            ]]
        );
        assert_eq!(
            Evento::desde(&Mensaje::Text { text: "x".into() }),
            Some(Evento::Texto("x".into()))
        );
        assert_eq!(Evento::desde(&Mensaje::Find { ring: true }), None);
    }

    #[test]
    fn el_diagnostico_describe_el_entorno_sin_activar_nada() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let d = rt.block_on(diagnosticar());
        assert_eq!(d.sistema, "linux");
        assert_eq!(d.recomendado, d.disponibles.first().copied());
        assert!(!d.disponibles.is_empty() || d.avisos.iter().any(|a| a == "INPUT_NONE"));
    }
}

#[test]
fn el_vocabulario_tipo_kde_connect_viaja_por_sus_ambitos_y_se_acota() {
    let h = |c: &str| Scope::new("nb.hub", c);
    let casos = [
        (serde_json::json!({"t":"ping"}), Scope::presence()),
        (
            serde_json::json!({"t":"laser","x":0.5,"y":0.2,"visible":true}),
            h("continuity.input"),
        ),
        (
            serde_json::json!({"t":"notification_reply","id":"k","text":"ok"}),
            h("continuity.notifications"),
        ),
        (
            serde_json::json!({"t":"sms_send","id":"a1","address":"+57 300 000","body":"hola"}),
            h("continuity.sms"),
        ),
        (
            serde_json::json!({"t":"call_state","state":"ringing","number":"123"}),
            h("continuity.calls"),
        ),
        (
            serde_json::json!({"t":"contacts_request","offset":0}),
            h("continuity.contacts"),
        ),
        (
            serde_json::json!({"t":"fs_list","path":"Fotos/2026"}),
            h("continuity.filesystem"),
        ),
        (
            serde_json::json!({"t":"system_volume","step":-5}),
            h("continuity.system"),
        ),
        (
            serde_json::json!({"t":"system_lock"}),
            h("continuity.system"),
        ),
        (
            serde_json::json!({"t":"connectivity","network":"mobile","tech":"5G","signal":3}),
            h("continuity.connectivity"),
        ),
    ];
    for (cuerpo, ambito) in casos {
        assert!(Mensaje::desde(&ambito, &cuerpo).is_ok(), "{cuerpo}");
        assert!(Mensaje::desde(&h("continuity.clipboard"), &cuerpo).is_err());
    }
    let malos = [
        (
            serde_json::json!({"t":"fs_delete","path":"../secreto"}),
            h("continuity.filesystem"),
        ),
        (
            serde_json::json!({"t":"sms_send","id":"a1","address":"abc","body":"x"}),
            h("continuity.sms"),
        ),
        (
            serde_json::json!({"t":"laser","x":2.0,"y":0.2,"visible":true}),
            h("continuity.input"),
        ),
        (
            serde_json::json!({"t":"system_volume"}),
            h("continuity.system"),
        ),
        (
            serde_json::json!({"t":"connectivity","network":"satelite"}),
            h("continuity.connectivity"),
        ),
    ];
    for (cuerpo, ambito) in malos {
        assert!(Mensaje::desde(&ambito, &cuerpo).is_err(), "{cuerpo}");
    }
    // Compatibilidad: una notificación 1.0 sin acciones sigue siendo válida.
    let n =
        serde_json::json!({"t":"notification","id":"k","app":"A","title":"t","text":"x","time":1});
    assert!(Mensaje::desde(&h("continuity.notifications"), &n).is_ok());
}
