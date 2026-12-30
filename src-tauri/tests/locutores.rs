//! Los locutores con sus voces de verdad.
//!
//! Los modelos pesan sesenta megabytes cada uno y no entran en el repositorio, así que
//! esto solo hace algo con `NB_LOCUTORES` apuntando a la carpeta de modelos de NB Books
//! dentro de la suite (`…/nb-digital/models/nb.books`):
//!
//! ```text
//! NB_LOCUTORES=~/.local/share/nb-digital/models/nb.books \
//!   cargo test --test locutores -- --nocapture
//! ```
//!
//! Con `NB_LOCUTORES_SALIDA` deja además cada lectura en un WAV, para oírla. Los modelos
//! solo se leen.

use std::path::PathBuf;

use nb_books_lib::ai::presupuesto::Presupuesto;
use nb_books_lib::medidas::Medidas;
use nb_books_lib::voice::locutores::catalogo::{Locutor, LOCUTORES};
use nb_books_lib::voice::locutores::estilo::{Estilo, Pausas};
use nb_books_lib::voice::locutores::{fonemas, libro, Locutores};

const ES: &str = "En el siglo XIX, el Sr. Ruiz llegó a la ciudad con 21.000 pesos y una \
    maleta. —¿Quién vive ahí? —preguntó el muchacho—. Nadie respondió; solo se oía el mar.";
const EN: &str = "It was the 3rd of May, 1852, when Mr. Holloway finally opened the letter. \
    \u{201c}Who sent this?\u{201d} he asked. Nobody answered; the house was perfectly quiet.";
const PT: &str = "No século XIX, a Sra. Almeida chegou à cidade com 300 moedas e uma mala. \
    \u{2014} Quem mora ali? \u{2014} perguntou o rapaz. Ninguém respondeu; só se ouvia o mar.";

fn locutores() -> Option<std::sync::Arc<Locutores>> {
    let carpeta = PathBuf::from(std::env::var_os("NB_LOCUTORES")?);
    Some(Locutores::nuevos(
        &carpeta,
        Presupuesto::de_fabrica(8),
        Medidas::en_memoria(),
    ))
}

fn texto(l: &Locutor) -> &'static str {
    match &l.idioma()[..2] {
        "en" => EN,
        "pt" => PT,
        _ => ES,
    }
}

/// Cada voz instalada lee un párrafo, va por delante de lo que se escucha y suena: ni
/// silencio, ni picos recortados, ni una duración imposible.
#[test]
fn cada_voz_instalada_lee_un_parrafo_mas_deprisa_de_lo_que_dura() {
    let Some(locutores) = locutores() else { return };
    // `NB_LOCUTORES_SOLO=es` deja solo las de un idioma, para repartir la prueba.
    let solo = std::env::var("NB_LOCUTORES_SOLO").unwrap_or_default();
    let mut leidas = 0;
    for l in LOCUTORES
        .iter()
        .filter(|l| l.idioma().starts_with(&solo) && locutores.instalado(l))
    {
        let reloj = std::time::Instant::now();
        locutores.decir(l, "Uno.", 1.0).expect("carga");
        let carga = reloj.elapsed().as_secs_f32();
        let prueba = locutores.medir(l).expect("se mide");
        let sonido = locutores.decir(l, texto(l), 1.0).expect("lee");
        let segundos = sonido.duracion();
        #[allow(clippy::cast_precision_loss)]
        let eficaz = (sonido.muestras.iter().map(|x| x * x).sum::<f32>()
            / sonido.muestras.len() as f32)
            .sqrt();
        println!(
            "{:12} {:8} {} carga {carga:.1} s · factor {:.3} · {segundos:.1} s · nivel {eficaz:.3}",
            l.id,
            l.nombre,
            l.idioma(),
            prueba.value
        );
        assert!(prueba.value < 0.8, "{} va lenta: {}", l.id, prueba.value);
        assert!((6.0..22.0).contains(&segundos), "{}: {segundos}", l.id);
        assert!(eficaz > 0.04, "{} casi no suena", l.id);
        assert!(sonido.muestras.iter().all(|x| x.abs() < 0.98));
        if let Some(salida) = std::env::var_os("NB_LOCUTORES_SALIDA") {
            let salida = PathBuf::from(salida);
            std::fs::create_dir_all(&salida).expect("carpeta");
            nb_books_lib::voice::wav::escribir(
                &salida.join(format!("{}.wav", l.id)),
                &sonido.muestras,
                sonido.muestreo,
            )
            .expect("escribe");
        }
        leidas += 1;
    }
    println!("{leidas} voces");
    assert!(leidas > 0, "no hay ninguna instalada en esa carpeta");
}

/// La velocidad y las pausas cambian lo que dura, y en la dirección que dicen.
#[test]
fn la_velocidad_y_las_pausas_se_notan() {
    let Some(locutores) = locutores() else { return };
    let Some(l) = locutores.para(None) else {
        return;
    };
    let normal = locutores.decir(l, texto(l), 1.0).expect("lee").duracion();
    let rapida = locutores.decir(l, texto(l), 1.5).expect("lee").duracion();
    assert!(rapida < normal * 0.8, "{rapida} frente a {normal}");

    locutores.con_estilo(Estilo {
        pausas: Pausas::Largas,
        ..Estilo::default()
    });
    let pausada = locutores.decir(l, texto(l), 1.0).expect("lee").duracion();
    assert!(pausada > normal, "{pausada} frente a {normal}");
}

/// Lee lo que se le dé: `NB_LOCUTORES_GUION` es un archivo con `voz|nombre|texto` por
/// línea. Escribe los fonemas de cada una y, con `NB_LOCUTORES_SALIDA`, deja su WAV. Es
/// con lo que se compara si un cambio en cómo se lee se entiende mejor o peor.
#[test]
fn lee_un_guion() {
    let (Some(locutores), Some(guion)) = (locutores(), std::env::var_os("NB_LOCUTORES_GUION"))
    else {
        return;
    };
    if let Ok(estilo) = std::env::var("NB_LOCUTORES_ESTILO") {
        locutores.con_estilo(Estilo::leer(&estilo));
    }
    let salida = std::env::var_os("NB_LOCUTORES_SALIDA").map(PathBuf::from);
    let modelos = PathBuf::from(std::env::var_os("NB_LOCUTORES").expect("carpeta"));
    let diccionario = [modelos.clone(), modelos.with_file_name("nb.sound")]
        .iter()
        .find_map(|m| std::fs::read_to_string(m.join("voz-en-us-1/cmudict.dict")).ok())
        .map(|t| fonemas::Diccionario::leer(&t));
    for linea in std::fs::read_to_string(guion).expect("guion").lines() {
        let mut campos = linea.splitn(3, '|');
        let (Some(voz), Some(nombre), Some(texto)) = (campos.next(), campos.next(), campos.next())
        else {
            continue;
        };
        let l = LOCUTORES.iter().find(|l| l.id == voz).expect("voz");
        let preparado = libro::preparar(texto, l.dialecto);
        let ingles = diccionario
            .as_ref()
            .filter(|_| l.idioma().starts_with("en"));
        println!(
            "{voz}|{nombre}|{preparado}|{}",
            fonemas::fonemas(&preparado, l.dialecto, ingles)
        );
        let Some(salida) = &salida else { continue };
        std::fs::create_dir_all(salida).expect("carpeta");
        let sonido = locutores.decir(l, texto, 1.0).expect("lee");
        nb_books_lib::voice::wav::escribir(
            &salida.join(format!("{voz}_{nombre}.wav")),
            &sonido.muestras,
            sonido.muestreo,
        )
        .expect("escribe");
    }
}
