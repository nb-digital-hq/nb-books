//! De texto a fonemas para las voces de los locutores.
//!
//! Es el mismo conversor que usan los locutores de NB Sound. Aquí convive con el de
//! [`crate::voice::fonemas`], que escribe para Kokoro: son otros símbolos y otras
//! convenciones, y juntarlos cambiaría lo que ya se midió en los dos.
//!
//! Las voces se entrenaron con fonemas en el alfabeto fonético
//! internacional, con las convenciones de eSpeak NG. eSpeak NG es GPL y no
//! puede entrar en un proyecto Apache 2.0, así que la conversión es propia:
//!
//! * **Español y portugués** tienen una ortografía casi fonética: reglas de
//!   letras en contexto, silabeo, acento (tilde o regla general) y alófonos
//!   (β, ð, ɣ entre vocales en español; vocales nasales, «t/d» africadas y
//!   vocales finales reducidas en portugués de Brasil).
//! * **Inglés** no se deja escribir por reglas: se busca en el diccionario de
//!   pronunciación de CMU (BSD), que viaja con cada voz inglesa, y lo que no está
//!   se aproxima con reglas de letras.
//! * **Un nombre inglés en una frase española o portuguesa** se dice con los sonidos
//!   del idioma de la voz ([`super::extranjero`]).
//!
//! Lo propio de un libro —abreviaturas, números romanos, iniciales, guiones de corte—
//! se resuelve antes, en [`super::libro`].

use std::collections::HashMap;

use super::{extranjero, ritmo};

/// El idioma y la variante de una voz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialecto {
    /// Español con distinción (θ) y «ll» lateral.
    EsEspana,
    /// Español con seseo y yeísmo.
    EsAmerica,
    PtBrasil,
    PtPortugal,
    EnEeuu,
    /// Voces de EE. UU. entrenadas con la escritura «en» genérica de eSpeak NG: nunca
    /// vieron «æ», «ɚ» ni «oʊ», y con ellas «answered» se oye «insted». Lo dice la ficha
    /// de cada voz (`espeak.voice`).
    EnGenerico,
    EnReinoUnido,
}

impl Dialecto {
    #[must_use]
    pub fn idioma(self) -> &'static str {
        match self {
            Self::EsEspana | Self::EsAmerica => "es",
            Self::PtBrasil | Self::PtPortugal => "pt",
            Self::EnEeuu | Self::EnGenerico | Self::EnReinoUnido => "en",
        }
    }
}

/// Signos que pasan tal cual: las voces los conocen y marcan las pausas.
const PUNTUACION: [char; 6] = [',', '.', '?', '!', ';', ':'];

/// Separa en palabras y signos, en minúsculas.
fn piezas(texto: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut actual = String::new();
    for c in texto.chars() {
        if c.is_alphabetic() || c == '\'' {
            actual.extend(c.to_lowercase());
        } else {
            if !actual.is_empty() {
                v.push(std::mem::take(&mut actual));
            }
            if PUNTUACION.contains(&c) {
                v.push(c.to_string());
            } else if c == '¿' || c == '¡' || c == '—' || c == '-' {
                // Se ignoran: la entonación la marca el signo final.
            }
        }
    }
    if !actual.is_empty() {
        v.push(actual);
    }
    v
}

/// Qué piezas empiezan por mayúscula, en el mismo orden que [`piezas`].
fn mayusculas(texto: &str) -> Vec<bool> {
    let mut v = Vec::new();
    let mut dentro = false;
    for c in texto.chars() {
        let letra = c.is_alphabetic() || c == '\'';
        if letra && !dentro {
            v.push(c.is_uppercase());
        } else if PUNTUACION.contains(&c) {
            v.push(false);
        }
        dentro = letra;
    }
    v
}

/// Convierte un texto (ya con los números en letra) en la cadena de fonemas que
/// espera la voz.
#[must_use]
pub fn fonemas(texto: &str, dialecto: Dialecto, dic: Option<&Diccionario>) -> String {
    // El final de la palabra anterior, para los alófonos que cruzan palabras.
    let mut previo = Previo::Pausa;
    let piezas = piezas(texto);
    let idioma = dialecto.idioma();
    let inglesas = if idioma == "en" {
        vec![false; piezas.len()]
    } else {
        extranjero::cuales(&piezas, &mayusculas(texto), idioma)
    };
    let mut frase: Vec<ritmo::Pieza> = Vec::with_capacity(piezas.len());
    for (p, inglesa) in piezas.into_iter().zip(inglesas) {
        if p.chars().all(|c| PUNTUACION.contains(&c)) {
            frase.push(ritmo::Pieza {
                fonemas: p.clone(),
                palabra: p,
                signo: true,
            });
            previo = Previo::Pausa;
            continue;
        }
        let dicha = inglesa.then(|| extranjero::decir(&p, dialecto));
        let p = match dicha {
            Some(None) => extranjero::a_la_nuestra(&p, idioma),
            _ => p,
        };
        let f = match dialecto {
            _ if matches!(dicha, Some(Some(_))) => dicha.flatten().unwrap_or_default(),
            Dialecto::EsEspana | Dialecto::EsAmerica => espanol(&p, dialecto, previo),
            Dialecto::PtBrasil | Dialecto::PtPortugal => portugues(&p, dialecto),
            Dialecto::EnEeuu | Dialecto::EnGenerico | Dialecto::EnReinoUnido => {
                ingles(&p, dic, dialecto)
            }
        };
        previo = Previo::de(&f);
        frase.push(ritmo::Pieza {
            palabra: p,
            fonemas: f,
            signo: false,
        });
    }
    ritmo::aplicar(&mut frase, dialecto);

    let mut salida = String::new();
    for pieza in &frase {
        // El signo, pegado a la palabra, como lo escribe eSpeak NG (y como se entrenaron
        // las voces): «ˈola, amˈiɣos.». Un espacio delante era una pausa de más.
        if pieza.signo {
            salida.truncate(salida.trim_end().len());
        }
        salida.push_str(&pieza.fonemas);
        salida.push(' ');
    }
    // Las vocales nasales y demás, descompuestas: la voz conoce «ɐ» y la tilde
    // combinante, no «õ» precompuesta (eSpeak NG escribe la forma NFD).
    use unicode_normalization::UnicodeNormalization;
    salida.trim_end().nfd().collect()
}

/// Cómo acaba la palabra anterior: decide si «b, d, g» del principio de la
/// siguiente suenan oclusivas o aproximantes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Previo {
    /// Principio de frase o tras un signo.
    Pausa,
    /// Tras «m, n, ɲ, ŋ»: oclusiva.
    Nasal,
    /// Tras «l»: la «d» sigue oclusiva; «b» y «g» no.
    Lateral,
    /// Tras vocal u otra consonante: aproximante.
    Otro,
}

