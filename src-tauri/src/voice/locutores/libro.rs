//! Lo que un libro trae y una frase de radio no, dicho antes de pasar a fonemas.
//!
//! * **Abreviaturas**: «Sr. Ruiz» es «señor Ruiz», y su punto no acaba la frase.
//! * **Números romanos**: «siglo XIX» es «siglo diecinueve», «Felipe II» es «Felipe
//!   segundo» y un capítulo que solo dice «XIV» es «catorce».
//! * **Iniciales**: «J. R. R. Tolkien» se dice letra a letra, sin tres puntos finales.
//! * **Ordinales y números largos**: «1.ª» es «primera» y «150000», una cantidad.
//! * **Horas y cuentas**: «16:30» es «dieciséis treinta» y «1.250 personas», «mil
//!   doscientas cincuenta»: el número concuerda con lo que cuenta.
//! * **Guiones de corte** y espacios de ancho cero: parten la palabra en la página, no
//!   en la voz.
//!
//! Lo demás lo hacen [`super::texto`] y [`super::numeros`].

use super::fonemas::Dialecto;
use super::{numeros, texto};

/// Un texto de un libro, listo para el conversor de fonemas: sin cifras, sin
/// abreviaturas y con los signos que la voz entiende.
#[must_use]
pub fn preparar(original: &str, dialecto: Dialecto) -> String {
    let idioma = dialecto.idioma();
    let limpio: String = original
        .chars()
        .filter(|c| !matches!(c, '\u{ad}' | '\u{200b}' | '\u{2060}' | '\u{feff}'))
        .collect();
    let dicho = por_palabras(&limpio, idioma);
    let dicho = cantidades(&texto::preparar(&dicho, idioma), idioma);
    numeros::expandir(&dicho, idioma)
}

/// Recorre las palabras con su puntuación y cambia las que no se leen como se escriben.
fn por_palabras(original: &str, idioma: &str) -> String {
    let palabras: Vec<&str> = original.split_whitespace().collect();
    let mut salida = String::with_capacity(original.len() + 32);
    for (i, &entera) in palabras.iter().enumerate() {
        if i > 0 {
            salida.push(' ');
        }
        let inicio = entera
            .find(|c: char| c.is_alphanumeric())
            .unwrap_or(entera.len());
        let (abre, resto) = entera.split_at(inicio);
        let fin = resto
            .char_indices()
            .rfind(|(_, c)| c.is_alphanumeric())
            .map_or(0, |(k, c)| k + c.len_utf8());
        let (nucleo, cierra) = resto.split_at(fin);
        let sigue = palabras.get(i + 1).copied();
        let antes = i.checked_sub(1).map(|k| palabras[k]);

        let dicha = abreviatura(nucleo, cierra, sigue, idioma)
            .or_else(|| ordinal(nucleo, idioma).map(|p| (p, cierra)))
            .or_else(|| hora(nucleo, sigue, idioma).map(|p| (p, cierra)))
            .or_else(|| cuenta(nucleo, cierra, antes, sigue, idioma).map(|p| (p, cierra)))
            .or_else(|| romano(nucleo, cierra, antes, palabras.len(), idioma).map(|p| (p, cierra)));
        salida.push_str(abre);
        match dicha {
            Some((palabra, cierra)) => {
                salida.push_str(&palabra);
                salida.push_str(cierra);
            }
            None => salida.push_str(resto),
        }
    }
    salida
}

