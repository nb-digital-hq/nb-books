//! El idioma de la interfaz para el texto que pinta el runtime y no el webview:
//! el menú de la bandeja y el diálogo nativo de error de arranque.
//!
//! El webview tiene sus catálogos; el runtime solo necesita un puñado de frases,
//! y traerlas desde allí exigiría que el webview estuviera vivo, que es justo lo
//! que no pasa cuando el arranque falla.

use std::sync::atomic::{AtomicU8, Ordering};

/// Los idiomas de la interfaz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idioma {
    Es,
    En,
    Pt,
}

static ACTUAL: AtomicU8 = AtomicU8::new(0);

impl Idioma {
    /// Interpreta un código como `es`, `en-US` o `pt_BR.UTF-8`. Lo desconocido
    /// es español, que es el idioma de fábrica de la preferencia.
    #[must_use]
    pub fn de_codigo(codigo: &str) -> Self {
        let base = codigo
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match base.as_str() {
            "en" => Self::En,
            "pt" => Self::Pt,
            _ => Self::Es,
        }
    }

    const fn a_u8(self) -> u8 {
        match self {
            Self::Es => 0,
            Self::En => 1,
            Self::Pt => 2,
        }
    }

    const fn de_u8(n: u8) -> Self {
        match n {
            1 => Self::En,
            2 => Self::Pt,
            _ => Self::Es,
        }
    }
}

/// Fija el idioma en uso. Se llama al arrancar y al cambiar la preferencia.
pub fn fijar(idioma: Idioma) {
    ACTUAL.store(idioma.a_u8(), Ordering::Release);
}

/// El idioma en uso.
#[must_use]
pub fn actual() -> Idioma {
    Idioma::de_u8(ACTUAL.load(Ordering::Acquire))
}

/// Elige la frase del idioma en uso.
#[must_use]
pub fn t(es: &'static str, en: &'static str, pt: &'static str) -> &'static str {
    match actual() {
        Idioma::Es => es,
        Idioma::En => en,
        Idioma::Pt => pt,
    }
}

/// El idioma cuando la base no se deja leer: el de la sesión del escritorio.
///
/// Se mira la preferencia guardada primero, porque es la que la persona eligió;
/// si la biblioteca no abre, que es cuando hace falta esto, se cae a las
/// variables de entorno de la sesión, y sin ellas a español.
#[must_use]
pub fn de_la_sesion() -> Idioma {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty() && v != "C" && v != "POSIX")
        .map_or(Idioma::Es, |v| Idioma::de_codigo(&v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_codigos_regionales_caen_en_su_idioma() {
        assert_eq!(Idioma::de_codigo("en-US"), Idioma::En);
        assert_eq!(Idioma::de_codigo("pt_BR.UTF-8"), Idioma::Pt);
        assert_eq!(Idioma::de_codigo("es"), Idioma::Es);
        assert_eq!(Idioma::de_codigo("fr_FR"), Idioma::Es);
        assert_eq!(Idioma::de_codigo(""), Idioma::Es);
    }

    #[test]
    fn el_idioma_fijado_elige_la_frase() {
        fijar(Idioma::Pt);
        assert_eq!(t("Salir", "Quit", "Sair"), "Sair");
        fijar(Idioma::Es);
        assert_eq!(t("Salir", "Quit", "Sair"), "Salir");
    }
}