impl Previo {
    fn de(f: &str) -> Self {
        match f.chars().last() {
            None => Self::Pausa,
            Some('m' | 'n' | 'ɲ' | 'ŋ') => Self::Nasal,
            Some('l') => Self::Lateral,
            Some(_) => Self::Otro,
        }
    }
}

// --- Español ------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct Fono {
    s: String,
    vocal: bool,
    /// Vocal con tilde.
    tilde: bool,
}

fn f(s: &str) -> Fono {
    Fono {
        s: s.into(),
        vocal: false,
        tilde: false,
    }
}

fn v(s: &str, tilde: bool) -> Fono {
    Fono {
        s: s.into(),
        vocal: true,
        tilde,
    }
}

fn es_vocal_letra(c: char) -> bool {
    "aeiouáéíóúü".contains(c)
}

fn espanol(palabra: &str, dialecto: Dialecto, previo: Previo) -> String {
    if palabra == "muy" {
        return "mˈuj".into();
    }
    // Los adverbios en «-mente» llevan dos acentos: el del adjetivo y el suyo.
    if let Some(adjetivo) = adjetivo_de(palabra) {
        return format!("{}mˈente", espanol(adjetivo, dialecto, previo));
    }
    let cs: Vec<char> = palabra.chars().filter(|c| *c != '\'').collect();
    let seseo = dialecto == Dialecto::EsAmerica;
    let mut fs: Vec<Fono> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let sig = cs.get(i + 1).copied();
        let sig2 = cs.get(i + 2).copied();
        let ante_ei = |x: Option<char>| matches!(x, Some('e' | 'i' | 'é' | 'í'));
        match c {
            'a' | 'á' => fs.push(v("a", c == 'á')),
            'e' | 'é' => fs.push(v("e", c == 'é')),
            'i' | 'í' => fs.push(v("i", c == 'í')),
            'o' | 'ó' => fs.push(v("o", c == 'ó')),
            'u' | 'ú' | 'ü' => fs.push(v("u", c == 'ú')),
            'c' if sig == Some('h') => {
                fs.push(f("tʃ"));
                i += 1;
            }
            'c' if ante_ei(sig) => fs.push(f(if seseo { "s" } else { "θ" })),
            'c' => fs.push(f("k")),
            'z' => fs.push(f(if seseo { "s" } else { "θ" })),
            'q' => {
                fs.push(f("k"));
                if sig == Some('u') {
                    i += 1;
                }
            }
            // «ɡ» de IPA (U+0261): la «g» ASCII está en la tabla pero la voz no
            // la aprendió (eSpeak NG nunca la escribe) y sonaba rota.
            'g' if sig == Some('u') && ante_ei(sig2) => {
                fs.push(f("ɡ"));
                i += 1;
            }
            'g' if ante_ei(sig) => fs.push(f("x")),
            'g' => fs.push(f("ɡ")),
            'j' => fs.push(f("x")),
            'l' if sig == Some('l') => {
                fs.push(f(match (seseo, i) {
                    (true, 0) => "ʝ",
                    (true, _) => "jj",
                    (false, _) => "ʎ",
                }));
                i += 1;
            }
            // «escena» con seseo tiene una sola «s».
            's' if seseo && sig == Some('c') && ante_ei(sig2) => {}
            'r' if sig == Some('r') => {
                fs.push(f("r"));
                i += 1;
            }
            'r' => {
                let fuerte = i == 0 || matches!(cs.get(i.wrapping_sub(1)), Some('l' | 'n' | 's'));
                fs.push(f(if fuerte { "r" } else { "ɾ" }));
            }
            'ñ' => fs.push(f("ɲ")),
            'h' => {}
            'v' | 'b' => fs.push(f("b")),
            'w' => fs.push(v("u", false)),
            // «México», «Texas», «Oaxaca»: la x antigua suena «j».
            'x' if X_COMO_JOTA.iter().any(|r| palabra.starts_with(r)) => fs.push(f("x")),
            'x' => {
                fs.push(f("k"));
                fs.push(f("s"));
            }
            'y' => {
                if sig.is_some_and(es_vocal_letra) {
                    fs.push(f("ʝ"));
                } else {
                    fs.push(v("i", false));
                }
            }
            'k' | 'p' | 't' | 'd' | 'f' | 'l' | 'm' | 'n' | 's' => fs.push(f(&c.to_string())),
            _ => {}
        }
        i += 1;
    }
    silabear_y_acentuar(fs, palabra, previo)
}

/// El adjetivo de un adverbio en «-mente». «Aumente» o «implemente» son verbos.
fn adjetivo_de(palabra: &str) -> Option<&str> {
    let adjetivo = palabra.strip_suffix("mente")?;
    let verbo = ["ple", "cre", "cle", "vehe"]
        .iter()
        .any(|v| adjetivo.ends_with(v));
    (adjetivo.chars().count() >= 4 && !verbo && adjetivo.ends_with(['a', 'e', 'l', 'z', 'r', 'n']))
        .then_some(adjetivo)
}

/// Raíces en que la «x» suena como «j».
const X_COMO_JOTA: [&str; 6] = ["méxic", "mexic", "texas", "oaxac", "xavier", "ximena"];

/// Las i y u átonas junto a otra vocal son semivocales (diptongos): «j, w»
/// delante de la vocal («bjˈen», «kwˈando») e «ɪ, ʊ» detrás («ˈaɪɾe», «kˈaʊsa»),
/// como las escribe eSpeak NG.
fn semivocales(fs: &mut [Fono]) {
    for k in 0..fs.len() {
        if !fs[k].vocal || fs[k].tilde || !(fs[k].s == "i" || fs[k].s == "u") {
            continue;
        }
        let antes = k.checked_sub(1).is_some_and(|j| fs[j].vocal);
        let despues = fs.get(k + 1).is_some_and(|x| x.vocal && x.s != fs[k].s);
        if despues {
            fs[k].s = if fs[k].s == "i" { "j" } else { "w" }.into();
            fs[k].vocal = false;
        } else if antes && !fs.get(k + 1).is_some_and(|x| x.vocal) {
            fs[k].s = if fs[k].s == "i" { "ɪ" } else { "ʊ" }.into();
            fs[k].vocal = false;
        }
    }
}

