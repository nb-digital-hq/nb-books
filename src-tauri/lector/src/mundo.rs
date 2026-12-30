//! El mundo del libro: quién sale, dónde y con quién se cruza. Local y sin IA.
//!
//! Es la versión propia de lo que Kindle llama X-Ray: quién era ese personaje que
//! apareció hace doscientas páginas. Vive en el motor de lectura para que el PC y el
//! teléfono digan lo mismo del mismo libro.
//!
//! # Lo que hace
//!
//! 1. **Sin llamar a ningún modelo**, y con la IA apagada funciona igual. Los
//!    candidatos salen del texto: secuencias de palabras con mayúscula que no están
//!    solo a principio de frase, con los conectores de un nombre -"de", "del",
//!    "van"- dentro.
//! 2. **No destripa.** Se mira solo hasta donde se ha leído: un nombre que aún no ha
//!    salido no está, y de uno que sí, no se dice que vuelve a salir. Ver el libro
//!    entero hay que pedirlo.
//! 3. **No se guarda.** El recorrido vive lo que vive el documento abierto. Lo único
//!    que persiste es lo que la persona corrige ([`Ajuste`]), y de eso se ocupa quien
//!    llama.
//!
//! # Lo que no hace, dicho
//!
//! **No clasifica** en personajes, lugares y términos. Distinguir "Macondo" de
//! "Aureliano" sin un modelo sería adivinar, y un índice que adivina mal es peor
//! que una lista que no finge saber. Tampoco une variantes por su cuenta
//! -"Aureliano" y "Aureliano Buendía" salen por separado-: decidir que son la misma
//! persona también es adivinar, y por eso lo decide quien lee.
//!
//! **Cruzarse es salir en el mismo pasaje**, no hablarse ni conocerse. Es lo que el
//! texto prueba, y es lo que se dice.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::NbResult;
use crate::reader::{DocumentProvider, Locator};

/// Cuántas veces tiene que aparecer un nombre para entrar. Con menos, la lista se
/// llena de lo que el libro nombra una vez de pasada.
pub const MINIMO_DE_MENCIONES: u32 = 3;

/// Cuántos nombres como mucho. Cota: los que más aparecen.
pub const MAXIMO_DE_NOMBRES: usize = 200;

/// Entre cuántos de los que más salen se buscan cruces. Más, y el dibujo es una
/// maraña que no enseña nada.
pub const NOMBRES_CON_CRUCES: usize = 24;

/// Cuántos cruces como mucho, los más repetidos.
pub const MAXIMO_DE_CRUCES: usize = 80;

/// En cuántos pasajes tienen que coincidir dos nombres para decir que se cruzan.
const MINIMO_DE_CRUCES: u32 = 2;

/// Cuántos pasajes como mucho se devuelven de una vez.
pub const MAXIMO_DE_PASAJES: usize = 60;

/// En cuántos tramos se parte el libro para dibujar por dónde sale cada nombre.
pub const TRAMOS: usize = 48;

/// A partir de aquí el libro se da por leído y se mira entero.
const LEIDO: f64 = 0.99;

/// El tamaño de los pasajes en que se recorre el texto.
const PASAJE: usize = 900;

/// Cuánto texto se enseña de un pasaje, a cada lado del nombre.
const ALREDEDOR: usize = 110;

/// Un nombre del libro.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct WorldName {
    /// Como aparece escrito la mayoría de las veces.
    pub name: String,
    /// Cuántas veces sale en lo que se ha mirado.
    pub mentions: u32,
    /// Cuántas en cada tramo del libro. Cota: [`TRAMOS`].
    pub strip: Vec<u32>,
    /// Dónde sale por primera vez.
    pub first: Locator,
    /// Los otros nombres que la persona ha unido a este.
    pub merged: Vec<String>,
}

/// Dos nombres que salen en los mismos pasajes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct WorldLink {
    /// Posición en [`BookWorld::names`].
    pub a: u32,
    pub b: u32,
    /// En cuántos pasajes coinciden.
    pub together: u32,
}