/// Las abreviaturas con su lectura, en minúsculas.
const ABREVIATURAS_ES: [(&str, &str); 31] = [
    ("sr", "señor"),
    ("sra", "señora"),
    ("srta", "señorita"),
    ("sres", "señores"),
    ("dr", "doctor"),
    ("dra", "doctora"),
    ("d", "don"),
    ("dña", "doña"),
    ("ud", "usted"),
    ("uds", "ustedes"),
    ("vd", "usted"),
    ("vds", "ustedes"),
    ("prof", "profesor"),
    ("gral", "general"),
    ("cap", "capítulo"),
    ("pág", "página"),
    ("págs", "páginas"),
    ("p", "página"),
    ("pp", "páginas"),
    ("vol", "volumen"),
    ("núm", "número"),
    ("fig", "figura"),
    ("ed", "edición"),
    ("sto", "santo"),
    ("sta", "santa"),
    ("exmo", "excelentísimo"),
    ("etc", "etcétera"),
    ("mr", "míster"),
    ("mrs", "míseis"),
    ("st", "saint"),
    ("cía", "compañía"),
];
const ABREVIATURAS_EN: [(&str, &str); 24] = [
    ("mr", "mister"),
    ("mrs", "missus"),
    ("ms", "miz"),
    ("messrs", "messieurs"),
    ("dr", "doctor"),
    ("st", "saint"),
    ("prof", "professor"),
    ("jr", "junior"),
    ("sr", "senior"),
    ("rev", "reverend"),
    ("hon", "honorable"),
    ("esq", "esquire"),
    ("capt", "captain"),
    ("col", "colonel"),
    ("gen", "general"),
    ("lt", "lieutenant"),
    ("sgt", "sergeant"),
    ("vol", "volume"),
    ("p", "page"),
    ("pp", "pages"),
    ("fig", "figure"),
    ("no", "number"),
    ("vs", "versus"),
    ("etc", "et cetera"),
];
const ABREVIATURAS_PT: [(&str, &str); 19] = [
    ("sr", "senhor"),
    ("sra", "senhora"),
    ("srta", "senhorita"),
    ("srs", "senhores"),
    ("dr", "doutor"),
    ("dra", "doutora"),
    ("d", "dom"),
    ("prof", "professor"),
    ("profa", "professora"),
    ("cap", "capítulo"),
    ("pág", "página"),
    ("págs", "páginas"),
    ("p", "página"),
    ("vol", "volume"),
    ("núm", "número"),
    ("fig", "figura"),
    ("sto", "santo"),
    ("sta", "santa"),
    ("etc", "etcétera"),
];

/// La lectura de una abreviatura o de una inicial, y lo que queda de su puntuación.
///
/// El punto de la abreviatura se quita; si además acababa la frase —«etc.» seguido de
/// mayúscula o de nada—, se queda.
fn abreviatura<'a>(
    nucleo: &str,
    cierra: &'a str,
    sigue: Option<&str>,
    idioma: &str,
) -> Option<(String, &'a str)> {
    let resto = cierra.strip_prefix('.')?;
    let mayuscula_despues = sigue
        .and_then(|s| s.chars().find(|c| c.is_alphanumeric()))
        .is_some_and(char::is_uppercase);
    let clave = nucleo.to_lowercase();
    let tabla: &[(&str, &str)] = match idioma {
        "en" => &ABREVIATURAS_EN,
        "pt" => &ABREVIATURAS_PT,
        _ => &ABREVIATURAS_ES,
    };
    // Las de una letra y las que también son palabras («no.», «col.») solo valen con lo
    // que las acompaña: una cifra detrás, o un nombre en las de tratamiento.
    let cifra_despues = sigue.is_some_and(|s| s.starts_with(|c: char| c.is_ascii_digit()));
    let dudosa = matches!(
        clave.as_str(),
        "p" | "pp" | "no" | "fig" | "vol" | "cap" | "ed"
    );
    let tratamiento = clave == "d" && nucleo == "D";
    if let Some((_, lectura)) = tabla.iter().find(|(a, _)| *a == clave) {
        let vale = match clave.as_str() {
            "d" => tratamiento && mayuscula_despues,
            _ if dudosa => cifra_despues,
            _ => true,
        };
        if vale {
            let acaba = clave == "etc" && (mayuscula_despues || sigue.is_none());
            return Some(((*lectura).to_owned(), if acaba { cierra } else { resto }));
        }
    }
    // Una inicial: una sola mayúscula con su punto, y otra mayúscula detrás.
    let mut letras = nucleo.chars();
    let sola = letras.next().filter(|c| c.is_ascii_uppercase());
    if let (Some(letra), None, true) = (sola, letras.next(), mayuscula_despues) {
        return Some((texto::nombre_letra(letra, idioma).to_owned(), resto));
    }
    None
}

const ORDINALES_ES: [&str; 10] = [
    "primero", "segundo", "tercero", "cuarto", "quinto", "sexto", "séptimo", "octavo", "noveno",
    "décimo",
];
const ORDINALES_PT: [&str; 10] = [
    "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo", "nono",
    "décimo",
];
const ORDINALES_EN: [&str; 20] = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
    "twentieth",
];