/// Escribe los fonemas con la marca de acento delante de la vocal tónica, como
/// hace eSpeak NG (y como se entrenaron las voces).
///
/// Las sílabas de antes llevan un acento secundario, una sí y una no desde la primera y
/// nunca pegado al principal: «kˌoɾaθˈon», «ˌarepˌentimjˈento».
fn marcar(fs: &[Fono], tonica: Option<usize>, portugues: bool) -> String {
    let mut out = String::new();
    let antes = tonica.map_or(0, |t| fs[..t].iter().filter(|x| x.vocal).count());
    let detras = tonica.map_or(0, |t| fs[t + 1..].iter().filter(|x| x.vocal).count());
    // En portugués también la lleva la única sílaba de antes, si detrás queda otra y no
    // está trabada: «pˌaɾˈɛsy», pero «estˈavæ» y «akˈi».
    let unica = portugues && antes == 1 && detras > 0 && {
        let primera = fs.iter().position(|x| x.vocal).unwrap_or(0);
        !(fs.get(primera + 1)
            .is_some_and(|x| matches!(x.s.as_str(), "s" | "ʃ"))
            && fs.get(primera + 2).is_some_and(|x| !x.vocal))
    };
    let mut silaba = 0;
    for (k, x) in fs.iter().enumerate() {
        if Some(k) == tonica {
            out.push('ˈ');
        } else if x.vocal {
            if (silaba == 0 && unica) || (silaba % 2 == 0 && silaba + 2 <= antes) {
                out.push('ˌ');
            }
            silaba += 1;
        }
        out.push_str(&x.s);
    }
    out
}

/// Diptongos, acento y alófonos del español.
fn silabear_y_acentuar(mut fs: Vec<Fono>, palabra: &str, previo: Previo) -> String {
    semivocales(&mut fs);
    let nucleos: Vec<usize> = (0..fs.len()).filter(|&k| fs[k].vocal).collect();
    // Acento: la tilde manda; si no, llana si acaba en vocal, n o s; si no, aguda.
    let tonica = if let Some(&k) = nucleos.iter().find(|&&k| fs[k].tilde) {
        Some(k)
    } else if nucleos.is_empty() {
        None
    } else {
        let ultima = palabra.chars().last().unwrap_or('a');
        if "aeiouns".contains(ultima) && nucleos.len() > 1 {
            Some(nucleos[nucleos.len() - 2])
        } else {
            nucleos.last().copied()
        }
    };
    // «b, d, g» son oclusivas tras pausa y nasal (y la «d» tras «l»); en lo
    // demás, aproximantes «β, ð, ɣ» (también desde la palabra anterior).
    for k in 0..fs.len() {
        let antes = if k == 0 {
            previo
        } else {
            Previo::de(&fs[k - 1].s)
        };
        let nuevo = match (fs[k].s.as_str(), antes) {
            (_, Previo::Pausa | Previo::Nasal) => None,
            ("d", Previo::Lateral) => None,
            ("b", _) => Some("β"),
            ("d", _) => Some("ð"),
            ("ɡ", _) => Some("ɣ"),
            _ => None,
        };
        if let Some(x) = nuevo {
            fs[k].s = x.into();
        }
    }
    // La «e» tónica trabada por nasal se abre: «ðˈɛntɾo».
    if let Some(t) = tonica {
        let trabada = fs.get(t + 1).is_some_and(|x| x.s == "n")
            && fs
                .get(t + 2)
                .is_some_and(|x| !x.vocal && x.s != "j" && x.s != "w");
        if fs[t].s == "e" && trabada {
            fs[t].s = "ɛ".into();
        }
    }
    // «n» ante velar sonora o fricativa: «ŋ» («tˈɛŋɡo», «ˈaŋxel»); ante «b, p, m»: «m».
    for k in 0..fs.len().saturating_sub(1) {
        if fs[k].s == "n" {
            match fs[k + 1].s.as_str() {
                "ɡ" | "x" => fs[k].s = "ŋ".into(),
                "b" | "p" | "m" => fs[k].s = "m".into(),
                _ => {}
            }
        }
    }
    marcar(&fs, tonica, false)
}

// --- Portugués ------------------------------------------------------------------