/// Lo que se puede contar de un libro sin destripar lo que falta.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct BookWorld {
    /// De los que más salen a los que menos. Cota: [`MAXIMO_DE_NOMBRES`].
    pub names: Vec<WorldName>,
    /// Entre los [`NOMBRES_CON_CRUCES`] primeros. Cota: [`MAXIMO_DE_CRUCES`].
    pub links: Vec<WorldLink>,
    /// Hasta dónde se ha mirado, de 0 a 1. Uno si es el libro entero.
    pub until: f64,
    /// Los nombres que la persona ha quitado, para poder devolverlos.
    pub hidden: Vec<String>,
}

/// Un pasaje donde sale un nombre, o donde salen dos.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct WorldPassage {
    pub locator: Locator,
    /// El texto alrededor del primer nombre, con puntos suspensivos donde se corta.
    pub text: String,
}

/// Lo que la persona corrige de un nombre, que se identifica por su [`clave`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ajuste {
    /// Es la misma persona, o la misma cosa, que el nombre de esta otra clave.
    Unir(String),
    /// No es un nombre, o no interesa.
    Ocultar,
}

/// Las correcciones de un libro, por clave.
pub type Ajustes = HashMap<String, Ajuste>;

/// Lo más lejos que se ha leído, de 0 a 1, tras pasar de `desde` a `hasta`.
///
/// Sube si se ha seguido leyendo: un paso corto hacia delante desde un sitio que ya
/// contaba. Volver atrás no lo baja, y un salto por el índice no es haber leído lo de
/// en medio.
#[must_use]
pub fn avanzar(alcance: f64, desde: f64, hasta: f64) -> f64 {
    /// Lo que puede avanzar de una vez quien lee, como parte del libro.
    const PASO: f64 = 0.05;
    if desde <= alcance + PASO && hasta > alcance && hasta - desde <= PASO {
        hasta
    } else {
        alcance
    }
}

/// Qué se hace con un nombre.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub enum NameChange {
    /// Es el mismo que otro, y se cuentan juntos con el nombre del otro.
    Merge { into: String },
    /// No es un nombre, o no interesa.
    Hide,
    /// Vuelve a ser lo que dice el libro: se separan los que tuviera unidos y, si
    /// estaba oculto o unido, deja de estarlo.
    Reset,
}

/// Aplica una corrección. Falso, y sin tocar nada, si el nombre está vacío o se une
/// a sí mismo.
///
/// Unir a uno que ya estaba unido a otro lleva al último, y los que tuviera unidos
/// van con él: así nunca hay cadenas ni círculos. Aplicarla dos veces es aplicarla
/// una.
pub fn corregir(ajustes: &mut Ajustes, nombre: &str, cambio: &NameChange) -> bool {
    let propia = clave(nombre);
    if propia.trim().is_empty() {
        return false;
    }
    match cambio {
        NameChange::Merge { into } => {
            let pedida = clave(into);
            let otra = match ajustes.get(&pedida) {
                Some(Ajuste::Unir(ultima)) => ultima.clone(),
                _ => pedida,
            };
            if otra.trim().is_empty() || otra == propia {
                return false;
            }
            // Quien recibe a otro deja de estar oculto.
            ajustes.remove(&otra);
            for ajuste in ajustes.values_mut() {
                if matches!(ajuste, Ajuste::Unir(a) if *a == propia) {
                    *ajuste = Ajuste::Unir(otra.clone());
                }
            }
            ajustes.insert(propia, Ajuste::Unir(otra));
        }
        NameChange::Hide => {
            ajustes.insert(propia, Ajuste::Ocultar);
        }
        NameChange::Reset => {
            ajustes.remove(&propia);
            ajustes.retain(|_, a| !matches!(a, Ajuste::Unir(b) if *b == propia));
        }
    }
    true
}

