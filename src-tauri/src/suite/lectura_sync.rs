//! Formato de los mensajes del ámbito `nb.books/reading.sync` de NB Mesh 1.1.
//!
//! El cuerpo viaja como JSON dentro de `MeshCommand::Send { scope, body }` y nunca pasa de
//! 48 KiB (`MAX_BODY_BYTES` del contrato de NB Mesh). Es el mismo formato que codifica
//! NB Books Mobile (`lib/features/suite/lectura_sync.dart`); los vectores de prueba de los dos
//! lados son idénticos.
//!
//! La obra se identifica por el SHA-256 de su contenido, igual que en la biblioteca: el mismo
//! archivo tiene el mismo identificador en cualquier equipo sin compartir rutas ni nombres.
//! La posición es siempre un Locator (ADR-004), nunca un entero.

use serde::{Deserialize, Serialize};

/// Tamaño máximo del cuerpo de un mensaje de datos de NB Mesh 1.1.
pub const MAX_CUERPO: usize = 48 * 1024;
/// Obras como máximo en una solicitud.
pub const MAX_OBRAS: usize = 64;

/// Mensaje del ámbito `reading.sync`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
pub enum MensajeLectura {
    /// Dónde va la lectura de una obra en el equipo que lo envía.
    Posicion {
        /// SHA-256 del contenido, 64 caracteres hexadecimales en minúscula.
        obra: String,
        /// Locator serializado (objeto JSON).
        locator: serde_json::Value,
        /// Progreso total entre 0 y 1.
        progreso: f64,
        /// Segundos UNIX de la última vez que se movió la posición.
        actualizado: u64,
    },
    /// Pide la posición de unas obras; el otro lado responde con `posicion`.
    Solicitud {
        /// Identificadores de contenido pedidos.
        obras: Vec<String>,
    },
}

/// Motivo por el que un mensaje no se acepta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rechazo {
    /// No es JSON del esquema.
    Formato,
    /// Algún campo está fuera de sus límites.
    Limites,
    /// Pasa de 48 KiB.
    Tamano,
}

