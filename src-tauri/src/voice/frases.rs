//! Partir un texto en las frases que se dicen.
//!
//! La preparación sintetiza frase a frase para **medir** cuándo empieza y acaba
//! cada una, que es lo que permite iluminar la que suena. Es el equivalente en el
//! runtime de `src/lib/voz/frases.ts`, con los mismos límites; aquí no hay
//! `Intl.Segmenter`, así que las abreviaturas se tratan a mano.
//!
//! Contrato: `docs/architecture/voice-services.md`, sección 5.3.

/// Por debajo, una frase se junta con la siguiente de su párrafo: un «Sí.» suelto
/// suena entrecortado y pasa demasiado rápido para leerlo.
const MINIMO: usize = 40;

/// Por encima, se parte por dentro: no cabe en pantalla de un vistazo.
const MAXIMO: usize = 300;

/// Signos por los que se parte una frase larga, del que más separa al que menos.
const PAUSAS: [char; 4] = [';', ':', '—', ','];

/// Abreviaturas que acaban en punto y no cierran la frase, en minúsculas.
const ABREVIATURAS: [&str; 39] = [
    "sr", "sra", "srta", "sres", "dr", "dra", "d", "dña", "ud", "uds", "vd", "vds", "st", "sto",
    "sta", "mr", "mrs", "ms", "messrs", "jr", "prof", "gral", "gen", "col", "cap", "capt", "lt",
    "rev", "hon", "esq", "p", "pp", "pág", "págs", "vol", "núm", "fig", "vs", "exmo",
];

/// Una frase, con si empieza un párrafo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frase {
    pub texto: String,
    pub parrafo: bool,
}

/// Las frases de un fragmento, en orden y sin perder texto.
///
/// `bloques` son los caracteres donde empieza un párrafo o un título **dentro** del
/// fragmento; `abre` dice si el propio fragmento empieza en uno.
#[must_use]
pub fn en_frases(texto: &str, bloques: &[usize], abre: bool) -> Vec<Frase> {
    let caracteres: Vec<char> = texto.chars().collect();
    let mut cortes: Vec<usize> = bloques
        .iter()
        .copied()
        .filter(|&b| b > 0 && b < caracteres.len())
        .collect();
    cortes.push(caracteres.len());

    let mut salida = Vec::new();
    let mut desde = 0;
    for (i, hasta) in cortes.into_iter().enumerate() {
        if hasta <= desde {
            continue;
        }
        let mut primera = i > 0 || abre;
        for texto in del_parrafo(&caracteres[desde..hasta]) {
            salida.push(Frase {
                texto,
                parrafo: std::mem::take(&mut primera),
            });
        }
        desde = hasta;
    }
    salida
}

/// Parte un párrafo: por frases, lo largo por sus pausas y lo corto se junta.
fn del_parrafo(caracteres: &[char]) -> Vec<String> {
    let mut trozos: Vec<&[char]> = Vec::new();
    let mut desde = 0;
    for p in 1..caracteres.len() {
        if acaba_frase(caracteres, p) {
            partir_larga(&caracteres[desde..p], &mut trozos);
            desde = p;
        }
    }
    partir_larga(&caracteres[desde..], &mut trozos);

    let mut juntas: Vec<String> = Vec::new();
    for trozo in trozos {
        let texto: String = trozo.iter().collect();
        match juntas.last_mut() {
            Some(ultima)
                if (largo(ultima) < MINIMO || largo(&texto) < MINIMO)
                    && largo(ultima) + largo(&texto) <= MAXIMO =>
            {
                ultima.push_str(&texto);
            }
            _ => juntas.push(texto),
        }
    }
    juntas
        .into_iter()
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect()
}

fn largo(texto: &str) -> usize {
    texto.trim().chars().count()
}

/// Si en `p` empieza otra frase: hay espacio justo antes, antes de él un signo que
/// cierra —quizá con comillas— y lo que sigue puede empezar una frase.
fn acaba_frase(caracteres: &[char], p: usize) -> bool {
    if !caracteres[p - 1].is_whitespace() || caracteres[p].is_whitespace() {
        return false;
    }
    let mut i = p - 1;
    while i > 0
        && (caracteres[i].is_whitespace()
            || matches!(
                caracteres[i],
                '"' | '\'' | '»' | '”' | '’' | ')' | ']' | '_'
            ))
    {
        i -= 1;
    }
    match caracteres[i] {
        '?' | '!' | '…' | '.' if caracteres[p].is_lowercase() => false,
        '?' | '!' | '…' => true,
        '.' => !es_abreviatura(&caracteres[..i]),
        _ => false,
    }
}

