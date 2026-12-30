//! Números en letra para el locutor: años, horas, aniversarios y cuentas
//! pequeñas, en español, inglés y portugués. Hasta 9.999, que es lo que dicen
//! las plantillas; un número mayor se lee cifra a cifra.

/// Un número en letra en el idioma (`es`, `en` o `pt`).
#[must_use]
pub fn en_letra(n: u32, idioma: &str) -> String {
    match idioma {
        "en" => ingles(n),
        "pt" => portugues(n),
        _ => espanol(n),
    }
}

/// Un año como se dice en voz alta («mil novecientos noventa y ocho»,
/// «nineteen ninety-eight»).
#[must_use]
pub fn anio(n: u32, idioma: &str) -> String {
    if idioma == "en" && (1100..2000).contains(&n) {
        let (a, b) = (n / 100, n % 100);
        return match b {
            0 => format!("{} hundred", ingles(a)),
            1..=9 => format!("{} oh {}", ingles(a), ingles(b)),
            _ => format!("{} {}", ingles(a), ingles(b)),
        };
    }
    en_letra(n, idioma)
}

fn cifras(n: u32, unidades: &[&str]) -> String {
    n.to_string()
        .chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| unidades[d as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

const ES_UNIDADES: [&str; 30] = [
    "cero",
    "uno",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciséis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
    "veintiuno",
    "veintidós",
    "veintitrés",
    "veinticuatro",
    "veinticinco",
    "veintiséis",
    "veintisiete",
    "veintiocho",
    "veintinueve",
];
const ES_DECENAS: [&str; 10] = [
    "",
    "",
    "",
    "treinta",
    "cuarenta",
    "cincuenta",
    "sesenta",
    "setenta",
    "ochenta",
    "noventa",
];
const ES_CENTENAS: [&str; 10] = [
    "",
    "ciento",
    "doscientos",
    "trescientos",
    "cuatrocientos",
    "quinientos",
    "seiscientos",
    "setecientos",
    "ochocientos",
    "novecientos",
];

fn espanol(n: u32) -> String {
    match n {
        0..=29 => ES_UNIDADES[n as usize].into(),
        30..=99 => {
            let (d, u) = (n / 10, n % 10);
            if u == 0 {
                ES_DECENAS[d as usize].into()
            } else {
                format!("{} y {}", ES_DECENAS[d as usize], ES_UNIDADES[u as usize])
            }
        }
        100 => "cien".into(),
        101..=999 => {
            let (c, r) = (n / 100, n % 100);
            if r == 0 {
                ES_CENTENAS[c as usize].into()
            } else {
                format!("{} {}", ES_CENTENAS[c as usize], espanol(r))
            }
        }
        1000..=9999 => {
            let (m, r) = (n / 1000, n % 1000);
            let miles = if m == 1 {
                "mil".to_owned()
            } else {
                format!("{} mil", espanol(m))
            };
            if r == 0 {
                miles
            } else {
                format!("{miles} {}", espanol(r))
            }
        }
        _ => cifras(n, &ES_UNIDADES),
    }
}

const EN_UNIDADES: [&str; 20] = [
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const EN_DECENAS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn ingles(n: u32) -> String {
    match n {
        0..=19 => EN_UNIDADES[n as usize].into(),
        20..=99 => {
            let (d, u) = (n / 10, n % 10);
            if u == 0 {
                EN_DECENAS[d as usize].into()
            } else {
                format!("{}-{}", EN_DECENAS[d as usize], EN_UNIDADES[u as usize])
            }
        }
        100..=999 => {
            let (c, r) = (n / 100, n % 100);
            if r == 0 {
                format!("{} hundred", EN_UNIDADES[c as usize])
            } else {
                format!("{} hundred {}", EN_UNIDADES[c as usize], ingles(r))
            }
        }
        1000..=9999 => {
            let (m, r) = (n / 1000, n % 1000);
            if r == 0 {
                format!("{} thousand", ingles(m))
            } else {
                format!("{} thousand {}", ingles(m), ingles(r))
            }
        }
        _ => cifras(n, &EN_UNIDADES),
    }
}

const PT_UNIDADES: [&str; 20] = [
    "zero",
    "um",
    "dois",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "catorze",
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
];
const PT_DECENAS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const PT_CENTENAS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

fn portugues(n: u32) -> String {
    match n {
        0..=19 => PT_UNIDADES[n as usize].into(),
        20..=99 => {
            let (d, u) = (n / 10, n % 10);
            if u == 0 {
                PT_DECENAS[d as usize].into()
            } else {
                format!("{} e {}", PT_DECENAS[d as usize], PT_UNIDADES[u as usize])
            }
        }
        100 => "cem".into(),
        101..=999 => {
            let (c, r) = (n / 100, n % 100);
            if r == 0 {
                PT_CENTENAS[c as usize].into()
            } else {
                format!("{} e {}", PT_CENTENAS[c as usize], portugues(r))
            }
        }
        1000..=9999 => {
            let (m, r) = (n / 1000, n % 1000);
            let miles = if m == 1 {
                "mil".to_owned()
            } else {
                format!("{} mil", portugues(m))
            };
            match r {
                0 => miles,
                // «mil e cem», «dois mil e vinte»; «mil novecentos e noventa».
                1..=100 => format!("{miles} e {}", portugues(r)),
                r if r % 100 == 0 => format!("{miles} e {}", portugues(r)),
                _ => format!("{miles} {}", portugues(r)),
            }
        }
        _ => cifras(n, &PT_UNIDADES),
    }
}

/// Sustituye las cifras sueltas de un texto por su lectura. Los grupos de
/// cuatro cifras entre 1100 y 2099 se leen como años.
#[must_use]
pub fn expandir(texto: &str, idioma: &str) -> String {
    let mut out = String::with_capacity(texto.len() + 16);
    let mut numero = String::new();
    let volcar = |numero: &mut String, out: &mut String| {
        if numero.is_empty() {
            return;
        }
        let n: u32 = numero.parse().unwrap_or(0);
        let texto = if numero.len() == 4 && (1100..2100).contains(&n) {
            anio(n, idioma)
        } else if numero.len() > 4 {
            cifras(
                n,
                match idioma {
                    "en" => &EN_UNIDADES,
                    "pt" => &PT_UNIDADES,
                    _ => &ES_UNIDADES[..20],
                },
            )
        } else {
            en_letra(n, idioma)
        };
        out.push_str(&texto);
        numero.clear();
    };
    for c in texto.chars() {
        if c.is_ascii_digit() && numero.len() < 9 {
            numero.push(c);
        } else {
            volcar(&mut numero, &mut out);
            out.push(c);
        }
    }
    volcar(&mut numero, &mut out);
    out
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn espanol_lee_bien_los_numeros_de_las_plantillas() {
        assert_eq!(en_letra(21, "es"), "veintiuno");
        assert_eq!(en_letra(45, "es"), "cuarenta y cinco");
        assert_eq!(en_letra(100, "es"), "cien");
        assert_eq!(en_letra(1998, "es"), "mil novecientos noventa y ocho");
        assert_eq!(en_letra(2005, "es"), "dos mil cinco");
    }

    #[test]
    fn ingles_lee_los_anios_por_pares() {
        assert_eq!(anio(1998, "en"), "nineteen ninety-eight");
        assert_eq!(anio(1905, "en"), "nineteen oh five");
        assert_eq!(anio(1900, "en"), "nineteen hundred");
        assert_eq!(anio(2010, "en"), "two thousand ten");
    }

    #[test]
    fn portugues_pone_la_e_donde_va() {
        assert_eq!(en_letra(1990, "pt"), "mil novecentos e noventa");
        assert_eq!(en_letra(2020, "pt"), "dois mil e vinte");
        assert_eq!(en_letra(35, "pt"), "trinta e cinco");
    }

    #[test]
    fn expandir_sustituye_solo_las_cifras() {
        assert_eq!(
            expandir("Del año 1987.", "es"),
            "Del año mil novecientos ochenta y siete."
        );
        assert_eq!(expandir("Son las 10 y 5", "es"), "Son las diez y cinco");
    }
}
