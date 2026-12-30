//! Prepara cualquier texto para que un locutor lo lea.
//!
//! Llega con tildes compuestas de cualquier forma, comillas tipográficas, enlaces,
//! signos repetidos, letras alargadas («holaaaa») y siglas. Aquí se deja todo en algo
//! que el fonemizador propio sabe leer:
//!
//! * Unicode en forma NFC; las letras latinas que el idioma no usa pierden el
//!   diacrítico («ö» → «o» en español) y las ligaduras se separan («ß» → «ss»).
//! * Emojis, símbolos y letras de alfabetos que la voz no sabe leer se omiten.
//! * Signos con lectura («%», «&», «+») pasan a palabras; paréntesis, rayas y
//!   comillas, a pausas o a nada; los repetidos se quedan en uno.
//! * Los decimales y los separadores de miles se leen como tales; las cifras
//!   las pasa luego a letra [`super::numeros::expandir`].
//! * Las siglas sin vocales («NB», «DJ») se deletrean.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

/// Letras con diacrítico que cada idioma lee como propias; el resto se pliega.
fn propias(idioma: &str) -> &'static str {
    match idioma {
        "es" => "áéíóúüñ",
        "pt" => "áâãéêíóôõúç",
        _ => "",
    }
}

/// Las palabras de los signos que se leen.
fn palabra_de(signo: char, idioma: &str) -> Option<&'static str> {
    Some(match (signo, idioma) {
        ('%', "en") => "percent",
        ('%', "pt") => "por cento",
        ('%', _) => "por ciento",
        ('&', "en") => "and",
        ('&', "pt") => "e",
        ('&', _) => "y",
        ('+', "en") => "plus",
        ('+', "pt") => "mais",
        ('+', _) => "más",
        _ => return None,
    })
}

fn coma_decimal(idioma: &str) -> &'static str {
    match idioma {
        "en" => "point",
        "pt" => "vírgula",
        _ => "coma",
    }
}

/// Cómo se llama cada letra, para deletrear siglas.
pub(super) fn nombre_letra(c: char, idioma: &str) -> &'static str {
    const ES: [&str; 26] = [
        "a",
        "be",
        "ce",
        "de",
        "e",
        "efe",
        "ge",
        "hache",
        "i",
        "jota",
        "ka",
        "ele",
        "eme",
        "ene",
        "o",
        "pe",
        "cu",
        "erre",
        "ese",
        "te",
        "u",
        "uve",
        "uve doble",
        "equis",
        "ye",
        "zeta",
    ];
    const EN: [&str; 26] = [
        "ay",
        "bee",
        "see",
        "dee",
        "ee",
        "eff",
        "gee",
        "aitch",
        "eye",
        "jay",
        "kay",
        "el",
        "em",
        "en",
        "oh",
        "pee",
        "cue",
        "ar",
        "ess",
        "tee",
        "you",
        "vee",
        "double you",
        "ex",
        "why",
        "zee",
    ];
    const PT: [&str; 26] = [
        "á", "bê", "cê", "dê", "é", "éfe", "gê", "agá", "i", "jota", "cá", "éle", "ême", "ene",
        "ó", "pê", "quê", "érre", "ésse", "tê", "u", "vê", "dáblio", "xis", "ípsilon", "zê",
    ];
    let i = (c.to_ascii_lowercase() as u8).wrapping_sub(b'a') as usize;
    let tabla = match idioma {
        "en" => &EN,
        "pt" => &PT,
        _ => &ES,
    };
    tabla.get(i).copied().unwrap_or("")
}

/// Latín básico y extendido (lo que sí se sabe leer, plegado o no).
fn es_latina(c: char) -> bool {
    c.is_ascii_alphabetic()
        || ('\u{00C0}'..='\u{024F}').contains(&c)
        || ('\u{1E00}'..='\u{1EFF}').contains(&c)
}

/// Una letra latina, en la forma que lee el idioma.
fn letra(c: char, idioma: &str, salida: &mut String) {
    let minuscula = c.to_lowercase().next().unwrap_or(c);
    if propias(idioma).contains(minuscula) {
        salida.push(c);
        return;
    }
    match minuscula {
        'ß' => salida.push_str("ss"),
        'æ' => salida.push_str("ae"),
        'œ' => salida.push_str("oe"),
        'ø' => salida.push('o'),
        'đ' | 'ð' => salida.push('d'),
        'ł' => salida.push('l'),
        'þ' => salida.push_str("th"),
        'ı' => salida.push('i'),
        _ => salida.extend(
            c.to_string()
                .nfd()
                .filter(|x| !is_combining_mark(*x) && x.is_ascii_alphabetic()),
        ),
    }
}