fn portugues(palabra: &str, dialecto: Dialecto) -> String {
    const VOCALES: &str = "aeiouáéíóúâêôãõ";
    let brasil = dialecto == Dialecto::PtBrasil;
    // «estar», «escola»: en Portugal la «e» de delante no suena.
    if !brasil && palabra != "este" && palabra != "esta" && palabra.chars().count() > 5 {
        if let Some(resto) = palabra.strip_prefix("es") {
            if resto.starts_with(['t', 'c', 'p']) {
                return format!("ʃ{}", portugues(resto, dialecto));
            }
        }
    }
    match palabra {
        // La conjunción suena «i».
        "e" => return "i".into(),
        "lhe" => return if brasil { "ʎˈy" } else { "ʎˈɨ" }.into(),
        "lhes" => return if brasil { "ʎˈys" } else { "ʎˈɨʃ" }.into(),
        "ainda" => {
            return if brasil {
                "ˌaˈiŋdæ"
            } else {
                "ˌɐˈiŋdɐ"
            }
            .into()
        }
        "com" if !brasil => return "kˈom".into(),
        // La nasal que no se escribe.
        "muito" | "muitos" | "muita" | "muitas" => {
            let fin = match (&palabra[4..], brasil) {
                ("o", _) => "ʊ",
                ("os", true) => "ʊs",
                ("os", false) => "ʊʃ",
                ("a", true) => "æ",
                ("a", false) => "ɐ",
                (_, true) => "æs",
                (_, false) => "ɐʃ",
            };
            return format!("mwˈiŋt{fin}");
        }
        _ => {}
    }
    let abierta = acento_abierto(palabra);
    let cs: Vec<char> = palabra.chars().filter(|c| *c != '\'').collect();
    let n = cs.len();
    // Sílaba tónica por letras: tilde, o la regla de las llanas.
    let acento_grafico = cs.iter().position(|c| "áéíóúâêôãõ".contains(*c));
    let llana = {
        let fin: String = cs
            .iter()
            .rev()
            .take(3)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        ["a", "e", "o", "as", "es", "os", "em", "ens", "am"]
            .iter()
            .any(|t| fin.ends_with(t))
    };
    let es_vocal = |x: Option<&char>| x.is_some_and(|c| VOCALES.contains(*c));
    let sonora = |x: Option<&char>| x.is_some_and(|c| "bdgmnlrvzj".contains(*c));
    let mut fs: Vec<Fono> = Vec::new();
    let mut i = 0;
    while i < n {
        let c = cs[i];
        let sig = cs.get(i + 1).copied();
        let sig2 = cs.get(i + 2).copied();
        let ante_ei = |x: Option<char>| matches!(x, Some('e' | 'i' | 'é' | 'í' | 'ê'));
        let vocal_sig = es_vocal(cs.get(i + 1));
        let nasal_coda =
            matches!(sig, Some('m' | 'n')) && !es_vocal(cs.get(i + 2)) && sig2 != Some('h');
        match c {
            // Diptongos nasales como los escribe eSpeak NG: «ɐ̃ʊ̃», «ɐ̃y», «õj».
            'ã' if sig == Some('o') => {
                fs.push(v("ɐ̃", true));
                fs.push(f("ʊ̃"));
                i += 1;
            }
            'ã' if sig == Some('e') => {
                fs.push(v("ɐ̃", true));
                fs.push(f(if brasil { "y" } else { "j" }));
                i += 1;
            }
            'õ' if sig == Some('e') => {
                fs.push(v("õ", true));
                fs.push(f("j"));
                i += 1;
            }
            'ã' => fs.push(v("ɐ̃", true)),
            'õ' => fs.push(v("õ", true)),
            'a' | 'á' | 'â' | 'e' | 'é' | 'ê' | 'i' | 'í' | 'o' | 'ó' | 'ô' | 'u' | 'ú' => {
                let base = match c {
                    'a' | 'á' | 'â' => "a",
                    'e' | 'ê' => "e",
                    'é' => "ɛ",
                    'i' | 'í' => "i",
                    'o' | 'ô' => "o",
                    'ó' => "ɔ",
                    _ => "u",
                };
                let tilde = "áéíóúâêô".contains(c);
                if nasal_coda {
                    // «-am» final es «ɐ̃ʊ̃» («falam»).
                    if base == "a" && i + 2 == n && sig == Some('m') {
                        fs.push(v("ɐ̃", tilde));
                        fs.push(f("ʊ̃"));
                        i += 2;
                        continue;
                    }
                    let (vocal, deslizada) = match base {
                        "a" => ("ɐ̃", None),
                        "e" | "ɛ" => ("e", Some("ɪ")),
                        "i" => ("i", None),
                        "o" | "ɔ" => ("o", None),
                        _ => ("ũ", None),
                    };
                    fs.push(v(vocal, tilde));
                    if let Some(d) = deslizada {
                        fs.push(f(d));
                    }
                    // La nasal de cierre: «m» ante «p, b»; si no, «ŋ».
                    fs.push(f(if matches!(sig2, Some('p' | 'b')) {
                        "m"
                    } else {
                        "ŋ"
                    }));
                    i += 2;
                    continue;
                }
                fs.push(v(base, tilde));
            }
            'l' if sig == Some('h') => {
                fs.push(f(if i == 0 || !brasil { "ʎ" } else { "lj" }));
                i += 1;
            }
            'n' if sig == Some('h') => {
                fs.push(f("ɲ"));
                i += 1;
            }
            'c' if sig == Some('h') => {
                fs.push(f("ʃ"));
                i += 1;
            }
            'c' if ante_ei(sig) => fs.push(f("s")),
            'c' => fs.push(f("k")),
            'ç' => fs.push(f("s")),
            'q' => {
                fs.push(f("k"));
                if sig == Some('u') && ante_ei(sig2) {
                    i += 1;
                }
            }
            'g' if sig == Some('u') && ante_ei(sig2) => {
                fs.push(f("ɡ"));
                i += 1;
            }
            'g' if ante_ei(sig) => fs.push(f("ʒ")),
            'g' => fs.push(f("ɡ")),
            'j' => fs.push(f("ʒ")),
            'x' => fs.push(f("ʃ")),
            'h' => {}
            'r' if sig == Some('r') => {
                fs.push(f(if brasil { "x" } else { "ʁ" }));
                i += 1;
            }
            'r' => {
                let inicial = i == 0 || matches!(cs.get(i.wrapping_sub(1)), Some('n' | 'l' | 's'));
                let tras_consonante = i > 0 && !es_vocal(cs.get(i - 1));
                if inicial {
                    fs.push(f(if brasil { "x" } else { "ʁ" }));
                } else if tras_consonante || sig.is_none() {
                    // En grupo («sempre», «obrigado») y al final, como la escribe
                    // eSpeak NG: «r» en Brasil, «ɹ» en Portugal.
                    fs.push(f(if brasil { "r" } else { "ɹ" }));
                } else {
                    fs.push(f("ɾ"));
                    // Una «r» de cierre ante consonante lleva una vocal breve
                    // («pˈɔɾətɐ»).
                    if !vocal_sig {
                        fs.push(f("ə"));
                    }
                }
            }
            's' if sig == Some('s') => {
                fs.push(f("s"));
                i += 1;
            }
            's' => {
                let entre = i > 0 && es_vocal(cs.get(i - 1)) && vocal_sig;
                if entre {
                    fs.push(f("z"));
                } else if !vocal_sig && sonora(cs.get(i + 1)) {
                    fs.push(f(if brasil { "z" } else { "ʒ" }));
                } else if !vocal_sig && !brasil {
                    fs.push(f("ʃ"));
                } else {
                    fs.push(f("s"));
                }
            }
            'z' => fs.push(f(match (sig, brasil) {
                (Some(_), _) => "z",
                (None, true) => "s",
                (None, false) => "ʃ",
            })),
            // Doble en los nombres y en la ortografía antigua: suena una.
            'l' if sig == Some('l') => {}
            'l' => {
                if !vocal_sig && brasil {
                    // La «l» de cierre en Brasil es una «u» breve («brazˈiʊ»).
                    fs.push(f("ʊ"));
                } else {
                    fs.push(f("l"));
                }
            }
            'y' => fs.push(v("i", false)),
            'w' => fs.push(v("u", false)),
            'k' | 'p' | 't' | 'd' | 'b' | 'f' | 'm' | 'n' | 'v' => fs.push(f(&c.to_string())),
            _ => {}
        }
        i += 1;
    }
    // «dia», «rua», «sua»: sin tilde y llana, la i/u ante la vocal final es la
    // tónica (hiato), no una semivocal.
    if acento_grafico.is_none() && llana {
        let vs: Vec<usize> = (0..fs.len()).filter(|&k| fs[k].vocal).collect();
        if let [.., a, b] = vs[..] {
            let tras_vocal = a > 0 && fs[a - 1].vocal;
            if b == a + 1 && !tras_vocal && (fs[a].s == "i" || fs[a].s == "u") {
                fs[a].tilde = true;
            }
        }
    }
    // «fui», «partiu»: en portugués la segunda es la que se apoya.
    for k in 1..fs.len() {
        let par = fs[k - 1].vocal && fs[k].vocal && !fs[k].tilde && !fs[k - 1].tilde;
        let deslizada = match (fs[k - 1].s.as_str(), fs[k].s.as_str()) {
            ("u", "i") => "ɪ",
            ("i", "u") => "ʊ",
            _ => continue,
        };
        if par {
            fs[k] = f(deslizada);
        }
    }
    semivocales(&mut fs);
    // «ou» se escribe «ow» («ˈowtɾʊ»).
    for k in 1..fs.len() {
        if fs[k].s == "ʊ" && fs[k - 1].s == "o" {
            fs[k].s = "w".into();
        }
    }
    // Acento: el gráfico, o el de la regla.
    let nucleos: Vec<usize> = (0..fs.len()).filter(|&k| fs[k].vocal).collect();
    if nucleos.is_empty() {
        return fs.iter().map(|x| x.s.as_str()).collect();
    }
    let tonica_idx = if nucleos.iter().any(|&k| fs[k].tilde) {
        nucleos.iter().position(|&k| fs[k].tilde)
    } else if nucleos.len() == 1 && ritmo::es_atona_pt(palabra) {
        None
    } else if llana && nucleos.len() > 1 {
        Some(nucleos.len() - 2)
    } else {
        Some(nucleos.len() - 1)
    };
    // Reducción de las átonas finales, como eSpeak NG: en Brasil -e «y», -o «ʊ»
    // y -a «æ»; en Portugal -e «ɨ», -o «ʊ» y la «a» átona «ɐ».
    let ultima = *nucleos.last().unwrap_or(&0);
    // Ante «m, n, ɲ» y vocal, la «a» se nasaliza: «kˈɐ̃mæ», «kˌæmˈiɲʊ».
    let ante_nasal = |fs: &[Fono], k: usize| {
        fs.get(k + 1)
            .is_some_and(|x| matches!(x.s.as_str(), "m" | "n" | "ɲ"))
            && fs.get(k + 2).is_some_and(|x| x.vocal)
    };
    for (j, &k) in nucleos.iter().enumerate() {
        if Some(j) == tonica_idx {
            if fs[k].s == "a" && ante_nasal(&fs, k) {
                fs[k].s = "ɐ̃".into();
            } else if fs[k].s == "a"
                && !brasil
                && fs.get(k + 1).is_some_and(|x| x.s == "l")
                && fs.get(k + 2).is_none_or(|x| !x.vocal)
            {
                fs[k].s = "ɑ".into();
            } else if abierta {
                match fs[k].s.as_str() {
                    "e" => fs[k].s = "ɛ".into(),
                    "o" => fs[k].s = "ɔ".into(),
                    _ => {}
                }
            }
            continue;
        }
        let pretonica = tonica_idx.is_some_and(|t| j < t);
        if brasil && pretonica && fs[k].s == "a" && ante_nasal(&fs, k) {
            fs[k].s = "æ".into();
            continue;
        }
        let final_de_palabra = k == ultima
            && fs[k + 1..]
                .iter()
                .all(|x| matches!(x.s.as_str(), "s" | "z" | "ʃ"));
        // Con acento secundario, o apoyada en «ɪ, ʊ», en Portugal no se cierra.
        let apoyada = fs
            .get(k + 1)
            .is_some_and(|x| matches!(x.s.as_str(), "ɪ" | "ʊ" | "w"));
        let secundaria = pretonica && j % 2 == 0;
        let trabada_en_l =
            fs.get(k + 1).is_some_and(|x| x.s == "l") && fs.get(k + 2).is_none_or(|x| !x.vocal);
        let nuevo = match (fs[k].s.as_str(), final_de_palabra, brasil) {
            ("a", _, false) if trabada_en_l => Some("ɑ"),
            ("e" | "o", false, false) if apoyada => None,
            ("e", false, false) if secundaria => None,
            ("e", true, true) => Some("y"),
            ("e", true, false) => Some("ɨ"),
            ("o", true, _) => Some("ʊ"),
            // «a», «da», «na», «as»: sueltas no se reducen.
            ("a", true, true) if nucleos.len() > 1 => Some("æ"),
            ("a", _, false) => Some("ɐ"),
            // En Portugal las átonas se cierran también dentro de la palabra.
            ("o", false, false) => Some("u"),
            ("e", false, false) if k > 0 => Some("ɨ"),
            _ => None,
        };
        if let Some(x) = nuevo {
            fs[k].s = x.into();
        }
    }
    // «t» y «d» ante «i» suenan africadas en Brasil.
    if brasil {
        for k in 0..fs.len().saturating_sub(1) {
            if matches!(fs[k + 1].s.as_str(), "i" | "y" | "ĩ") {
                if fs[k].s == "t" {
                    fs[k].s = "tʃ".into();
                } else if fs[k].s == "d" {
                    fs[k].s = "dʒ".into();
                }
            }
        }
    }
    marcar(&fs, tonica_idx.map(|t| nucleos[t]), true)
}

