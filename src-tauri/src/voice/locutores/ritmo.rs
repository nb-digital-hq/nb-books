//! El ritmo de la frase: qué palabras pierden el acento y cómo se enlazan entre sí.
//!
//! Las voces aprendieron de frases, no de palabras sueltas. En «no lo sabía para nada» no
//! hay cinco acentos: «lo» no lleva y «para» lleva medio; en «os amigos», la «s» suena
//! «z». Dar a cada palabra su acento entero es lo que hace que una voz sintética suene a
//! lista, y lo que hacía que alguna se comiera las frases cortas.
//!
//! Las listas salen de comparar lo que se escribe aquí con lo que escribe eSpeak NG —la
//! referencia con la que se entrenaron las voces— sobre novelas de dominio público en los
//! tres idiomas. Se ejecutó aparte, para comparar; no es parte de la aplicación.

use super::fonemas::Dialecto;

/// Palabras que en la frase llevan medio acento.
const MEDIAS_ES: [&str; 16] = [
    "pero", "como", "para", "cuando", "sobre", "porque", "entre", "aunque", "hasta", "cuanto",
    "desde", "ante", "donde", "mientras", "hacia", "contra",
];
const MEDIAS_PT: [&str; 44] = [
    "não", "era", "para", "uma", "umas", "como", "minha", "minhas", "tinha", "tinham", "podia",
    "até", "você", "está", "estava", "estavam", "eram", "esta", "estas", "este", "esse", "esses",
    "sempre", "nossa", "nossas", "nosso", "nossos", "onde", "tenho", "estou", "fazer", "seria",
    "vamos", "sua", "suas", "desde", "pude", "qualquer", "tive", "nunca", "neste", "posso", "pode",
    "poder",
];
const MEDIAS_EN: [&str; 48] = [
    "not", "but", "him", "on", "them", "me", "so", "which", "make", "how", "before", "should",
    "who", "being", "into", "some", "us", "without", "about", "though", "shall", "any", "up",
    "might", "while", "upon", "between", "sir", "where", "down", "whose", "why", "having",
    "making", "over", "near", "beyond", "together", "already", "besides", "under", "our", "made",
    "off", "onto", "until", "since", "because",
];

/// Palabras que en la frase no llevan ninguno.
const ATONAS_ES: [&str; 35] = [
    "el", "la", "los", "las", "lo", "unos", "de", "del", "al", "a", "en", "y", "e", "o", "u",
    "que", "se", "me", "te", "mi", "tu", "su", "por", "con", "mis", "tus", "sus", "nos", "os",
    "le", "les", "sin", "ni", "si", "quien",
];
const ATONAS_PT: [&str; 53] = [
    "o", "a", "os", "as", "um", "uns", "de", "do", "da", "dos", "das", "no", "na", "nos", "nas",
    "e", "é", "que", "se", "me", "te", "por", "com", "ao", "aos", "eu", "tu", "mas", "ou", "foi",
    "fui", "ser", "são", "sou", "meu", "meus", "seu", "seus", "teu", "teus", "ter", "tem", "vou",
    "vão", "nós", "pelo", "à", "às", "num", "vai", "há", "pra", "seja",
];
const ATONAS_EN: [&str; 63] = [
    "a", "an", "the", "and", "or", "of", "to", "in", "at", "by", "for", "with", "from", "is",
    "are", "was", "were", "be", "am", "it", "its", "this", "that", "i", "you", "he", "she", "we",
    "they", "her", "my", "your", "his", "their", "as", "if", "had", "have", "has", "will", "would",
    "could", "can", "than", "when", "there", "these", "went", "through", "been", "what", "just",
    "those", "it's", "he's", "she's", "that's", "i'm", "i'd", "i'll", "he'd", "you're", "we're",
];