/// El ordinal en letra, hasta donde se dice como ordinal: del once en adelante, el
/// español y el portugués dicen la cifra («Alfonso trece»).
fn ordinal_en_letra(n: u32, femenino: bool, idioma: &str) -> Option<String> {
    let i = usize::try_from(n).ok()?.checked_sub(1)?;
    let palabra = match idioma {
        "en" => *ORDINALES_EN.get(i)?,
        "pt" => *ORDINALES_PT.get(i)?,
        _ => *ORDINALES_ES.get(i)?,
    };
    if femenino && idioma != "en" {
        return Some(format!("{}a", palabra.trim_end_matches('o')));
    }
    Some(palabra.to_owned())
}

/// «1.º», «2ª», «3rd».
fn ordinal(nucleo: &str, idioma: &str) -> Option<String> {
    let hasta = nucleo.find(|c: char| !c.is_ascii_digit())?;
    let n: u32 = nucleo.get(..hasta)?.parse().ok()?;
    let sufijo = nucleo[hasta..].trim_start_matches('.').to_lowercase();
    let femenino = match sufijo.as_str() {
        "ª" | "a" if idioma != "en" => true,
        "º" | "o" | "er" if idioma != "en" => false,
        "st" | "nd" | "rd" | "th" if idioma == "en" => false,
        _ => return None,
    };
    let dicho = ordinal_en_letra(n, femenino, idioma)?;
    // «1.er día» es «primer día».
    Some(if sufijo == "er" {
        dicho.trim_end_matches('o').to_owned()
    } else {
        dicho
    })
}

/// Las palabras que anuncian un número romano y se dicen con el cardinal.
const ANUNCIAN: [&str; 27] = [
    "siglo",
    "siglos",
    "capítulo",
    "capitulo",
    "libro",
    "tomo",
    "parte",
    "acto",
    "escena",
    "volumen",
    "canto",
    "título",
    "século",
    "séculos",
    "livro",
    "cena",
    "ato",
    "volume",
    "chapter",
    "book",
    "part",
    "act",
    "scene",
    "canto",
    "section",
    "sección",
    "seção",
];

/// Siglas y palabras que también son romanos bien escritos.
const NO_SON_ROMANOS: [&str; 8] = ["CD", "DI", "MI", "MD", "DC", "LI", "MM", "DL"];

/// El valor de un número romano bien escrito, en mayúsculas.
fn valor_romano(palabra: &str) -> Option<u32> {
    const CIFRAS: [(&str, u32); 13] = [
        ("M", 1000),
        ("CM", 900),
        ("D", 500),
        ("CD", 400),
        ("C", 100),
        ("XC", 90),
        ("L", 50),
        ("XL", 40),
        ("X", 10),
        ("IX", 9),
        ("V", 5),
        ("IV", 4),
        ("I", 1),
    ];
    let mut resto = palabra;
    let mut total = 0;
    for (signo, valor) in CIFRAS {
        let mut veces = 0;
        while let Some(menos) = resto.strip_prefix(signo) {
            resto = menos;
            total += valor;
            veces += 1;
        }
        // «IIII» o «VV» no son números: son otra cosa.
        if veces > 3 || (veces > 1 && !matches!(signo, "M" | "C" | "X" | "I")) {
            return None;
        }
    }
    (resto.is_empty() && total > 0).then_some(total)
}

/// Un número romano, si lo que lo rodea dice que lo es.
fn romano(
    nucleo: &str,
    cierra: &str,
    antes: Option<&str>,
    palabras: usize,
    idioma: &str,
) -> Option<String> {
    let n = valor_romano(nucleo)?;
    let solo = |p: &str| p.trim_matches(|c: char| !c.is_alphanumeric()).to_owned();
    let previa = antes.map(solo).unwrap_or_default();
    let anunciado = ANUNCIAN.contains(&previa.to_lowercase().as_str());
    // Un título que solo dice «XIV», o «XIV. El regreso».
    let encabeza = antes.is_none() && (palabras == 1 || cierra.starts_with('.'));
    if anunciado || (encabeza && !NO_SON_ROMANOS.contains(&nucleo)) {
        return Some(numeros::en_letra(n, idioma));
    }
    // «Felipe II»: un nombre propio delante, y sin que todo vaya en mayúsculas. Una
    // letra sola ahí suele ser otra cosa: «Plan C», «Malcolm X».
    let nombre = previa.chars().next().is_some_and(char::is_uppercase)
        && previa.chars().any(char::is_lowercase)
        && !antes.is_some_and(|a| a.ends_with(['.', ',', ';', ':', '!', '?']));
    if !nombre || (nucleo.len() == 1 && nucleo != "V") || NO_SON_ROMANOS.contains(&nucleo) {
        return None;
    }
    let femenino = previa.ends_with('a') || matches!(previa.as_str(), "Isabel" | "Beatriz");
    let dicho = ordinal_en_letra(n, femenino, idioma);
    Some(match (dicho, idioma) {
        (Some(o), "en") => format!("the {o}"),
        (Some(o), _) => o,
        (None, _) => numeros::en_letra(n, idioma),
    })
}