// --- Inglés -----------------------------------------------------------------------

/// Las terminaciones portuguesas con «e» u «o» tónica abierta. No se escribe y hay que
/// saberlo; estas aciertan casi siempre, y lo que no se sabe se deja cerrado.
const ABIERTAS_PT: [&str; 44] = [
    "esta", "erto", "erta", "essa", "erna", "erno", "eto", "ecto", "esto", "ece", "ebre", "erra",
    "ersa", "eca", "ela", "ervo", "era", "eram", "ero", "eve", "ora", "ola", "osa", "osso", "ossa",
    "ote", "osta", "ota", "orte", "olo", "oro", "orta", "obre", "ode", "orda", "ova", "ogo", "elo",
    "este", "erva", "osos", "olta", "el", "ol",
];
/// Las que acaban igual y la llevan cerrada.
const CERRADAS_PT: [&str; 34] = [
    "besta",
    "teve",
    "esteve",
    "deteve",
    "pela",
    "pelo",
    "esposa",
    "grosso",
    "sobre",
    "alcova",
    "fogo",
    "jogo",
    "preto",
    "estrela",
    "cabelo",
    "este",
    "deste",
    "neste",
    "soneto",
    "folheto",
    "leitora",
    "professora",
    "senhores",
    "gelo",
    "selo",
    "zelo",
    "apelo",
    "desespero",
    "espero",
    "tempero",
    "bolo",
    "lobo",
    "novo",
    "povo",
];
/// Las que la llevan sin seguir la terminación.
const SUELTAS_PT: [&str; 30] = [
    "velho",
    "velha",
    "mulheres",
    "maior",
    "menor",
    "melhor",
    "pior",
    "maiores",
    "menores",
    "melhores",
    "piores",
    "começa",
    "peça",
    "moda",
    "roda",
    "modo",
    "tivesse",
    "pudesse",
    "fizesse",
    "quisesse",
    "estivesse",
    "houvesse",
    "trouxesse",
    "qualquer",
    "sequer",
    "quiser",
    "puder",
    "pede",
    "impede",
    "sete",
];

fn acento_abierto(palabra: &str) -> bool {
    let singular = palabra.strip_suffix('s').unwrap_or(palabra);
    if CERRADAS_PT.contains(&singular) {
        return false;
    }
    SUELTAS_PT.contains(&singular)
        || SUELTAS_PT.contains(&palabra)
        || ABIERTAS_PT
            .iter()
            .any(|t| singular.ends_with(t) || palabra.ends_with(t))
}