/// Las formas débiles del inglés: cómo se dicen dentro de la frase.
const DEBILES_EN: [(&str, &str); 19] = [
    ("a", "ɐ"),
    ("an", "ɐn"),
    ("and", "ænd"),
    ("of", "ʌv"),
    ("was", "wʌz"),
    ("what", "wʌt"),
    ("than", "ðɐn"),
    ("has", "hɐz"),
    ("had", "hæd"),
    ("from", "fɹʌm"),
    ("been", "bˌɪn"),
    ("into", "ˌɪntʊ"),
    ("your", "jʊɹ"),
    ("because", "bɪkˌʌz"),
    ("just", "dʒʌst"),
    ("or", "ɔːɹ"),
    ("for", "fɔːɹ"),
    ("as", "æz"),
    ("on", "ˌɔn"),
];

/// Las que cambian en el Reino Unido.
const DEBILES_GB: [(&str, &str); 7] = [
    ("of", "ɒv"),
    ("was", "wɒz"),
    ("what", "wɒt"),
    ("from", "fɹɒm"),
    ("on", "ˌɒn"),
    ("your", "jɔː"),
    ("because", "bɪkˌɒz"),
];

/// Si una palabra portuguesa va sin acento en la frase: sus vocales se reducen aunque
/// sean las únicas («de» es «dʒy»).
pub(super) fn es_atona_pt(palabra: &str) -> bool {
    ATONAS_PT.contains(&palabra)
}

/// Una palabra ya en fonemas, o el signo que cierra.
pub(super) struct Pieza {
    pub palabra: String,
    pub fonemas: String,
    pub signo: bool,
}

/// Si unos fonemas empiezan por vocal, sin contar el acento.
fn empieza_en_vocal(f: &str) -> bool {
    f.trim_start_matches(['ˈ', 'ˌ'])
        .starts_with(|c| "aeiouæɐɑɒɔəɛɜɪʊʌᵻɨ".contains(c))
}

fn empieza_en_sonora(f: &str) -> bool {
    f.trim_start_matches(['ˈ', 'ˌ'])
        .starts_with(|c| "bdɡmnɲlʎɾrvzʒʁx".contains(c))
}

/// Cambia el final de unos fonemas.
fn cambiar_final(f: &mut String, viejo: char, nuevo: &str) {
    if f.ends_with(viejo) {
        f.truncate(f.len() - viejo.len_utf8());
        f.push_str(nuevo);
    }
}

/// Da a la frase su ritmo.
pub(super) fn aplicar(piezas: &mut [Pieza], dialecto: Dialecto) {
    for i in 0..piezas.len() {
        if piezas[i].signo {
            continue;
        }
        // Lo que sigue sin pausa por medio.
        let sigue = piezas
            .get(i + 1)
            .filter(|p| !p.signo)
            .map(|p| p.fonemas.clone());
        // Una palabra sola entre signos se dice con su acento: «¿Para?», «No.».
        let sola = sigue.is_none() && (i == 0 || piezas[i - 1].signo);
        let Pieza {
            palabra, fonemas, ..
        } = &mut piezas[i];
        let sigue = sigue.as_deref();
        match dialecto {
            Dialecto::EsEspana | Dialecto::EsAmerica => {
                acentuar(palabra, fonemas, &MEDIAS_ES, &ATONAS_ES, sola);
                enlazar_es(fonemas, sigue);
            }
            Dialecto::PtBrasil | Dialecto::PtPortugal => {
                acentuar(palabra, fonemas, &MEDIAS_PT, &ATONAS_PT, sola);
                enlazar_pt(palabra, fonemas, sigue, dialecto == Dialecto::PtBrasil);
            }
            Dialecto::EnEeuu | Dialecto::EnGenerico | Dialecto::EnReinoUnido => {
                let britanico = dialecto != Dialecto::EnEeuu;
                let recibida = dialecto == Dialecto::EnReinoUnido;
                if !sola {
                    let suya = DEBILES_GB
                        .iter()
                        .filter(|_| britanico)
                        .find(|(p, _)| p == palabra);
                    if let Some((_, debil)) = suya {
                        (*debil).clone_into(fonemas);
                    } else if let Some((_, debil)) = DEBILES_EN.iter().find(|(p, _)| p == palabra) {
                        (*debil).clone_into(fonemas);
                        if britanico {
                            *fonemas = super::fonemas::britanizar(fonemas, recibida);
                        }
                    }
                }
                acentuar(palabra, fonemas, &MEDIAS_EN, &ATONAS_EN, sola);
                enlazar_en(palabra, fonemas, sigue, britanico);
            }
        }
    }
}

