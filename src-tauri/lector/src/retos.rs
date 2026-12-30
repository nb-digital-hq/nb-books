//! Los retos: preguntas con lo que la persona marcó o buscó.
//!
//! # Un reto es una pregunta, no un examen
//!
//! Sale de lo que la persona marcó o buscó: una frase suya con un hueco, un pasaje
//! suyo sin el nombre del libro, una palabra que consultó. **No los escribe un
//! modelo**: se arman con lo que ya hay en la base, así que existen sin IA y nunca
//! afirman nada que el libro no diga. No se apuntan aciertos ni fallos, no hay
//! puntos ni días seguidos, y no tocan la programación de las tarjetas: acertar
//! aquí no aplaza un repaso.
//!
//! Vive en el motor de lectura para que el PC y el teléfono pregunten lo mismo con lo
//! mismo. Quien llama lee de su base los pasajes, los títulos y las definiciones.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::azar::Azar;
use crate::comparar::normalizar;
use crate::reader::Locator;

/// Cuántos retos se piden como mucho de una vez.
pub const MAXIMO_DE_RETOS: u32 = 20;

/// Entre cuántos caracteres tiene que medir un pasaje para dar un reto.
const PASAJE: std::ops::RangeInclusive<usize> = 40..=420;

/// Cuántas opciones tiene cada reto.
const OPCIONES: usize = 4;

/// Lo que se pregunta en un reto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "ChallengeKind"
)]
pub enum ClaseDeReto {
    /// Un pasaje marcado con una palabra de menos.
    Completar,
    /// De qué libro es un pasaje marcado.
    Libro,
    /// Qué significa una palabra consultada.
    Palabra,
}

/// Una pregunta para practicar.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "Challenge")]
pub struct Reto {
    pub kind: ClaseDeReto,
    /// El pasaje. En `completar`, con [`HUECO`] donde falta la palabra.
    pub text: String,
    /// La palabra por la que se pregunta, en `palabra`.
    pub term: Option<String>,
    pub options: Vec<String>,
    pub correct: u32,
    /// Título de la edición. **Se enseña después de responder.**
    pub title: String,
    pub file_id: Option<String>,
    /// Dónde está el pasaje, para volver a él.
    pub locator: Option<Locator>,
}

/// Lo que ocupa el sitio de la palabra que falta.
pub const HUECO: &str = "_____";

/// Un pasaje marcado, con lo que hace falta para preguntar por él.
#[derive(Debug, Clone, Deserialize)]
pub struct Pasaje {
    pub texto: String,
    pub titulo: String,
    /// La obra, para no ofrecer otra edición suya como si fuera otro libro.
    pub obra: String,
    pub archivo: Option<String>,
    pub locator: Locator,
}

/// Una tarjeta del vocabulario: la palabra en su contexto y lo que significa.
#[derive(Debug, Clone, Deserialize)]
pub struct Definicion {
    /// La frase, con la palabra entre «».
    pub anverso: String,
    /// «lema: definición».
    pub reverso: String,
    pub titulo: String,
    pub archivo: Option<String>,
    pub locator: Option<Locator>,
}

/// Las palabras de un texto que sirven de hueco: largas, enteras y con su sitio.
///
/// La primera se deja fuera porque su mayúscula es de la frase y no suya, y una que
/// sale dos veces porque la otra aparición la chiva.
fn palabras(texto: &str) -> Vec<(usize, &str)> {
    let mut halladas: Vec<(usize, &str)> = Vec::new();
    let mut inicio: Option<usize> = None;
    for (i, c) in texto.char_indices().chain([(texto.len(), ' ')]) {
        match (c.is_alphabetic(), inicio) {
            (true, None) => inicio = Some(i),
            (false, Some(desde)) => {
                if let Some(palabra) = texto.get(desde..i) {
                    halladas.push((desde, palabra));
                }
                inicio = None;
            }
            _ => {}
        }
    }
    let mut veces: BTreeMap<String, usize> = BTreeMap::new();
    for (_, palabra) in &halladas {
        *veces.entry(normalizar(palabra)).or_default() += 1;
    }
    halladas
        .into_iter()
        .skip(1)
        .filter(|(_, p)| p.chars().count() >= 5 && veces.get(&normalizar(p)) == Some(&1))
        .collect()
}

fn con_mayuscula(palabra: &str) -> bool {
    palabra.chars().next().is_some_and(char::is_uppercase)
}

/// Coloca la correcta entre las otras y devuelve las opciones y su sitio.
fn repartir(azar: &mut Azar, correcta: String, mut otras: Vec<String>) -> (Vec<String>, u32) {
    otras.push(correcta.clone());
    azar.baraja(&mut otras);
    let sitio = otras.iter().position(|o| *o == correcta).unwrap_or(0);
    (otras, u32::try_from(sitio).unwrap_or(0))
}