/// El diccionario de pronunciación de CMU, ya leído: palabra → fonemas ARPAbet.
#[derive(Debug, Default)]
pub struct Diccionario {
    entradas: HashMap<String, Vec<String>>,
}

impl Diccionario {
    /// Lee el formato de `cmudict.dict` (`palabra F1 F2 …`, con variantes
    /// `palabra(2)` que se ignoran).
    #[must_use]
    pub fn leer(texto: &str) -> Self {
        let mut entradas = HashMap::with_capacity(140_000);
        for linea in texto.lines() {
            let linea = linea.split('#').next().unwrap_or("").trim();
            let mut partes = linea.split_whitespace();
            let Some(palabra) = partes.next() else {
                continue;
            };
            if palabra.contains('(') {
                continue;
            }
            let fonos: Vec<String> = partes.map(str::to_owned).collect();
            if !fonos.is_empty() {
                entradas.entry(palabra.to_lowercase()).or_insert(fonos);
            }
        }
        Self { entradas }
    }

    #[must_use]
    pub fn buscar(&self, palabra: &str) -> Option<&[String]> {
        self.entradas.get(palabra).map(Vec::as_slice)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entradas.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entradas.is_empty()
    }
}

fn arpabet(f: &str) -> (&'static str, Option<char>) {
    let (base, acento) = match f.chars().last() {
        Some(d @ '0'..='2') => (&f[..f.len() - 1], Some(d)),
        _ => (f, None),
    };
    let ipa = match (base, acento) {
        ("AA", _) => "ɑː",
        ("AE", _) => "æ",
        ("AH", Some('0')) => "ə",
        ("AH", _) => "ʌ",
        // «not» y «off» en su sitio: ver también `britanizar`.
        ("AO", _) => "ɔː",
        ("AW", _) => "aʊ",
        ("AY", _) => "aɪ",
        ("EH", _) => "ɛ",
        ("ER", Some('0')) => "ɚ",
        ("ER", _) => "ɜː",
        ("EY", _) => "eɪ",
        ("IH", _) => "ɪ",
        // La «i» final átona («happy») es breve, como la escribe eSpeak NG.
        ("IY", Some('0')) => "i",
        ("IY", _) => "iː",
        ("OW", _) => "oʊ",
        ("OY", _) => "ɔɪ",
        ("UH", _) => "ʊ",
        ("UW", _) => "uː",
        ("B", _) => "b",
        ("CH", _) => "tʃ",
        ("D", _) => "d",
        ("DH", _) => "ð",
        ("F", _) => "f",
        ("G", _) => "ɡ",
        ("HH", _) => "h",
        ("JH", _) => "dʒ",
        ("K", _) => "k",
        ("L", _) => "l",
        ("M", _) => "m",
        ("N", _) => "n",
        ("NG", _) => "ŋ",
        ("P", _) => "p",
        ("R", _) => "ɹ",
        ("S", _) => "s",
        ("SH", _) => "ʃ",
        ("T", _) => "t",
        ("TH", _) => "θ",
        ("V", _) => "v",
        ("W", _) => "w",
        ("Y", _) => "j",
        ("Z", _) => "z",
        ("ZH", _) => "ʒ",
        _ => "",
    };
    let marca = match acento {
        Some('1') => Some('ˈ'),
        Some('2') => Some('ˌ'),
        _ => None,
    };
    (ipa, marca)
}

fn de_arpabet(fonos: &[String]) -> String {
    let mut s = String::new();
    // El acento de la vocal anterior: uno secundario pegado al principal no se oye
    // («nˈoʊbɑːdi», no «nˈoʊbˌɑːdi»).
    let mut anterior = None;
    for (i, x) in fonos.iter().enumerate() {
        let (ipa, marca) = arpabet(x);
        let final_de_palabra = i + 1 == fonos.len();
        let vocal = x.ends_with(['0', '1', '2']);
        let marca = marca.filter(|m| !(*m == 'ˌ' && anterior == Some('ˈ')));
        // «happy», «nobody»: la «i» final sin acento es breve.
        if x == "IY2" && final_de_palabra {
            s.push('i');
            continue;
        }
        let sigue = fonos.get(i + 1).map(String::as_str);
        let sigue_vocal = sigue.is_some_and(|y| y.ends_with(['0', '1', '2']));
        // Las breves de principio y de las terminaciones («about», «-ity», «-ed», «-es»).
        let breve = match (x.as_str(), sigue) {
            ("AH0", _) if i == 0 => Some("ɐ"),
            ("AH0", Some("T")) if fonos.get(i + 2).is_some_and(|y| y == "IY0") => Some("ᵻ"),
            ("IH0", Some("D" | "Z")) if i + 2 == fonos.len() => Some("ᵻ"),
            ("IH0", Some(y)) if i == 0 && y != "N" && y != "M" => Some("ᵻ"),
            ("IH0", Some(_)) if i == 1 && fonos[0] == "R" => Some("ᵻ"),
            _ => None,
        };
        if let Some(b) = breve {
            anterior = None;
            s.push_str(b);
            continue;
        }
        // «little», «better», «city»: entre vocales, si la siguiente no lleva acento, la
        // «t» del inglés de EE. UU. es un toque.
        if x == "T"
            && i > 0
            && (fonos[i - 1].ends_with(['0', '1', '2']) || fonos[i - 1] == "R")
            && fonos.get(i + 1).is_some_and(|y| y.ends_with('0'))
        {
            s.push('ɾ');
            continue;
        }
        if let Some(m) = marca {
            s.push(m);
        }
        if vocal {
            anterior = marca;
        }
        s.push_str(ipa);
        // «strong», «off», «lost»: breve ante fricativa sorda o nasal velar.
        if x.starts_with("AO") && matches!(sigue, Some("F" | "S" | "TH" | "NG")) {
            s.pop();
        }
        // «ignorant», «during»: la «r» se oye entre las dos vocales.
        if x.starts_with("ER") && sigue_vocal {
            s.push('ɹ');
        }
    }
    s
}