/// Si lo que hay justo antes del punto es una abreviatura o una inicial.
fn es_abreviatura(antes: &[char]) -> bool {
    let inicio = antes
        .iter()
        .rposition(|c| !c.is_alphabetic())
        .map_or(0, |i| i + 1);
    let palabra: String = antes[inicio..].iter().collect();
    // Una inicial suelta: «J. R. R.». La «I» romana de un título no se confunde,
    // porque un título es un bloque aparte.
    if palabra.chars().count() == 1 && palabra.chars().all(char::is_uppercase) {
        return true;
    }
    ABREVIATURAS.contains(&palabra.to_lowercase().as_str())
}

fn partir_larga<'a>(trozo: &'a [char], salida: &mut Vec<&'a [char]>) {
    if trozo.len() <= MAXIMO {
        if !trozo.is_empty() {
            salida.push(trozo);
        }
        return;
    }
    // Por la pausa más fuerte que deje dos partes razonables, lo más centrada
    // posible; sin ninguna, por un espacio.
    let mitad = trozo.len() / 2;
    let mejor = |vale: &dyn Fn(usize) -> bool| {
        (MINIMO..trozo.len().saturating_sub(MINIMO))
            .filter(|&i| trozo[i].is_whitespace() && vale(i))
            .min_by_key(|&i| i.abs_diff(mitad))
    };
    let corte = PAUSAS
        .iter()
        .find_map(|&signo| mejor(&|i| trozo[i - 1] == signo))
        .or_else(|| mejor(&|_| true));
    match corte {
        Some(i) => {
            partir_larga(&trozo[..=i], salida);
            partir_larga(&trozo[i + 1..], salida);
        }
        None => salida.push(trozo),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn textos(texto: &str) -> Vec<String> {
        en_frases(texto, &[], true)
            .into_iter()
            .map(|f| f.texto)
            .collect()
    }

    #[test]
    fn cada_frase_va_aparte_y_no_se_pierde_texto() {
        let texto = "Muchos años después, frente al pelotón de fusilamiento, lo recordó. \
                     ¿Quién iba a decirle que aquella tarde volvería así? «Nadie en el pueblo lo habría creído entonces.» \
                     Macondo era una aldea de veinte casas de barro y cañabrava.";
        let frases = textos(texto);
        assert_eq!(frases.len(), 4, "{frases:?}");
        assert_eq!(frases.join(" "), texto);
    }

    #[test]
    fn una_abreviatura_o_una_inicial_no_cortan() {
        for texto in [
            "Aquella mañana el Sr. Darcy volvió a la casa sin avisar a nadie de la familia.",
            "It was then that Mrs. Bennet said nothing at all to her five daughters.",
            "El autor que más leyó durante aquellos años fue J. R. R. Tolkien, sin duda.",
        ] {
            assert_eq!(textos(texto).len(), 1, "{texto}");
        }
    }

    #[test]
    fn lo_corto_se_junta_y_lo_largo_se_parte() {
        assert_eq!(textos("Sí. No. Tal vez."), ["Sí. No. Tal vez."]);
        let largo = "una idea que sigue y sigue sin llegar a ninguna parte, ".repeat(12);
        let frases = textos(&largo);
        assert!(frases.len() > 1);
        assert!(frases.iter().all(|f| f.chars().count() <= MAXIMO));
        assert!(frases.iter().all(|f| f.ends_with(',')), "{frases:?}");
        assert_eq!(frases.join(" "), largo.trim());
    }

    /// Un título no lleva punto: sin los bloques se diría pegado al párrafo.
    #[test]
    fn un_titulo_no_se_pega_al_parrafo_que_le_sigue() {
        let texto = "Capítulo I Era una verdad reconocida por todo el mundo en aquel condado.";
        let frases = en_frases(texto, &[11], true);
        assert_eq!(frases.len(), 2);
        assert_eq!(frases[0].texto, "Capítulo I");
        assert!(frases.iter().all(|f| f.parrafo));
    }

    #[test]
    fn un_fragmento_que_sigue_un_parrafo_no_dice_que_empieza_otro() {
        let frases = en_frases("sigue lo anterior con su idea hasta el final.", &[], false);
        assert!(!frases[0].parrafo);
        assert!(en_frases("   ", &[], true).is_empty());
    }
}