/// Palabras que se escriben con mayúscula sin ser un nombre: al principio de una
/// frase o porque el idioma las pone así. En español, inglés y portugués, que son
/// los de la interfaz.
const COMUNES: &str = concat!(
    // español
    "el la los las un una unos unas y o pero si no sí que qué cuando cuándo como cómo donde ",
    "dónde entonces después antes ya aunque mientras porque pues así yo tú él ella nosotros ",
    "ellos ellas usted ustedes eso esto este esta ese esa aquel aquella en de del al a con por ",
    "para sin sobre tras hasta desde hay era fue es muy más menos todo todos nada nadie también ",
    "tampoco ahora luego aquí allí ni mi su sus le lo se me te nos capítulo señor señora don ",
    "doña ",
    // inglés
    "the an and or but if when then i he she it we they you his her its their this that these ",
    "those in on at of to for with from by as is was not there what who how why where my our ",
    "your chapter mr mrs miss ",
    // portugués
    "os as um uma e mas se quando então eu ele ela nós eles elas você isso isto esse essa em do ",
    "da dos das no na nos nas com para não sim ",
);

/// Lo que puede ir dentro de un nombre sin mayúscula: "Gabriel García de la Vega".
const CONECTORES: &[&str] = &[
    "de", "del", "la", "las", "los", "y", "e", "da", "das", "do", "dos", "van", "von", "der",
    "den", "di", "du", "of", "the",
];

/// Una palabra del texto, con si empieza por mayúscula y si va a principio de frase.
struct Palabra<'a> {
    texto: &'a str,
    mayuscula: bool,
    inicial: bool,
}

fn palabras(texto: &str) -> Vec<Palabra<'_>> {
    let mut salida = Vec::new();
    let mut inicial = true;
    let mut inicio: Option<usize> = None;
    for (i, c) in texto.char_indices() {
        if c.is_alphanumeric() || (inicio.is_some() && matches!(c, '\'' | '’' | '-')) {
            inicio.get_or_insert(i);
            continue;
        }
        if let Some(desde) = inicio.take() {
            let texto_palabra = &texto[desde..i];
            salida.push(Palabra {
                texto: texto_palabra,
                mayuscula: texto_palabra.chars().next().is_some_and(char::is_uppercase),
                inicial,
            });
            inicial = false;
        }
        // Lo que acaba una frase -o abre un diálogo- hace que la palabra que sigue
        // lleve mayúscula por norma y no por ser un nombre.
        if matches!(
            c,
            '.' | '!' | '?' | '¿' | '¡' | '«' | '"' | '“' | '—' | ':' | '\n'
        ) {
            inicial = true;
        }
    }
    if let Some(desde) = inicio {
        let texto_palabra = &texto[desde..];
        salida.push(Palabra {
            texto: texto_palabra,
            mayuscula: texto_palabra.chars().next().is_some_and(char::is_uppercase),
            inicial,
        });
    }
    salida
}

fn es_comun(palabra: &str) -> bool {
    static CONJUNTO: std::sync::OnceLock<std::collections::HashSet<&'static str>> =
        std::sync::OnceLock::new();
    CONJUNTO
        .get_or_init(|| COMUNES.split_whitespace().collect())
        .contains(palabra.to_lowercase().as_str())
}

/// Los nombres que aparecen en un trozo de texto: cada uno con si fue solo a
/// principio de frase, que es cuando la mayúscula no prueba nada.
fn nombres_en(texto: &str) -> Vec<(String, bool)> {
    let lista = palabras(texto);
    let mut salida = Vec::new();
    let mut i = 0;
    while i < lista.len() {
        let primera = &lista[i];
        if !primera.mayuscula || es_comun(primera.texto) || primera.texto.chars().count() < 2 {
            i += 1;
            continue;
        }
        // Se alarga mientras sigan mayúsculas, dejando pasar los conectores de un
        // nombre solo si detrás vuelve a haber una mayúscula.
        let mut fin = i + 1;
        let mut j = i + 1;
        while j < lista.len() {
            let palabra = &lista[j];
            if palabra.inicial {
                break;
            }
            if palabra.mayuscula && !es_comun(palabra.texto) {
                fin = j + 1;
                j += 1;
            } else if CONECTORES.contains(&palabra.texto.to_lowercase().as_str()) {
                j += 1;
            } else {
                break;
            }
        }
        let nombre = lista[i..fin]
            .iter()
            .map(|p| p.texto)
            .collect::<Vec<_>>()
            .join(" ");
        salida.push((nombre, primera.inicial && fin == i + 1));
        i = fin;
    }
    salida
}

