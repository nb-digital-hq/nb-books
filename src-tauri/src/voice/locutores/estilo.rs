//! Cómo lee un locutor: la expresión, las pausas y el tono, a gusto de quien escucha.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Cuánto varía la voz al leer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Expresion {
    Serena,
    #[default]
    Natural,
    Viva,
}

/// Cuánto se calla entre frases.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Pausas {
    Cortas,
    #[default]
    Normales,
    Largas,
}

/// Lo que se guarda en la preferencia `announcer_style`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "AnnouncerStyle"
)]
pub struct Estilo {
    #[ts(type = "'serena' | 'natural' | 'viva'")]
    pub expresion: Expresion,
    #[ts(type = "'cortas' | 'normales' | 'largas'")]
    pub pausas: Pausas,
    /// De −3, más grave, a 3, más aguda. Cada paso es un semitono.
    pub tono: i8,
}

impl Estilo {
    /// El guardado, o el de fábrica si no hay ninguno o no se entiende.
    #[must_use]
    pub fn leer(guardado: &str) -> Self {
        serde_json::from_str(guardado).unwrap_or_default()
    }

    /// Cuánto se multiplica la variación con la que la voz se entrenó.
    pub(super) const fn viveza(self) -> f32 {
        match self.expresion {
            Expresion::Serena => 0.6,
            Expresion::Natural => 1.0,
            Expresion::Viva => 1.3,
        }
    }

    pub(super) const fn pausas(self) -> f32 {
        match self.pausas {
            Pausas::Cortas => 0.55,
            Pausas::Normales => 1.0,
            Pausas::Largas => 1.7,
        }
    }

    /// El factor de frecuencia.
    pub(super) fn tono(self) -> f32 {
        (f32::from(self.tono.clamp(-3, 3)) / 12.0).exp2()
    }

    /// Lo que distingue un audio de otro con la misma voz, para la caché.
    pub(super) fn clave(self) -> String {
        format!("{:?}-{:?}-{}", self.expresion, self.pausas, self.tono)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lo_que_no_se_entiende_es_el_de_fabrica() {
        assert_eq!(Estilo::leer(""), Estilo::default());
        assert_eq!(Estilo::leer("{mal"), Estilo::default());
        assert!((Estilo::default().tono() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn se_guarda_y_se_lee_lo_mismo() {
        let estilo = Estilo {
            expresion: Expresion::Viva,
            pausas: Pausas::Largas,
            tono: -2,
        };
        let guardado = serde_json::to_string(&estilo).expect("se escribe");
        assert_eq!(
            guardado,
            r#"{"expresion":"viva","pausas":"largas","tono":-2}"#
        );
        assert_eq!(Estilo::leer(&guardado), estilo);
        assert_eq!(Estilo::leer(r#"{"tono":1}"#).pausas, Pausas::Normales);
    }

    #[test]
    fn el_tono_no_se_sale_de_lo_que_suena_a_persona() {
        let exagerado = Estilo {
            tono: 100,
            ..Estilo::default()
        };
        assert!(exagerado.tono() < 1.2);
    }
}