fn acentuar(palabra: &str, fonemas: &mut String, medias: &[&str], atonas: &[&str], sola: bool) {
    if sola {
        return;
    }
    if atonas.contains(&palabra) {
        fonemas.retain(|c| c != 'ˈ' && c != 'ˌ');
    } else if medias.contains(&palabra) && fonemas.contains('ˈ') {
        fonemas.retain(|c| c != 'ˌ');
        *fonemas = fonemas.replace('ˈ', "ˌ");
    }
}

/// La «d» final solo se ablanda ante vocal: «usted es», pero «usted no» y «usted.».
fn final_en_d(fonemas: &mut String, sigue: Option<&str>) {
    if !sigue.is_some_and(empieza_en_vocal) {
        cambiar_final(fonemas, 'ð', "d");
    }
}

fn enlazar_es(fonemas: &mut String, sigue: Option<&str>) {
    // La «e» abierta es de la sílaba tónica: «ˌentɾe» no la tiene.
    *fonemas = fonemas.replace("ˌɛ", "ˌe");
    final_en_d(fonemas, sigue);
    let Some(sigue) = sigue else { return };
    // «un beso» suena «um beso».
    if sigue
        .trim_start_matches(['ˈ', 'ˌ'])
        .starts_with(['b', 'p', 'm'])
    {
        cambiar_final(fonemas, 'n', "m");
    }
}

fn enlazar_pt(palabra: &str, fonemas: &mut String, sigue: Option<&str>, brasil: bool) {
    let Some(sigue) = sigue else { return };
    let vocal = empieza_en_vocal(sigue);
    // «os amigos» y «os dois» suenan con «z»; en Portugal, «ʒ» ante consonante.
    if vocal {
        cambiar_final(fonemas, if brasil { 's' } else { 'ʃ' }, "z");
        cambiar_final(fonemas, if brasil { 'r' } else { 'ɹ' }, "ɾ");
    } else if empieza_en_sonora(sigue) {
        if brasil {
            cambiar_final(fonemas, 's', "z");
        } else {
            cambiar_final(fonemas, 'ʃ', "ʒ");
        }
    }
    if !vocal || matches!(palabra, "que" | "do" | "como" | "no") {
        return;
    }
    // La vocal átona final se apoya en la siguiente: «de Ana» es «dʒjˈɐ̃næ».
    let mut finales = fonemas.chars().rev();
    let ultima = finales.next();
    let tras_consonante = finales
        .next()
        .is_some_and(|c| !"aeiouɐɛɔæˈˌ\u{303}".contains(c));
    if tras_consonante {
        match ultima {
            Some('y') if brasil => cambiar_final(fonemas, 'y', "j"),
            Some('ʊ') => cambiar_final(fonemas, 'ʊ', "w"),
            _ => {}
        }
    }
}

fn enlazar_en(palabra: &str, fonemas: &mut String, sigue: Option<&str>, britanico: bool) {
    let vocal = sigue.is_some_and(empieza_en_vocal);
    match (palabra, sigue.is_some()) {
        ("to", true) => (if vocal { "tʊ" } else { "tə" }).clone_into(fonemas),
        ("the", true) => (if vocal { "ðɪ" } else { "ðə" }).clone_into(fonemas),
        // «were it»: la «r» muda vuelve ante vocal.
        _ if vocal && fonemas.ends_with(['ɚ', 'ɜ']) => fonemas.push('ɹ'),
        _ if vocal && fonemas.ends_with("ɜː") => fonemas.push('ɹ'),
        _ if vocal && britanico && palabra.ends_with(['r', 'e']) && palabra.contains('r') => {
            if fonemas.ends_with(['ɐ', 'ə']) || fonemas.ends_with("ɔː") || fonemas.ends_with("ɑː")
            {
                fonemas.push('ɹ');
            }
        }
        // «it is», «at all»: la «t» final de las átonas también es un toque.
        ("it" | "at", _) if vocal && !britanico => {
            cambiar_final(fonemas, 't', "ɾ");
        }
        _ => {}
    }
}