/// La forma normalizada con la que se agrupa un nombre: sin tildes y en
/// minúsculas, como lo hace el índice de búsqueda.
#[must_use]
pub fn clave(nombre: &str) -> String {
    nombre
        .chars()
        .flat_map(char::to_lowercase)
        .map(sin_tilde)
        .collect()
}

fn sin_tilde(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        otro => otro,
    }
}

/// Lo que se sabe de un nombre tras recorrer el libro entero.
#[derive(Debug, Default)]
struct Rastro {
    /// Pasaje, cuántas veces sale en él y cuántas de ellas en medio de una frase.
    sitios: Vec<(usize, u32, u32)>,
    formas: BTreeMap<String, u32>,
}

/// El libro recorrido una vez. De aquí sale [`BookWorld`] para cualquier punto de
/// lectura sin volver a leerlo.
#[derive(Debug)]
pub struct Recorrido {
    /// Dónde empieza cada pasaje, y su progresión en el libro.
    pasajes: Vec<(Locator, f64)>,
    rastros: BTreeMap<String, Rastro>,
}

/// Un nombre con sus uniones ya aplicadas y solo lo que se puede mirar.
struct Reunido<'a> {
    clave: &'a str,
    menciones: u32,
    en_medio: u32,
    /// Pasajes en orden, sin repetir, con sus menciones.
    sitios: BTreeMap<usize, u32>,
    formas: &'a BTreeMap<String, u32>,
    unidos: Vec<String>,
}

fn forma_habitual(formas: &BTreeMap<String, u32>) -> String {
    formas
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(forma, _)| forma.clone())
        .unwrap_or_default()
}

/// A qué clave va a parar una, siguiendo las uniones. Nada si acaba en una oculta.
fn destino<'a>(clave: &'a str, ajustes: &'a Ajustes) -> Option<&'a str> {
    let mut actual = clave;
    // Con más vueltas que ajustes hay un círculo: se queda donde está.
    for _ in 0..=ajustes.len() {
        match ajustes.get(actual) {
            None => return Some(actual),
            Some(Ajuste::Ocultar) => return None,
            Some(Ajuste::Unir(otra)) => actual = otra,
        }
    }
    Some(clave)
}

impl Recorrido {
    /// Recorre un documento.
    ///
    /// # Errors
    ///
    /// [`crate::error::NbError::FormatUnsupported`] si no tiene texto: un cómic o un
    /// escaneado sin capa de texto no tienen nombres que contar.
    pub fn de(documento: &dyn DocumentProvider) -> NbResult<Self> {
        let trozos = documento.text_chunks(PASAJE)?;
        let total = trozos.len().max(1);
        let mut rastros: BTreeMap<String, Rastro> = BTreeMap::new();
        let mut pasajes = Vec::with_capacity(trozos.len());
        for (indice, (locator, texto)) in trozos.into_iter().enumerate() {
            for (nombre, solo_inicial) in nombres_en(&texto) {
                let rastro = rastros.entry(clave(&nombre)).or_default();
                let en_medio = u32::from(!solo_inicial);
                match rastro.sitios.last_mut() {
                    Some((ultimo, veces, medio)) if *ultimo == indice => {
                        *veces += 1;
                        *medio += en_medio;
                    }
                    _ => rastro.sitios.push((indice, 1, en_medio)),
                }
                *rastro.formas.entry(nombre).or_default() += 1;
            }
            #[allow(clippy::cast_precision_loss)]
            let progresion = locator
                .locations
                .total_progression
                .unwrap_or(indice as f64 / total as f64);
            pasajes.push((locator, progresion));
        }
        // Lo que ni en el libro entero llega al mínimo no llega en ninguna parte,
        // salvo unido a otro: se guarda igual, que son unas decenas de bytes.
        Ok(Self { pasajes, rastros })
    }