/// Reglas de letras para lo que no está en el diccionario (nombres propios de
/// otros idiomas, sobre todo). Acento en la primera sílaba.
fn ingles_por_letras(palabra: &str) -> String {
    const GRUPOS: [(&str, &str); 18] = [
        ("tion", "ʃən"),
        ("igh", "aɪ"),
        ("th", "θ"),
        ("sh", "ʃ"),
        ("ch", "tʃ"),
        ("ph", "f"),
        ("ck", "k"),
        ("ng", "ŋ"),
        ("ee", "iː"),
        ("oo", "uː"),
        ("ea", "iː"),
        ("ai", "eɪ"),
        ("ay", "eɪ"),
        ("ou", "aʊ"),
        ("ow", "oʊ"),
        ("oa", "oʊ"),
        ("qu", "kw"),
        ("wh", "w"),
    ];
    let p = palabra.trim_matches('\'');
    let p = if p.len() > 3 && p.ends_with('e') {
        &p[..p.len() - 1]
    } else {
        p
    };
    let mut out = String::new();
    let mut acentuada = false;
    let mut i = 0;
    let b = p.as_bytes();
    'fuera: while i < b.len() {
        for (g, ipa) in GRUPOS {
            if p[i..].starts_with(g) {
                out.push_str(ipa);
                i += g.len();
                continue 'fuera;
            }
        }
        let c = char::from(b[i]);
        if !acentuada && "aeiouy".contains(c) {
            out.push('ˈ');
            acentuada = true;
        }
        out.push_str(match c {
            'a' => "æ",
            'e' => "ɛ",
            'i' => "ɪ",
            'o' => "ɑː",
            'u' => "ʌ",
            'y' => "i",
            'c' => "k",
            'g' => "ɡ",
            'j' => "dʒ",
            'q' => "k",
            'r' => "ɹ",
            'x' => "ks",
            'b' => "b",
            'd' => "d",
            'f' => "f",
            'h' => "h",
            'k' => "k",
            'l' => "l",
            'm' => "m",
            'n' => "n",
            'p' => "p",
            's' => "s",
            't' => "t",
            'v' => "v",
            'w' => "w",
            'z' => "z",
            _ => "",
        });
        i += 1;
    }
    out
}

fn ingles(palabra: &str, dic: Option<&Diccionario>, dialecto: Dialecto) -> String {
    let limpia: String = palabra
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            x => x,
        })
        .filter(|c| c.is_ascii_alphabetic() || *c == '\'')
        .collect();
    // La ortografía británica («favourite», «colour») se busca también como la
    // estadounidense, que es la del diccionario.
    let encontrada = dic.and_then(|d| {
        d.buscar(&limpia)
            .or_else(|| d.buscar(&limpia.replace("our", "or")))
            .or_else(|| d.buscar(&limpia.replace("ise", "ize")))
    });
    let mut f = match encontrada {
        Some(f) => de_arpabet(f),
        None => ingles_por_letras(&limpia),
    };
    if dialecto == Dialecto::EnGenerico {
        f = britanizar(&f, false);
    } else if dialecto == Dialecto::EnReinoUnido {
        f = britanizar(&f, true);
        // «ask», «bath», «dance»: la «a» larga del sur de Inglaterra.
        if matches!(limpia.as_str(), "pass" | "passed" | "passing")
            || A_LARGA.iter().any(|r| limpia.contains(r))
        {
            f = f.replacen(['æ', 'ɒ'], "ɑː", 1);
        }
    }
    f
}

/// Raíces con «ɑː» en el Reino Unido y «æ» en EE. UU.
const A_LARGA: [&str; 28] = [
    "ask", "bath", "path", "last", "past", "fast", "class", "glass", "grass", "laugh", "half",
    "after", "can't", "dance", "chance", "france", "branch", "answer", "example", "plant",
    "command", "demand", "advan", "master", "castle", "calm", "father", "rather",
];

/// Del inglés de EE. UU. del diccionario al británico de las voces de Reino
/// Unido: «oʊ» es «əʊ», «ɚ» es «ə» y la «ɹ» que no va ante vocal no suena.
///
/// Con `recibida`, la pronunciación recibida de las voces británicas; sin ella, la escritura
/// genérica: sin «ɐ» en «-er», sin «ɪ» en la «-y» y con «a» por «æ».
pub(super) fn britanizar(f: &str, recibida: bool) -> String {
    let mut f = f
        .replace('ᵻ', if recibida { "ɪ" } else { "ᵻ" })
        .replace("oʊ", "əʊ")
        .replace('ɾ', "t")
        .replace("ɑːɹ", "\u{1}")
        .replace("ɑː", "ɒ")
        .replace('\u{1}', "ɑːɹ");
    // «square», «near», «cure»: el diptongo se queda con la «r» que no suena.
    for (r, d) in [("ɛɹ", "eə"), ("ɪɹ", "iə"), ("ʊɹ", "ʊə")] {
        if let Some(antes) = f.strip_suffix(r) {
            f = format!("{antes}{d}");
        }
    }
    // La «ɔ» breve de «off» y «strong» es la de «not».
    let f = f
        .replace("ɔː", "\u{1}")
        .replace('ɔ', "ɒ")
        .replace('\u{1}', "ɔː");
    // La «er» y la «y» finales.
    let mut f = f.replace("ɒɪ", "ɔɪ");
    if recibida && f.ends_with('ɚ') {
        f.truncate(f.len() - 'ɚ'.len_utf8());
        f.push('ɐ');
    }
    let mut f = f.replace('ɚ', "ə");
    if !recibida {
        f = f.replace('æ', "a");
    } else if f.ends_with('i') {
        f.pop();
        f.push('ɪ');
    }
    let cs: Vec<char> = f.chars().collect();
    let mut out = String::new();
    for (k, c) in cs.iter().enumerate() {
        if *c == 'ɹ' {
            let sig = cs[k + 1..].iter().find(|x| !matches!(x, 'ˈ' | 'ˌ' | 'ː'));
            if !sig.is_some_and(|x| "aeiouæɐɑɒɔəɛɜɪʊʌᵻ".contains(*x)) {
                continue;
            }
        }
        out.push(*c);
    }
    out
}