/// «16:30», «4:05». También un versículo («Juan 3:16»), que se dice igual.
fn hora(nucleo: &str, sigue: Option<&str>, idioma: &str) -> Option<String> {
    let (horas, minutos) = nucleo.split_once(':')?;
    let son_cifras = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if !(1..=2).contains(&horas.len())
        || minutos.len() != 2
        || !son_cifras(horas)
        || !son_cifras(minutos)
    {
        return None;
    }
    let (h, m): (u32, u32) = (horas.parse().ok()?, minutos.parse().ok()?);
    if h > 24 || m > 59 {
        return None;
    }
    let dichas = en_femenino(&numeros::en_letra(h, idioma), idioma);
    let minutos = numeros::en_letra(m, idioma);
    Some(match (idioma, m) {
        ("en", 0) => {
            let mitad =
                sigue.is_some_and(|p| p.to_lowercase().starts_with(['a', 'p']) && p.len() < 6);
            if mitad || h > 12 {
                dichas
            } else {
                format!("{dichas} o'clock")
            }
        }
        (_, 0) => dichas,
        ("en", 1..=9) => format!("{dichas} oh {minutos}"),
        ("en", _) => format!("{dichas} {minutos}"),
        ("pt", _) => format!("{dichas} e {minutos}"),
        (_, 1..=9) => format!("{dichas} y {minutos}"),
        _ => format!("{dichas} {minutos}"),
    })
}

/// Lo que va detrás de un número sin ser lo que cuenta.
const NO_SE_CUENTAN: [&str; 24] = [
    "las", "los", "nos", "más", "tras", "pues", "antes", "después", "entonces", "ellas", "ellos",
    "estas", "estos", "esas", "esos", "mientras", "jamás", "quizás", "mas", "após", "depois",
    "elas", "eles", "apenas",
];

/// Acaban como las femeninas, y no lo son.
const MASCULINAS: [&str; 20] = [
    "días",
    "dias",
    "mapas",
    "gramas",
    "dramas",
    "idiomas",
    "síntomas",
    "sintomas",
    "fantasmas",
    "climas",
    "planetas",
    "poetas",
    "cometas",
    "guardias",
    "policías",
    "centinelas",
    "colegas",
    "espías",
    "guías",
    "guardas",
];

/// Femeninas que no lo parecen.
const FEMENINAS: [&str; 32] = [
    "veces",
    "vezes",
    "mujeres",
    "mulheres",
    "calles",
    "noches",
    "noites",
    "tardes",
    "leyes",
    "voces",
    "vozes",
    "luces",
    "luzes",
    "cruces",
    "cruzes",
    "flores",
    "naves",
    "llaves",
    "partes",
    "clases",
    "classes",
    "frases",
    "serpientes",
    "serpentes",
    "manos",
    "mãos",
    "nubes",
    "torres",
    "ções",
    "sões",
    "imágenes",
    "imagens",
];

/// Lo que se cuenta de uno en uno, para «1 año» y «1 hora».
const DE_UNO: [&str; 18] = [
    "año",
    "ano",
    "día",
    "dia",
    "mes",
    "mês",
    "minuto",
    "segundo",
    "metro",
    "kilómetro",
    "quilômetro",
    "kilo",
    "quilo",
    "hombre",
    "homem",
    "peso",
    "euro",
    "dólar",
];
const DE_UNA: [&str; 9] = [
    "hora", "semana", "página", "vez", "persona", "pessoa", "mujer", "mulher", "noche",
];