/// Las tres primeras que no se repiten entre sí ni con la correcta.
fn distractores<'a>(
    correcta: &str,
    candidatas: impl Iterator<Item = &'a str>,
) -> Option<Vec<String>> {
    let mut usadas = BTreeSet::from([normalizar(correcta)]);
    let otras: Vec<String> = candidatas
        .filter(|c| usadas.insert(normalizar(c)))
        .take(OPCIONES - 1)
        .map(str::to_owned)
        .collect();
    (otras.len() == OPCIONES - 1).then_some(otras)
}

fn completar(azar: &mut Azar, pasaje: &Pasaje, bolsa: &[String]) -> Option<Reto> {
    let mut candidatas = palabras(&pasaje.texto);
    // De las más largas, una cualquiera: la más larga siempre haría el reto
    // idéntico cada vez que saliera el mismo pasaje.
    candidatas.sort_by_key(|(_, p)| std::cmp::Reverse(p.chars().count()));
    candidatas.truncate(4);
    azar.baraja(&mut candidatas);
    let (desde, palabra) = *candidatas.first()?;
    let largo = palabra.chars().count();
    let mayuscula = con_mayuscula(palabra);
    let presentes: BTreeSet<String> = pasaje
        .texto
        .split(|c: char| !c.is_alphabetic())
        .map(normalizar)
        .collect();
    let mut otras: Vec<&str> = bolsa
        .iter()
        .map(String::as_str)
        .filter(|o| con_mayuscula(o) == mayuscula && !presentes.contains(&normalizar(o)))
        .collect();
    azar.baraja(&mut otras);
    // Las de un largo parecido, para que el hueco no se resuelva midiendo.
    otras.sort_by_key(|o| o.chars().count().abs_diff(largo) / 2);
    let otras = distractores(palabra, otras.into_iter())?;
    let antes = pasaje.texto.get(..desde)?;
    let despues = pasaje.texto.get(desde + palabra.len()..)?;
    let (options, correct) = repartir(azar, palabra.to_owned(), otras);
    Some(Reto {
        kind: ClaseDeReto::Completar,
        text: format!("{antes}{HUECO}{despues}"),
        term: None,
        options,
        correct,
        title: pasaje.titulo.clone(),
        file_id: pasaje.archivo.clone(),
        locator: Some(pasaje.locator.clone()),
    })
}

fn de_que_libro(azar: &mut Azar, pasaje: &Pasaje, titulos: &[(String, String)]) -> Option<Reto> {
    // Un pasaje que nombra su libro se contesta solo.
    if normalizar(&pasaje.texto).contains(&normalizar(&pasaje.titulo)) {
        return None;
    }
    let mut otros: Vec<&str> = titulos
        .iter()
        .filter(|(obra, _)| *obra != pasaje.obra)
        .map(|(_, titulo)| titulo.as_str())
        .collect();
    azar.baraja(&mut otros);
    let otros = distractores(&pasaje.titulo, otros.into_iter())?;
    let (options, correct) = repartir(azar, pasaje.titulo.clone(), otros);
    Some(Reto {
        kind: ClaseDeReto::Libro,
        text: pasaje.texto.clone(),
        term: None,
        options,
        correct,
        title: pasaje.titulo.clone(),
        file_id: pasaje.archivo.clone(),
        locator: Some(pasaje.locator.clone()),
    })
}

/// Lo que da cada palabra consultada. El reverso es «lema: definición»; en la opción
/// va solo la definición, porque el lema diría cuál es.
fn de_palabras(azar: &mut Azar, mut tarjetas: Vec<Definicion>, cuantos: usize) -> Vec<Reto> {
    azar.baraja(&mut tarjetas);
    let definiciones: Vec<String> = tarjetas
        .iter()
        .map(|t| definicion_sola(&t.reverso))
        .collect();
    let mut retos = Vec::new();
    for (i, tarjeta) in tarjetas.iter().enumerate() {
        if retos.len() >= cuantos {
            break;
        }
        let Some(correcta) = definiciones.get(i).filter(|d| !d.is_empty()) else {
            continue;
        };
        let Some(termino) = entre_comillas(&tarjeta.anverso) else {
            continue;
        };
        // Desde la siguiente y dando la vuelta: cada reto lleva otras tres.
        let candidatas = definiciones
            .iter()
            .cycle()
            .skip(i + 1)
            .take(definiciones.len().saturating_sub(1))
            .filter(|d| !d.is_empty())
            .map(String::as_str);
        let Some(otras) = distractores(correcta, candidatas) else {
            continue;
        };
        let (options, correct) = repartir(azar, correcta.clone(), otras);
        retos.push(Reto {
            kind: ClaseDeReto::Palabra,
            text: tarjeta.anverso.clone(),
            term: Some(termino.to_owned()),
            options,
            correct,
            title: tarjeta.titulo.clone(),
            file_id: tarjeta.archivo.clone(),
            locator: tarjeta.locator.clone(),
        });
    }
    retos
}