/// Quita enlaces y correos: no se leen.
fn sin_enlaces(texto: &str) -> String {
    texto
        .split_whitespace()
        .filter(|p| {
            let p = p.to_lowercase();
            !(p.contains("://")
                || p.starts_with("www.")
                || (p.contains('@') && p.contains('.'))
                || p.ends_with(".com")
                || p.ends_with(".net")
                || p.ends_with(".org"))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Deja un texto cualquiera listo para el fonemizador de `idioma` (`es`, `en`
/// o `pt`). Puede quedar vacío si no había nada que leer (solo emojis).
#[must_use]
pub fn preparar(texto: &str, idioma: &str) -> String {
    let nfc: String = texto.nfc().collect();
    let cs: Vec<char> = sin_enlaces(&nfc).chars().collect();
    let separador_miles = if idioma == "en" { ',' } else { '.' };
    let mut s = String::with_capacity(cs.len() + 8);
    let mut saltar_hasta = 0usize;
    for (i, &c) in cs.iter().enumerate() {
        if i < saltar_hasta {
            continue;
        }
        // Ordinales pegados a la cifra («1º», «2ª», «21st»): se lee el número.
        if c.is_alphabetic() && i > 0 && cs[i - 1].is_ascii_digit() {
            let largo = cs[i..].iter().take_while(|x| x.is_alphabetic()).count();
            let sufijo: String = cs[i..i + largo].iter().collect::<String>().to_lowercase();
            let ordinal = matches!(sufijo.as_str(), "º" | "ª")
                || (idioma == "en" && matches!(sufijo.as_str(), "st" | "nd" | "rd" | "th"));
            if ordinal {
                saltar_hasta = i + largo;
                continue;
            }
        }
        let antes = i.checked_sub(1).and_then(|k| cs.get(k)).copied();
        let despues = cs.get(i + 1).copied();
        let entre_cifras = antes.is_some_and(|x| x.is_ascii_digit())
            && despues.is_some_and(|x| x.is_ascii_digit());
        let entre_letras =
            antes.is_some_and(char::is_alphabetic) && despues.is_some_and(char::is_alphabetic);
        match c {
            _ if c.is_alphabetic() && es_latina(c) => letra(c, idioma, &mut s),
            _ if c.is_alphabetic() => s.push(' '),
            '0'..='9' => s.push(c),
            '.' | ',' if entre_cifras => {
                let siguientes = cs[i + 1..]
                    .iter()
                    .take_while(|x| x.is_ascii_digit())
                    .count();
                let tras = cs.get(i + 1 + siguientes).copied();
                let miles = c == separador_miles
                    && siguientes == 3
                    && !tras.is_some_and(|x| x.is_ascii_digit());
                if !miles {
                    s.push(' ');
                    s.push_str(coma_decimal(idioma));
                    s.push(' ');
                }
            }
            '\'' | '’' | '‘' if entre_letras => s.push('\''),
            '-' | '‐' if entre_letras => s.push(' '),
            ',' | '.' | '!' | '?' | ';' | ':' | '¡' | '¿' => s.push(c),
            '…' => s.push('.'),
            '(' | ')' | '[' | ']' | '{' | '}' | '—' | '–' | '-' | '·' | '•' | '|' => {
                s.push_str(", ");
            }
            '%' | '&' | '+' => {
                if let Some(p) = palabra_de(c, idioma) {
                    s.push(' ');
                    s.push_str(p);
                    s.push(' ');
                }
            }
            _ if c.is_whitespace() => s.push(' '),
            // Comillas, emojis, símbolos, selectores de variante, ZWJ…: nada,
            // pero sin pegar las palabras de los lados.
            _ => s.push(' '),
        }
    }
    let s = deletrear_siglas(&s, idioma);
    pulir(&alargadas(&s))
}

/// «holaaaa» → «hola»: tres o más letras iguales seguidas se quedan en una.
fn alargadas(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    let cs: Vec<char> = texto.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let mut j = i;
        while j < cs.len() && cs[j] == c {
            j += 1;
        }
        let n = if c.is_alphabetic() && j - i >= 3 {
            1
        } else {
            j - i
        };
        out.extend(std::iter::repeat_n(c, n));
        i = j;
    }
    out
}

/// Las palabras en mayúsculas de 2 a 4 letras sin vocales se deletrean.
fn deletrear_siglas(texto: &str, idioma: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    let mut palabra = String::new();
    let volcar = |p: &mut String, out: &mut String| {
        let n = p.chars().count();
        let sigla = (2..=4).contains(&n)
            && p.chars().all(|c| c.is_ascii_uppercase())
            && !p.chars().any(|c| "AEIOUY".contains(c));
        // «NB» y «DJ» se dicen en inglés en los tres idiomas.
        let propia = match (p.as_str(), idioma) {
            ("NB", "es" | "pt") => Some("en bi"),
            ("DJ", "es") => Some("diyéi"),
            ("DJ", "pt") => Some("didjêi"),
            _ => None,
        };
        if let Some(dicha) = propia {
            out.push_str(dicha);
        } else if sigla && !super::extranjero::conocida(&p.to_lowercase()) {
            let nombres: Vec<&str> = p.chars().map(|c| nombre_letra(c, idioma)).collect();
            out.push_str(&nombres.join(" "));
        } else {
            out.push_str(p);
        }
        p.clear();
    };
    for c in texto.chars() {
        if c.is_alphabetic() || c == '\'' {
            palabra.push(c);
        } else {
            volcar(&mut palabra, &mut out);
            out.push(c);
        }
    }
    volcar(&mut palabra, &mut out);
    out
}

/// Espacios y signos en su sitio: sin repetidos, sin espacio delante y sin
/// signos sueltos al principio.
fn pulir(texto: &str) -> String {
    let es_signo = |c: char| matches!(c, ',' | '.' | '!' | '?' | ';' | ':');
    let mut out = String::with_capacity(texto.len());
    for c in texto.chars() {
        if c.is_whitespace() {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            continue;
        }
        if es_signo(c) || c == '¡' || c == '¿' {
            if out.ends_with(' ') && es_signo(c) {
                out.pop();
            }
            let ultimo = out.chars().last();
            match ultimo {
                // Nada delante: un signo de cierre no se lee.
                None if es_signo(c) => continue,
                Some(u) if es_signo(u) && es_signo(c) => {
                    // El signo fuerte gana a la coma: «, .» → «.».
                    if u == ',' && c != ',' {
                        out.pop();
                        out.push(c);
                    }
                    continue;
                }
                Some(u) if (u == '¡' || u == '¿') && (c == '¡' || c == '¿') => continue,
                _ => {}
            }
            out.push(c);
            continue;
        }
        out.push(c);
    }
    let out = out
        .trim()
        .trim_start_matches([',', ';', ':'])
        .trim_end_matches([',', ';', ':'])
        .trim();
    if out.chars().any(char::is_alphanumeric) {
        out.to_owned()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::voice::locutores::fonemas::{fonemas, Dialecto};

    #[test]
    fn las_tildes_llegan_compuestas_aunque_vengan_separadas() {
        // «canción» con la tilde como marca combinada (así escriben algunos teclados).
        let separada = "cancio\u{301}n";
        assert_eq!(preparar(separada, "es"), "canción");
        assert_eq!(
            fonemas(&preparar(separada, "es"), Dialecto::EsEspana, None),
            "kanθjˈon"
        );
    }

    #[test]
    fn espanol_conserva_sus_letras_y_pliega_las_ajenas() {
        assert_eq!(preparar("Niño Müller Ñandú", "es"), "Niño Müller Ñandú");
        assert_eq!(
            preparar("Björk, Beyoncé y Zoë", "es"),
            "Bjork, Beyoncé y Zoe"
        );
        assert_eq!(preparar("Straße", "es"), "Strasse");
    }

    #[test]
    fn portugues_conserva_sus_letras() {
        assert_eq!(
            preparar("Coração à vista, pôr", "pt"),
            "Coração a vista, pôr"
        );
        assert_eq!(preparar("Ñ", "pt"), "N");
    }

    #[test]
    fn ingles_pliega_todo_a_ascii() {
        assert_eq!(preparar("Café Señor", "en"), "Cafe Senor");
        assert_eq!(preparar("don’t stop", "en"), "don't stop");
    }

    #[test]
    fn los_emojis_y_simbolos_se_omiten_sin_pegar_palabras() {
        assert_eq!(
            preparar("¡Feliz cumple🎉amiga! 💃🏽❤️‍🔥", "es"),
            "¡Feliz cumple amiga!"
        );
        assert_eq!(preparar("🎉🎉🎉", "es"), "");
        assert_eq!(preparar("★ ♪ ✨", "en"), "");
    }

    #[test]
    fn la_puntuacion_repetida_se_queda_en_un_signo() {
        assert_eq!(preparar("¡¡¡Vamos!!! ¿¿Listos??", "es"), "¡Vamos! ¿Listos?");
        assert_eq!(preparar("Esperad... ya llega…", "es"), "Esperad. ya llega.");
        assert_eq!(preparar("Hola ,  amigos .", "es"), "Hola, amigos.");
        assert_eq!(preparar("Eu te amo!?!", "pt"), "Eu te amo!");
    }

    #[test]
    fn parentesis_rayas_y_comillas_son_pausas_o_nada() {
        assert_eq!(
            preparar("Despacito (feat. Daddy Yankee) — «remix»", "es"),
            "Despacito, feat. Daddy Yankee, remix"
        );
        assert_eq!(preparar("\"Hello\" - world", "en"), "Hello, world");
    }

    #[test]
    fn los_signos_con_lectura_pasan_a_palabras() {
        assert_eq!(preparar("Simon & Garfunkel", "en"), "Simon and Garfunkel");
        assert_eq!(preparar("100% tuyo", "es"), "100 por ciento tuyo");
        assert_eq!(preparar("Eu + você", "pt"), "Eu mais você");
    }

    #[test]
    fn los_numeros_con_separadores_se_leen_bien() {
        assert_eq!(preparar("1.000 besos", "es"), "1000 besos");
        assert_eq!(preparar("3,5 estrellas", "es"), "3 coma 5 estrellas");
        assert_eq!(preparar("1,000 kisses", "en"), "1000 kisses");
        assert_eq!(preparar("2.5 stars", "en"), "2 point 5 stars");
        assert_eq!(preparar("2,5 estrelas", "pt"), "2 vírgula 5 estrelas");
        let leido =
            crate::voice::locutores::numeros::expandir(&preparar("Feliz 30, Ana", "es"), "es");
        assert_eq!(leido, "Feliz treinta, Ana");
        let leido = crate::voice::locutores::numeros::expandir(&preparar("Happy 21st", "en"), "en");
        assert_eq!(leido, "Happy twenty-one");
        assert_eq!(preparar("el 1º", "es"), "el 1");
    }

    #[test]
    fn las_letras_alargadas_y_las_siglas() {
        assert_eq!(preparar("Holaaaaa", "es"), "Hola");
        assert_eq!(preparar("llamar", "es"), "llamar");
        assert_eq!(preparar("NB Sound", "es"), "en bi Sound");
        assert_eq!(preparar("the DJ", "en"), "the dee jay");
        assert_eq!(preparar("ABBA", "es"), "ABBA");
    }

    #[test]
    fn enlaces_y_alfabetos_que_no_se_leen_se_omiten() {
        assert_eq!(preparar("mira https://x.y/z ya", "es"), "mira ya");
        assert_eq!(preparar("hola привет 你好 adiós", "es"), "hola adiós");
    }

    #[test]
    fn cualquier_dedicatoria_da_fonemas_en_los_tres_idiomas() {
        let casos = [
            (
                "es",
                Dialecto::EsAmerica,
                "¡Para María José, con cariño! 🎂 Te quiero muchísimo...",
            ),
            (
                "pt",
                Dialecto::PtBrasil,
                "Pra você, João: feliz aniversário!!! 🥳 São 30 anos.",
            ),
            (
                "en",
                Dialecto::EnEeuu,
                "To Zoë — you're #1!!! Love, Chloé 💖",
            ),
        ];
        for (idioma, dialecto, texto) in casos {
            let t = crate::voice::locutores::numeros::expandir(&preparar(texto, idioma), idioma);
            assert!(!t.chars().any(|c| c.is_ascii_digit()), "{t}");
            let f = fonemas(&t, dialecto, None);
            // Cada palabra da fonemas: ninguna se queda vacía.
            assert!(!f.contains("  "), "{f}");
            let palabras = t.split_whitespace().count();
            assert!(f.split_whitespace().count() >= palabras, "{t} → {f}");
            assert!(f.contains('ˈ'), "{f}");
        }
    }
}