    /// Cuántos pasajes se pueden mirar. Uno se mira cuando **se ha pasado entero**:
    /// el que se está leyendo todavía puede traer a alguien.
    fn visibles(&self, hasta: Option<f64>) -> usize {
        match hasta {
            Some(h) if h < LEIDO => self
                .pasajes
                .iter()
                .skip(1)
                .take_while(|(_, empieza)| *empieza <= h)
                .count(),
            _ => self.pasajes.len(),
        }
    }

    fn reunir<'a>(&'a self, visibles: usize, ajustes: &'a Ajustes) -> Vec<Reunido<'a>> {
        let mut reunidos: BTreeMap<&str, Reunido<'a>> = BTreeMap::new();
        for (propia, rastro) in &self.rastros {
            let Some(clave) = destino(propia, ajustes) else {
                continue;
            };
            let Some(principal) = self.rastros.get(clave) else {
                continue;
            };
            let vistos = rastro.sitios.iter().filter(|(i, ..)| *i < visibles);
            let reunido = reunidos.entry(clave).or_insert_with(|| Reunido {
                clave,
                menciones: 0,
                en_medio: 0,
                sitios: BTreeMap::new(),
                formas: &principal.formas,
                unidos: Vec::new(),
            });
            let mut sale = false;
            for (indice, veces, medio) in vistos {
                sale = true;
                reunido.menciones += veces;
                reunido.en_medio += medio;
                *reunido.sitios.entry(*indice).or_default() += veces;
            }
            // Uno unido que aún no ha salido tampoco se nombra.
            if sale && propia != clave {
                reunido.unidos.push(forma_habitual(&rastro.formas));
            }
        }
        let mut elegidos: Vec<Reunido<'a>> = reunidos
            .into_values()
            // Un nombre que solo aparece a principio de frase no prueba nada: es la
            // mayúscula de la norma, no la del nombre.
            .filter(|r| r.menciones >= MINIMO_DE_MENCIONES && r.en_medio > 0)
            .collect();
        elegidos.sort_by(|a, b| {
            b.menciones
                .cmp(&a.menciones)
                .then_with(|| a.clave.cmp(b.clave))
        });
        elegidos.truncate(MAXIMO_DE_NOMBRES);
        elegidos
    }

    /// Lo que se puede contar habiendo leído hasta `hasta`, o del libro entero si es
    /// nulo.
    #[must_use]
    pub fn mundo(&self, hasta: Option<f64>, ajustes: &Ajustes) -> BookWorld {
        let visibles = self.visibles(hasta);
        let reunidos = self.reunir(visibles, ajustes);

        let mut links = Vec::new();
        let principales = &reunidos[..reunidos.len().min(NOMBRES_CON_CRUCES)];
        for (i, a) in principales.iter().enumerate() {
            for (j, b) in principales.iter().enumerate().skip(i + 1) {
                let juntos = a.sitios.keys().filter(|s| b.sitios.contains_key(s)).count();
                let together = u32::try_from(juntos).unwrap_or(u32::MAX);
                if together >= MINIMO_DE_CRUCES {
                    links.push(WorldLink {
                        a: u32::try_from(i).unwrap_or(u32::MAX),
                        b: u32::try_from(j).unwrap_or(u32::MAX),
                        together,
                    });
                }
            }
        }
        links.sort_by_key(|l| (std::cmp::Reverse(l.together), l.a, l.b));
        links.truncate(MAXIMO_DE_CRUCES);

        let names = reunidos
            .iter()
            .filter_map(|r| {
                let mut strip = vec![0_u32; TRAMOS];
                for (indice, veces) in &r.sitios {
                    let progresion = self.pasajes.get(*indice)?.1;
                    if let Some(tramo) = strip.get_mut(tramo_de(progresion)) {
                        *tramo += veces;
                    }
                }
                let (primero, _) = r.sitios.first_key_value()?;
                Some(WorldName {
                    name: forma_habitual(r.formas),
                    mentions: r.menciones,
                    strip,
                    first: self.pasajes.get(*primero)?.0.clone(),
                    merged: r.unidos.clone(),
                })
            })
            .collect();

        let mut hidden: Vec<String> = ajustes
            .iter()
            .filter(|(_, a)| **a == Ajuste::Ocultar)
            .filter_map(|(clave, _)| self.rastros.get(clave))
            // Un oculto que aún no ha salido en lo leído tampoco se dice.
            .filter(|r| r.sitios.first().is_some_and(|(i, ..)| *i < visibles))
            .map(|r| forma_habitual(&r.formas))
            .collect();
        hidden.sort();

        BookWorld {
            names,
            links,
            until: hasta.filter(|h| *h < LEIDO).map_or(1.0, |h| h.max(0.0)),
            hidden,
        }
    }