/// Cuánto de una definición cabe en una opción.
const LARGO_DE_OPCION: usize = 140;

fn definicion_sola(reverso: &str) -> String {
    let cuerpo = reverso.split_once(": ").map_or(reverso, |(_, d)| d).trim();
    if cuerpo.chars().count() <= LARGO_DE_OPCION {
        return cuerpo.to_owned();
    }
    let corto: String = cuerpo.chars().take(LARGO_DE_OPCION).collect();
    let hasta = corto.rfind(' ').unwrap_or(corto.len());
    format!("{}…", corto.get(..hasta).unwrap_or(&corto).trim_end())
}

fn entre_comillas(anverso: &str) -> Option<&str> {
    let (_, resto) = anverso.split_once('«')?;
    let (termino, _) = resto.split_once('»')?;
    (!termino.trim().is_empty()).then(|| termino.trim())
}

/// Una tanda de retos. La misma semilla con lo mismo da la misma tanda.
///
/// `titulos` son pares de obra y título de los libros que la persona conoce. Con poco
/// marcado salen pocos retos, y sin nada marcado ni consultado, ninguno: uno con las
/// opciones a medias se contesta sin leerlo.
#[must_use]
pub fn componer(
    pasajes: Vec<Pasaje>,
    titulos: &[(String, String)],
    definiciones: Vec<Definicion>,
    semilla: u64,
    limite: u32,
) -> Vec<Reto> {
    let limite = usize::try_from(limite.min(MAXIMO_DE_RETOS)).unwrap_or(0);
    let mut azar = Azar::nuevo(semilla);
    let mut vistos = BTreeSet::new();
    let mut pasajes: Vec<Pasaje> = pasajes
        .into_iter()
        .filter_map(|mut p| {
            p.texto = p.texto.split_whitespace().collect::<Vec<_>>().join(" ");
            (PASAJE.contains(&p.texto.chars().count()) && vistos.insert(normalizar(&p.texto)))
                .then_some(p)
        })
        .collect();
    let mut bolsa: Vec<String> = Vec::new();
    let mut en_bolsa = BTreeSet::new();
    for pasaje in &pasajes {
        for (_, palabra) in palabras(&pasaje.texto) {
            if en_bolsa.insert(palabra.to_owned()) {
                bolsa.push(palabra.to_owned());
            }
        }
    }
    azar.baraja(&mut pasajes);

    // Un tercio de cada clase, y lo que una no da lo ponen las otras.
    let mut palabras_ = de_palabras(&mut azar, definiciones, limite);
    let mut de_pasaje = Vec::new();
    for (i, pasaje) in pasajes.iter().enumerate() {
        if de_pasaje.len() >= limite {
            break;
        }
        let primero_el_libro = i % 2 == 1;
        let reto = if primero_el_libro {
            de_que_libro(&mut azar, pasaje, titulos)
                .or_else(|| completar(&mut azar, pasaje, &bolsa))
        } else {
            completar(&mut azar, pasaje, &bolsa)
                .or_else(|| de_que_libro(&mut azar, pasaje, titulos))
        };
        de_pasaje.extend(reto);
    }
    let reservadas = palabras_.len().min(limite.div_ceil(3));
    let caben = limite.saturating_sub(de_pasaje.len()).max(reservadas);
    palabras_.truncate(caben);
    de_pasaje.truncate(limite - palabras_.len());
    de_pasaje.append(&mut palabras_);
    azar.baraja(&mut de_pasaje);
    de_pasaje
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_hueco_nunca_es_la_primera_palabra_ni_una_repetida() {
        let halladas: Vec<&str> =
            palabras("Muchos años después, frente al pelotón, el coronel vio otro pelotón")
                .into_iter()
                .map(|(_, p)| p)
                .collect();
        assert_eq!(halladas, ["después", "frente", "coronel"]);
    }

    #[test]
    fn la_opcion_no_dice_el_lema_y_se_corta_en_una_palabra() {
        assert_eq!(
            definicion_sola("pelotón: grupo de soldados"),
            "grupo de soldados"
        );
        let larga = format!("lema: {}", "palabra ".repeat(40));
        let corta = definicion_sola(&larga);
        assert!(corta.ends_with("palabra…"), "{corta}");
        assert!(corta.chars().count() <= LARGO_DE_OPCION + 1);
    }

    #[test]
    fn el_termino_sale_de_las_comillas() {
        assert_eq!(entre_comillas("…frente al «pelotón» de…"), Some("pelotón"));
        assert_eq!(entre_comillas("sin comillas"), None);
    }

    #[test]
    fn sin_tres_alternativas_no_hay_reto() {
        assert!(distractores("uno", ["Uno", "dos", "tres"].into_iter()).is_none());
        assert_eq!(
            distractores("uno", ["dos", "Dos", "tres", "cuatro"].into_iter()),
            Some(vec!["dos".into(), "tres".into(), "cuatro".into()])
        );
    }
}