fn obra_valida(obra: &str) -> bool {
    obra.len() == 64
        && obra
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl MensajeLectura {
    /// Comprueba los límites antes de actuar.
    ///
    /// # Errors
    ///
    /// [`Rechazo::Limites`] si la obra, el locator, el progreso o la lista no son válidos.
    pub fn validar(&self) -> Result<(), Rechazo> {
        match self {
            Self::Posicion {
                obra,
                locator,
                progreso,
                ..
            } => {
                if obra_valida(obra)
                    && locator.is_object()
                    && progreso.is_finite()
                    && (0.0..=1.0).contains(progreso)
                {
                    Ok(())
                } else {
                    Err(Rechazo::Limites)
                }
            }
            Self::Solicitud { obras } => {
                if !obras.is_empty()
                    && obras.len() <= MAX_OBRAS
                    && obras.iter().all(|o| obra_valida(o))
                {
                    Ok(())
                } else {
                    Err(Rechazo::Limites)
                }
            }
        }
    }

    /// Cuerpo listo para `MeshCommand::Send`.
    ///
    /// # Errors
    ///
    /// Los de [`Self::validar`] y [`Rechazo::Tamano`] si pasa de 48 KiB.
    pub fn cuerpo(&self) -> Result<serde_json::Value, Rechazo> {
        self.validar()?;
        let bytes = serde_json::to_vec(self).map_err(|_| Rechazo::Formato)?;
        if bytes.len() > MAX_CUERPO {
            return Err(Rechazo::Tamano);
        }
        serde_json::to_value(self).map_err(|_| Rechazo::Formato)
    }

    /// Lee un cuerpo recibido por `MeshCommand::Receive`.
    ///
    /// # Errors
    ///
    /// [`Rechazo::Formato`], [`Rechazo::Tamano`] o [`Rechazo::Limites`].
    pub fn desde(cuerpo: &serde_json::Value) -> Result<Self, Rechazo> {
        let bytes = serde_json::to_vec(cuerpo).map_err(|_| Rechazo::Formato)?;
        if bytes.len() > MAX_CUERPO {
            return Err(Rechazo::Tamano);
        }
        let m: Self = serde_json::from_value(cuerpo.clone()).map_err(|_| Rechazo::Formato)?;
        m.validar()?;
        Ok(m)
    }
}

/// Si una posición remota debe sustituir a la local: gana la más reciente y, a igualdad de
/// fecha, la que va más adelante. Nunca retrocede por un reloj igual.
#[must_use]
pub fn gana_remota(local: Option<(u64, f64)>, remota: (u64, f64)) -> bool {
    match local {
        None => true,
        Some((t, p)) => remota.0 > t || (remota.0 == t && remota.1 > p),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const OBRA: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    #[test]
    fn el_vector_compartido_con_el_movil_se_codifica_igual() {
        let m = MensajeLectura::Posicion {
            obra: OBRA.to_owned(),
            locator: serde_json::json!({"href": "cap1.xhtml", "locations": {"totalProgression": 0.25}}),
            progreso: 0.25,
            actualizado: 1_766_300_000,
        };
        // El texto en el orden de campos del móvil; el cuerpo es el mismo JSON.
        let texto = serde_json::to_string(&m).unwrap();
        assert_eq!(
            m.cuerpo().unwrap(),
            serde_json::from_str::<serde_json::Value>(&texto).unwrap()
        );
        assert_eq!(
            texto,
            r#"{"t":"posicion","obra":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08","locator":{"href":"cap1.xhtml","locations":{"totalProgression":0.25}},"progreso":0.25,"actualizado":1766300000}"#
        );
        assert_eq!(
            MensajeLectura::desde(&serde_json::from_str(&texto).unwrap()).unwrap(),
            m
        );
    }

    #[test]
    fn se_rechazan_obras_progresos_y_campos_fuera_del_contrato() {
        let mal = |v: serde_json::Value| MensajeLectura::desde(&v).unwrap_err();
        assert_eq!(
            mal(
                serde_json::json!({"t":"posicion","obra":"ABC","locator":{},"progreso":0.1,"actualizado":1})
            ),
            Rechazo::Limites
        );
        assert_eq!(
            mal(
                serde_json::json!({"t":"posicion","obra":OBRA,"locator":{},"progreso":1.5,"actualizado":1})
            ),
            Rechazo::Limites
        );
        assert_eq!(
            mal(
                serde_json::json!({"t":"posicion","obra":OBRA,"locator":3,"progreso":0.1,"actualizado":1})
            ),
            Rechazo::Limites
        );
        assert_eq!(
            mal(
                serde_json::json!({"t":"posicion","obra":OBRA,"locator":{},"progreso":0.1,"actualizado":1,"x":1})
            ),
            Rechazo::Formato
        );
        assert_eq!(
            mal(serde_json::json!({"t":"solicitud","obras":[]})),
            Rechazo::Limites
        );
    }

    #[test]
    fn un_cuerpo_de_mas_de_48_kib_no_sale() {
        let m = MensajeLectura::Posicion {
            obra: OBRA.to_owned(),
            locator: serde_json::json!({"text": "x".repeat(MAX_CUERPO)}),
            progreso: 0.5,
            actualizado: 1,
        };
        assert_eq!(m.cuerpo().unwrap_err(), Rechazo::Tamano);
    }

    #[test]
    fn gana_la_posicion_mas_reciente_y_nunca_retrocede_con_el_mismo_reloj() {
        assert!(gana_remota(None, (1, 0.1)));
        assert!(gana_remota(Some((1, 0.9)), (2, 0.1)));
        assert!(!gana_remota(Some((2, 0.1)), (1, 0.9)));
        assert!(gana_remota(Some((2, 0.1)), (2, 0.2)));
        assert!(!gana_remota(Some((2, 0.2)), (2, 0.1)));
    }
}