    /// Los pasajes donde sale `nombre`, o donde coincide con `otro`, en el orden del
    /// libro.
    ///
    /// # Errors
    ///
    /// Los de [`Self::de`].
    pub fn pasajes(
        &self,
        documento: &dyn DocumentProvider,
        nombre: &str,
        otro: Option<&str>,
        hasta: Option<f64>,
        ajustes: &Ajustes,
    ) -> NbResult<Vec<WorldPassage>> {
        let visibles = self.visibles(hasta);
        let reunidos = self.reunir(visibles, ajustes);
        let buscar = |n: &str| {
            let propia = clave(n);
            reunidos.iter().find(|r| r.clave == propia)
        };
        let Some(principal) = buscar(nombre) else {
            return Ok(Vec::new());
        };
        let segundo = match otro.map(buscar) {
            None => None,
            Some(None) => return Ok(Vec::new()),
            Some(Some(r)) => Some(r),
        };
        let indices: Vec<usize> = principal
            .sitios
            .keys()
            .filter(|i| segundo.is_none_or(|s| s.sitios.contains_key(i)))
            .take(MAXIMO_DE_PASAJES)
            .copied()
            .collect();
        if indices.is_empty() {
            return Ok(Vec::new());
        }
        // El texto no se guarda con el recorrido: se vuelve a pedir, que el documento
        // ya lo tiene.
        let trozos = documento.text_chunks(PASAJE)?;
        Ok(indices
            .into_iter()
            .filter_map(|i| {
                let (locator, texto) = trozos.get(i)?;
                let formas = std::iter::once(principal.clave)
                    .chain(
                        self.rastros
                            .keys()
                            .map(String::as_str)
                            .filter(|k| destino(k, ajustes) == Some(principal.clave)),
                    )
                    .collect::<Vec<_>>();
                Some(WorldPassage {
                    locator: locator.clone(),
                    text: alrededor(texto, &formas),
                })
            })
            .collect())
    }
}

fn tramo_de(progresion: f64) -> usize {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let tramo = (progresion.clamp(0.0, 1.0) * TRAMOS as f64) as usize;
    tramo.min(TRAMOS - 1)
}