/// Los identificadores que espera la voz, a partir de su tabla de fonemas: `^`
/// al principio, `$` al final y `_` tras cada fonema. Como Piper al entrenar,
/// cada carácter es un fonema («tʃ» son «t» y «ʃ», y «aɪ» son «a» e «ɪ»): la
/// tabla trae también claves de varias letras, pero la voz no las aprendió y
/// sonaban raras. Lo que la voz no conoce se omite.
#[must_use]
pub fn identificadores(fonemas: &str, tabla: &HashMap<String, Vec<i64>>) -> Vec<i64> {
    let relleno = tabla.get("_").and_then(|v| v.first().copied()).unwrap_or(0);
    let mut ids: Vec<i64> = tabla.get("^").cloned().unwrap_or_default();
    ids.push(relleno);
    let mut letra = [0u8; 4];
    for c in fonemas.chars() {
        if let Some(v) = tabla.get(&*c.encode_utf8(&mut letra)) {
            ids.extend_from_slice(v);
            ids.push(relleno);
        }
    }
    ids.extend(tabla.get("$").cloned().unwrap_or_default());
    ids
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn es(p: &str, d: Dialecto) -> String {
        espanol(p, d, Previo::Pausa)
    }

    #[test]
    fn espanol_acentua_y_suaviza_como_las_voces_esperan() {
        assert_eq!(es("casa", Dialecto::EsEspana), "kˈasa");
        assert_eq!(es("canción", Dialecto::EsEspana), "kanθjˈon");
        assert_eq!(es("canción", Dialecto::EsAmerica), "kansjˈon");
        assert_eq!(es("ciudad", Dialecto::EsAmerica), "sjuðˈað");
        // «ɡ» de IPA, nunca la «g» ASCII que la voz no aprendió.
        assert_eq!(es("guitarra", Dialecto::EsEspana), "ɡitˈara");
        assert_eq!(es("lluvia", Dialecto::EsEspana), "ʎˈuβja");
        assert_eq!(es("corazón", Dialecto::EsEspana), "kˌoɾaθˈon");
        assert_eq!(es("fácilmente", Dialecto::EsEspana), "fˈaθilmˈente");
        assert_eq!(es("aumente", Dialecto::EsEspana), "aʊmˈɛnte");
        assert_eq!(es("noche", Dialecto::EsAmerica), "nˈotʃe");
    }

    /// Lo que eSpeak NG escribe para estas palabras (la referencia con que se
    /// entrenaron las voces), sin su acento secundario.
    #[test]
    fn espanol_coincide_con_la_referencia_en_diptongos_nasales_y_aproximantes() {
        for (p, esperado) in [
            ("hoy", "ˈoɪ"),
            ("aire", "ˈaɪɾe"),
            ("causa", "kˈaʊsa"),
            ("cuidado", "kwiðˈaðo"),
            ("algo", "ˈalɣo"),
            ("calle", "kˈaʎe"),
            ("perro", "pˈero"),
            ("honra", "ˈonra"),
            ("enrique", "enrˈike"),
            ("méxico", "mˈexiko"),
            ("examen", "eksˈamen"),
            ("pingüino", "piŋɡwˈino"),
            ("tengo", "tˈɛŋɡo"),
            ("muy", "mˈuj"),
        ] {
            assert_eq!(es(p, Dialecto::EsEspana), esperado, "{p}");
        }
    }

    #[test]
    fn espanol_suaviza_y_asimila_entre_palabras() {
        let f = |t| fonemas(t, Dialecto::EsEspana, None);
        assert_eq!(f("un gato"), "ˈun ɡˈato");
        assert_eq!(f("un beso"), "ˈum bˈeso");
        assert_eq!(f("mi gato"), "mi ɣˈato");
        assert_eq!(f("los días"), "los ðˈias");
        assert_eq!(f("el día"), "el dˈia");
        assert_eq!(f("Gato."), "ɡˈato.");
    }

    #[test]
    fn portugues_de_brasil_nasaliza_y_africa() {
        let p = |t| portugues(t, Dialecto::PtBrasil);
        assert_eq!(p("noite"), "nˈoɪtʃy");
        assert_eq!(p("canção"), "kɐ̃ŋsˈɐ̃ʊ̃");
        assert_eq!(p("música"), "mˈuzikæ");
        assert_eq!(p("tempo"), "tˈeɪmpʊ");
        assert_eq!(p("gente"), "ʒˈeɪŋtʃy");
        assert_eq!(p("bem"), "bˈeɪŋ");
        assert_eq!(p("outro"), "ˈowtrʊ");
        assert_eq!(p("sua"), "sˈuæ");
        assert_eq!(p("e"), "i");
        assert_eq!(p("meio"), "mˈejʊ");
        assert_eq!(p("brasil"), "brazˈiʊ");
        assert_eq!(p("porta"), "pˈɔɾətæ");
        assert_eq!(p("mesmo"), "mˈezmʊ");
        assert!(p("carro").contains('x'));
    }

    #[test]
    fn las_nasales_salen_descompuestas_para_que_la_voz_las_conozca() {
        let f = fonemas("põe", Dialecto::PtBrasil, None);
        assert!(f.contains("o\u{303}"), "{f}");
        assert!(!f.contains('õ'));
    }

    #[test]
    fn ingles_usa_el_diccionario_y_si_no_las_reglas() {
        let d = Diccionario::leer("hello HH AH0 L OW1\nworld W ER1 L D\nhello(2) HH EH0 L OW1\n");
        assert_eq!(d.len(), 2);
        assert_eq!(ingles("hello", Some(&d), Dialecto::EnEeuu), "həlˈoʊ");
        assert_eq!(ingles("hello", Some(&d), Dialecto::EnReinoUnido), "həlˈəʊ");
        assert_eq!(ingles("world", Some(&d), Dialecto::EnEeuu), "wˈɜːld");
        assert!(ingles("zorbix", Some(&d), Dialecto::EnEeuu).contains('ˈ'));
        // En la frase, las gramaticales van sin acento y con su forma débil.
        let d = Diccionario::leer(
            "to T UW1\ngo G OW1\nask AE1 S K\nfor F AO1 R\nnobody N OW1 B AA2 D IY2\nbetter B EH1 T ER0\n",
        );
        let en = |t, x| fonemas(t, x, Some(&d));
        assert_eq!(en("to go for", Dialecto::EnEeuu), "tə ɡˈoʊ fɔːɹ");
        assert_eq!(en("to ask for", Dialecto::EnReinoUnido), "tʊ ˈɑːsk fɔː");
        assert_eq!(en("nobody", Dialecto::EnEeuu), "nˈoʊbɑːdi");
        assert_eq!(en("nobody", Dialecto::EnGenerico), "nˈəʊbɒdi");
        assert_eq!(en("ask better", Dialecto::EnGenerico), "ˈask bˈɛtə");
        assert_eq!(en("better", Dialecto::EnEeuu), "bˈɛɾɚ");
        assert_eq!(en("better", Dialecto::EnReinoUnido), "bˈɛtɐ");
    }

    #[test]
    fn la_puntuacion_pasa_y_las_palabras_se_separan() {
        let f = fonemas("Hola, amigos.", Dialecto::EsEspana, None);
        assert_eq!(f, "ˈola, amˈiɣos.");
    }

    #[test]
    fn los_identificadores_van_caracter_a_caracter() {
        let tabla: HashMap<String, Vec<i64>> = [
            ("_", 0),
            ("^", 1),
            ("$", 2),
            ("t", 10),
            ("ʃ", 11),
            ("tʃ", 12),
            ("a", 13),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), vec![v]))
        .collect();
        // Carácter a carácter, como entrenó Piper: «tʃ» es «t» + «ʃ».
        assert_eq!(
            identificadores("tʃa", &tabla),
            vec![1, 0, 10, 0, 11, 0, 13, 0, 2]
        );
        assert_eq!(identificadores("tXa", &tabla), vec![1, 0, 10, 0, 13, 0, 2]);
    }
}
