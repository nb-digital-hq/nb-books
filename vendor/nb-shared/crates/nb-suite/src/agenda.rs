//! Agenda de Vida unificada: los eventos con fecha que publica cada app, reunidos y
//! ordenados para mostrarlos en NB Hub y NB Hub Mobile.
//!
//! Cada app publica sus hitos (`Evento`) en `datos.agenda` de su instantánea del tablero,
//! con un UID estable bajo su propio dominio. La agenda vive solo dentro de NB Hub: no se
//! escribe ningún calendario en disco ni se sirve a clientes externos.

use serde::{Deserialize, Serialize};

use crate::tablero::Instantanea;

/// Hito con fecha publicado por una app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Evento {
    pub uid: String,
    pub app: String,
    pub titulo: String,
    #[serde(default)]
    pub descripcion: String,
    /// Inicio en segundos UNIX (UTC).
    pub inicio: u64,
    /// Fin opcional; si falta y `dia_completo`, dura un día.
    pub fin: Option<u64>,
    #[serde(default)]
    pub dia_completo: bool,
}

/// Eventos que se leen como mucho de cada instantánea: una app no puede inundar la agenda.
const MAXIMO_POR_APP: usize = 2000;
const DIA: u64 = 86_400;
/// Mayor retraso de un huso horario respecto a UTC (UTC−12).
const MARGEN_OESTE: u64 = 12 * 3600;

impl Evento {
    /// Cuándo deja de estar vigente: el fin declarado o el propio inicio si es un instante.
    ///
    /// Un evento de día completo llega a la medianoche UTC de su fecha local y dura al menos
    /// un día; esa fecha acaba hasta 12 h más tarde en los husos del oeste, así que se
    /// conserva ese margen. La interfaz, que conoce el huso, lo retira justo al acabar el día.
    fn termina(&self) -> u64 {
        if self.dia_completo {
            let dia = self.inicio.saturating_add(DIA);
            self.fin
                .map_or(dia, |f| f.max(dia))
                .saturating_add(MARGEN_OESTE)
        } else {
            self.fin.map_or(self.inicio, |f| f.max(self.inicio))
        }
    }

    /// Un evento bien formado de una app de la suite, con título y UID acotados.
    fn valido(&self) -> bool {
        !self.uid.is_empty()
            && self.uid.len() <= 200
            && self.app.starts_with("nb.")
            && !self.titulo.trim().is_empty()
            && self.titulo.len() <= 300
            && self.descripcion.len() <= 600
    }
}

/// Reúne los eventos `datos.agenda` de las instantáneas. Solo acepta los que declaran la
/// misma app que la instantánea que los publica: ninguna app escribe en nombre de otra.
#[must_use]
pub fn de_instantaneas(instantaneas: &[Instantanea]) -> Vec<Evento> {
    let mut eventos = vec![];
    for i in instantaneas {
        if let Some(lista) = i.datos.get("agenda").and_then(|a| a.as_array()) {
            eventos.extend(
                lista
                    .iter()
                    .take(MAXIMO_POR_APP)
                    .filter_map(|e| serde_json::from_value::<Evento>(e.clone()).ok())
                    .filter(|e| e.app == i.app),
            );
        }
    }
    eventos
}

/// Los próximos `limite` eventos vigentes en `ahora`, del más cercano al más lejano; a
/// igual inicio decide el UID, para que el orden no salte entre lecturas.
#[must_use]
pub fn proximos(eventos: Vec<Evento>, ahora: u64, limite: usize) -> Vec<Evento> {
    let mut v: Vec<Evento> = eventos
        .into_iter()
        .filter(|e| e.valido() && e.termina() > ahora)
        .collect();
    v.sort_by(|a, b| {
        a.inicio
            .cmp(&b.inicio)
            .then_with(|| a.app.cmp(&b.app))
            .then_with(|| a.uid.cmp(&b.uid))
    });
    v.dedup_by(|a, b| a.app == b.app && a.uid == b.uid);
    v.truncate(limite);
    v
}