/// Si lo que se cuenta es femenino, o nada si no parece que se cuente nada.
fn genero(palabra: &str, n: u32) -> Option<bool> {
    let p = palabra
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase();
    if n == 1 {
        return if DE_UNA.contains(&p.as_str()) {
            Some(true)
        } else {
            DE_UNO.contains(&p.as_str()).then_some(false)
        };
    }
    if p.chars().count() < 4 || !p.ends_with('s') || NO_SE_CUENTAN.contains(&p.as_str()) {
        return None;
    }
    let masculina =
        MASCULINAS.iter().any(|m| p.ends_with(m)) || p.ends_with("emas") || p.ends_with("istas");
    let femenina = ["as", "ciones", "siones", "dades", "tades", "tudes"]
        .iter()
        .chain(&FEMENINAS)
        .any(|f| p.ends_with(f));
    Some(femenina && !masculina)
}

/// Un número dicho, en femenino. Los millones no cambian: «doscientos millones de
/// personas».
fn en_femenino(dicho: &str, idioma: &str) -> String {
    if idioma == "en" {
        return dicho.to_owned();
    }
    let corte = ["millones ", "millón ", "milhões ", "milhão "]
        .iter()
        .find_map(|m| dicho.find(m).map(|k| k + m.len()))
        .unwrap_or(0);
    let (fijo, resto) = dicho.split_at(corte);
    let palabras: Vec<String> = resto
        .split(' ')
        .map(|p| match p {
            "um" => "uma".to_owned(),
            "dois" => "duas".to_owned(),
            p if p.ends_with("uno") || p.ends_with("entos") => {
                let raiz = p.trim_end_matches("os").trim_end_matches('o');
                format!("{raiz}a{}", if p.ends_with('s') { "s" } else { "" })
            }
            p => p.to_owned(),
        })
        .collect();
    format!("{fijo}{}", palabras.join(" "))
}

/// Un número que cuenta algo («200 páginas», «21 años») o que lleva separador de miles.
/// Los demás los dicen [`cantidades`] y [`numeros::expandir`].
fn cuenta(
    nucleo: &str,
    cierra: &str,
    antes: Option<&str>,
    sigue: Option<&str>,
    idioma: &str,
) -> Option<String> {
    let separador = if idioma == "en" { ',' } else { '.' };
    let grupos: Vec<&str> = nucleo.split(separador).collect();
    let agrupado = grupos.len() > 1;
    if !nucleo.chars().all(|c| c.is_ascii_digit() || c == separador)
        || nucleo.starts_with('0')
        || (agrupado && (grupos[0].len() > 3 || grupos[1..].iter().any(|g| g.len() != 3)))
    {
        return None;
    }
    let junto = grupos.concat();
    if junto.len() > 9 {
        return None;
    }
    let n: u32 = junto.parse().ok()?;
    let previa = antes.map(|a| {
        a.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    });
    let previa = previa.as_deref().unwrap_or_default();
    // «En 1887 tropas inglesas…»: cuatro cifras seguidas suelen ser un año.
    let puede_contar =
        idioma != "en" && !ANUNCIAN.contains(&previa) && (agrupado || !(1100..2100).contains(&n));
    let femenino = if !puede_contar {
        None
    } else if matches!(previa, "las" | "às" | "as") || (n == 1 && matches!(previa, "la" | "à")) {
        Some(true)
    } else if cierra.is_empty() {
        sigue.and_then(|p| genero(p, n))
    } else {
        None
    };
    if !agrupado && femenino.is_none() {
        return None;
    }
    let dicho = cantidad(n, idioma);
    Some(match femenino {
        Some(true) => en_femenino(&dicho, idioma),
        // «veintiún años», no «veintiuno años».
        Some(false) => apocopado(&dicho, idioma),
        None => dicho,
    })
}

/// «veintiún» y «treinta y un», como se dicen delante de lo que cuentan.
fn apocopado(dicho: &str, idioma: &str) -> String {
    if idioma != "es" {
        return dicho.to_owned();
    }
    if let Some(antes) = dicho.strip_suffix("veintiuno") {
        return format!("{antes}veintiún");
    }
    dicho
        .strip_suffix("uno")
        .map_or_else(|| dicho.to_owned(), |antes| format!("{antes}un"))
}