/// El trozo de un pasaje que rodea al primer nombre, cortado entre palabras.
fn alrededor(texto: &str, claves: &[&str]) -> String {
    let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    let caracteres: Vec<char> = limpio.chars().collect();
    // La clave conserva el número de caracteres salvo en las pocas letras que al
    // pasar a minúsculas son dos: ahí el recorte se desplaza, y no pasa nada más.
    let plano: Vec<char> = clave(&limpio).chars().collect();
    let sitio = claves
        .iter()
        .filter_map(|c| {
            let buscado: Vec<char> = c.chars().collect();
            plano
                .windows(buscado.len().max(1))
                .position(|v| v == buscado.as_slice())
                .map(|desde| (desde, desde + buscado.len()))
        })
        .min()
        .unwrap_or((0, 0));
    let mut desde = sitio.0.saturating_sub(ALREDEDOR).min(caracteres.len());
    let mut hasta = (sitio.1 + ALREDEDOR).min(caracteres.len());
    while desde > 0 && desde < sitio.0 && caracteres[desde - 1] != ' ' {
        desde += 1;
    }
    while hasta < caracteres.len() && hasta > sitio.1 && caracteres[hasta] != ' ' {
        hasta -= 1;
    }
    let trozo: String = caracteres.get(desde..hasta).unwrap_or(&[]).iter().collect();
    format!(
        "{}{}{}",
        if desde > 0 { "…" } else { "" },
        trozo.trim(),
        if hasta < caracteres.len() { "…" } else { "" }
    )
}

#[cfg(test)]
mod pruebas {
    use super::{alrededor, clave, destino, nombres_en, Ajuste, Ajustes};

    #[test]
    fn un_nombre_compuesto_con_sus_conectores_es_uno_solo() {
        let nombres: Vec<String> =
            nombres_en("Y entonces llegó José Arcadio Buendía con Úrsula de la Vega a Macondo.")
                .into_iter()
                .map(|(n, _)| n)
                .collect();
        assert_eq!(
            nombres,
            vec!["José Arcadio Buendía", "Úrsula de la Vega", "Macondo"]
        );
    }

    #[test]
    fn la_mayuscula_de_principio_de_frase_no_hace_un_nombre() {
        let nombres = nombres_en("Pero nadie vino. Entonces Melquíades habló. Mañana llovió.");
        // "Pero" y "Entonces" son comunes; "Mañana" va a principio de frase y queda
        // marcada como tal, "Melquíades" no.
        assert_eq!(
            nombres,
            vec![
                ("Melquíades".to_owned(), false),
                ("Mañana".to_owned(), true)
            ]
        );
    }

    #[test]
    fn un_conector_al_final_no_se_queda_dentro_del_nombre() {
        let nombres: Vec<String> = nombres_en("El coronel Aureliano de nuevo.")
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(nombres, vec!["Aureliano"]);
    }

    #[test]
    fn la_clave_agrupa_sin_tildes_ni_mayusculas() {
        assert_eq!(clave("Buendía"), clave("BUENDIA"));
    }

    #[test]
    fn las_uniones_se_siguen_y_un_circulo_no_cuelga() {
        let ajustes: Ajustes = [
            ("aure".to_owned(), Ajuste::Unir("aureliano".to_owned())),
            (
                "aureliano".to_owned(),
                Ajuste::Unir("aureliano buendia".to_owned()),
            ),
            ("a".to_owned(), Ajuste::Unir("b".to_owned())),
            ("b".to_owned(), Ajuste::Unir("a".to_owned())),
            ("fin".to_owned(), Ajuste::Ocultar),
        ]
        .into();
        assert_eq!(destino("aure", &ajustes), Some("aureliano buendia"));
        assert_eq!(destino("a", &ajustes), Some("a"));
        assert_eq!(destino("fin", &ajustes), None);
        assert_eq!(destino("otro", &ajustes), Some("otro"));
    }

    #[test]
    fn el_recorte_rodea_al_nombre_sin_partir_palabras() {
        let relleno = "palabra ".repeat(40);
        let texto = format!("{relleno}y entonces Úrsula cerró la puerta {relleno}");
        let recorte = alrededor(&texto, &["ursula"]);
        assert!(recorte.contains("Úrsula cerró"), "{recorte}");
        assert!(recorte.starts_with("…palabra "), "{recorte}");
        assert!(recorte.ends_with("palabra…"), "{recorte}");
        assert_eq!(alrededor("Úrsula vino.", &["ursula"]), "Úrsula vino.");
    }
}