/// Las cifras de cinco a nueve dígitos, dichas como cantidad y no cifra a cifra. Las que
/// empiezan por cero y las más largas son un código: se dejan.
fn cantidades(original: &str, idioma: &str) -> String {
    let mut salida = String::with_capacity(original.len());
    let mut cifras = String::new();
    let volcar = |cifras: &mut String, salida: &mut String| {
        match cifras.parse::<u32>() {
            Ok(n) if (5..=9).contains(&cifras.len()) && !cifras.starts_with('0') => {
                salida.push_str(&cantidad(n, idioma));
            }
            _ => salida.push_str(cifras),
        }
        cifras.clear();
    };
    for c in original.chars() {
        if c.is_ascii_digit() {
            cifras.push(c);
        } else {
            volcar(&mut cifras, &mut salida);
            salida.push(c);
        }
    }
    volcar(&mut cifras, &mut salida);
    salida
}

/// Un número de hasta nueve cifras en letra.
fn cantidad(n: u32, idioma: &str) -> String {
    let (millones, miles, resto) = (n / 1_000_000, n / 1_000 % 1_000, n % 1_000);
    // «veintiún mil», no «veintiuno mil».
    let delante = |n: u32| apocopado(&numeros::en_letra(n, idioma), idioma);
    let mut partes = Vec::new();
    if millones > 0 {
        partes.push(match (idioma, millones) {
            ("en", _) => format!("{} million", delante(millones)),
            ("pt", 1) => "um milhão".to_owned(),
            ("pt", _) => format!("{} milhões", delante(millones)),
            (_, 1) => "un millón".to_owned(),
            _ => format!("{} millones", delante(millones)),
        });
    }
    if miles > 0 {
        partes.push(match (idioma, miles) {
            ("en", _) => format!("{} thousand", delante(miles)),
            (_, 1) => "mil".to_owned(),
            _ => format!("{} mil", delante(miles)),
        });
    }
    if resto > 0 {
        let dicho = numeros::en_letra(resto, idioma);
        partes.push(
            if idioma == "pt" && !partes.is_empty() && (resto < 100 || resto % 100 == 0) {
                format!("e {dicho}")
            } else {
                dicho
            },
        );
    }
    partes.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn es(t: &str) -> String {
        preparar(t, Dialecto::EsAmerica)
    }
    fn en(t: &str) -> String {
        preparar(t, Dialecto::EnEeuu)
    }
    fn pt(t: &str) -> String {
        preparar(t, Dialecto::PtBrasil)
    }

    #[test]
    fn las_abreviaturas_se_dicen_y_no_cortan_la_frase() {
        assert_eq!(
            es("El Sr. Ruiz y la Dra. Peña."),
            "El señor Ruiz y la doctora Peña."
        );
        assert_eq!(
            es("Pan, vino, etc. y nada más."),
            "Pan, vino, etcétera y nada más."
        );
        assert_eq!(
            es("Pan, vino, etc. Luego salió."),
            "Pan, vino, etcétera. Luego salió."
        );
        assert_eq!(es("Véase la pág. 12."), "Véase la página doce.");
        assert_eq!(en("Mr. and Mrs. Bennet"), "mister and missus Bennet");
        assert_eq!(pt("O Sr. Silva"), "O senhor Silva");
    }

    #[test]
    fn una_palabra_que_acaba_la_frase_no_es_una_abreviatura() {
        assert_eq!(en("He said no. Then he left."), "He said no. Then he left.");
        assert_eq!(es("Vino con su dra."), "Vino con su doctora");
    }

    #[test]
    fn las_iniciales_se_dicen_letra_a_letra() {
        assert_eq!(es("J. R. R. Tolkien"), "jota erre erre Tolkien");
        assert_eq!(en("H. G. Wells"), "aitch gee Wells");
    }

    #[test]
    fn los_romanos_se_dicen_segun_lo_que_los_rodea() {
        assert_eq!(es("en el siglo XIX,"), "en el siglo diecinueve");
        assert_eq!(es("Felipe II murió."), "Felipe segundo murió.");
        assert_eq!(es("Isabel II"), "Isabel segunda");
        assert_eq!(es("Luis XIV"), "Luis catorce");
        assert_eq!(es("Carlos V"), "Carlos quinto");
        assert_eq!(es("XIV"), "catorce");
        assert_eq!(es("Capítulo I"), "Capítulo uno");
        assert_eq!(en("Henry VIII"), "Henry the eighth");
        assert_eq!(en("Chapter IV"), "Chapter four");
    }

    #[test]
    fn lo_que_parece_romano_y_no_lo_es_se_queda() {
        assert_eq!(es("VI A TU MADRE"), "VI A TU MADRE");
        assert_eq!(en("I went home."), "I went home.");
        assert_eq!(en("Then I went home."), "Then I went home.");
        assert_eq!(es("Compró un CD ayer."), "Compró un ce de ayer.");
        assert_eq!(es("MIL veces"), "MIL veces");
        assert_eq!(valor_romano("IIII"), None);
        assert_eq!(valor_romano("VV"), None);
        assert_eq!(valor_romano("MCMXCIX"), Some(1999));
    }

    #[test]
    fn los_ordinales_y_las_cantidades() {
        assert_eq!(es("la 1.ª vez"), "la primera vez");
        assert_eq!(es("el 1.er día"), "el primer día");
        assert_eq!(en("the 3rd man"), "the third man");
        assert_eq!(es("150.000 hombres"), "ciento cincuenta mil hombres");
        assert_eq!(es("21000 pesos"), "veintiún mil pesos");
        assert_eq!(es("2000000"), "dos millones");
        assert_eq!(en("12,500 men"), "twelve thousand five hundred men");
        assert_eq!(pt("20100"), "vinte mil e cem");
    }

    #[test]
    fn las_horas_se_dicen_de_corrido() {
        assert_eq!(es("a las 16:30,"), "a las dieciséis treinta");
        assert_eq!(es("a las 4:05"), "a las cuatro y cinco");
        assert_eq!(es("a la 1:15"), "a la una quince");
        assert_eq!(es("a las 21:00"), "a las veintiuna");
        assert_eq!(es("Juan 3:16"), "Juan tres dieciséis");
        assert_eq!(en("at 4:05"), "at four oh five");
        assert_eq!(en("at 4:00."), "at four o'clock.");
        assert_eq!(pt("às 14:30"), "as catorze e trinta");
        assert_eq!(pt("às 2:10"), "as duas e dez");
    }

    #[test]
    fn el_numero_concuerda_con_lo_que_cuenta() {
        assert_eq!(es("1.250 personas"), "mil doscientas cincuenta personas");
        assert_eq!(es("200 páginas"), "doscientas páginas");
        assert_eq!(es("21 años"), "veintiún años");
        assert_eq!(es("31 noches"), "treinta y una noches");
        assert_eq!(es("201 días"), "doscientos un días");
        assert_eq!(es("500 problemas"), "quinientos problemas");
        assert_eq!(es("1 hora"), "una hora");
        assert_eq!(es("a las 21"), "a las veintiuna");
        assert_eq!(
            es("2.200.300 almas"),
            "dos millones doscientas mil trescientas almas"
        );
        assert_eq!(pt("202 pessoas"), "duzentas e duas pessoas");
        assert_eq!(pt("2 dias"), "dois dias");
    }

    #[test]
    fn lo_que_no_cuenta_se_dice_como_siempre() {
        assert_eq!(es("El capítulo 21 narra"), "El capítulo veintiuno narra");
        assert_eq!(es("En 1200 tropas"), "En mil doscientos tropas");
        assert_eq!(
            es("Eran 200. Mujeres todas"),
            "Eran doscientos. Mujeres todas"
        );
        assert_eq!(es("007"), "siete");
        assert_eq!(es("3,5 metros"), "tres coma cinco metros");
        assert_eq!(
            en("1,887 men"),
            "one thousand eight hundred eighty seven men"
        );
        assert_eq!(en("in 1887"), "in eighteen eighty-seven");
    }

    #[test]
    fn un_guion_de_corte_no_parte_la_palabra() {
        assert_eq!(es("ca\u{ad}mi\u{ad}no"), "camino");
        assert_eq!(es("ca\u{200b}mino"), "camino");
    }

    #[test]
    fn nada_que_decir_da_nada() {
        assert_eq!(es("* * *"), "");
        assert_eq!(es(""), "");
    }
}
