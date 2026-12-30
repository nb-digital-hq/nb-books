//! Lo que cada modelo tarda **en este equipo**, medido una vez y guardado.
//!
//! Contrato: `docs/architecture/ai/local-models.md`, sección 7.3.
//!
//! # Por qué se guarda
//!
//! Porque medir cuesta: cargar la voz neuronal y hacerle decir una frase son de seis a
//! quince segundos con el procesador ocupado. La medida vivía solo en memoria, así que
//! se repetía en cada sesión y cada vez que se abrían los ajustes de voz, y la
//! aplicación se notaba pesada justo al entrar. Lo que se mide es la máquina, y la
//! máquina no cambia entre dos aperturas.
//!
//! Se mide **al instalar el modelo** y, después, solo cuando la persona pulsa «Volver a
//! ejecutar la prueba de velocidad». Un modelo instalado antes de existir esto se mide
//! la primera vez que se usa.
//!
//! # Por qué un archivo y no la base
//!
//! Porque la base se copia y se restaura en otros equipos, y esto solo vale en este.
//! Aun así cada medida lleva la huella del equipo que la tomó: si se cambia el
//! procesador o la memoria se sigue enseñando, diciendo que ya no es de aquí.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Una medida tal como se guarda.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Medida {
    /// Lo medido. En una voz, los segundos que tarda por cada segundo de audio; en un
    /// modelo que genera, los segundos de una función de estudio; en uno de vectores,
    /// los milisegundos por fragmento.
    valor: f32,
    /// La revisión del modelo que se midió: otra revisión es otra medida.
    revision: String,
    /// Cuándo, en segundos desde 1970.
    cuando: i64,
    /// El equipo donde se tomó.
    equipo: String,
}

/// El resultado de una prueba de velocidad, para la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "SpeedTest")]
pub struct Prueba {
    /// Lo medido: ver [`Medida::valor`].
    pub value: f32,
    /// Cuándo se midió, en milisegundos desde 1970.
    #[ts(type = "number")]
    pub measured_at: i64,
    /// Si se midió en un equipo como el de ahora. Con `false`, la interfaz propone
    /// repetirla.
    pub same_machine: bool,
}

/// Las medidas de este equipo.
#[derive(Debug, Default)]
pub struct Medidas {
    /// Dónde se guardan. `None` las deja solo en memoria: es lo que usan las pruebas.
    ruta: Option<PathBuf>,
    todas: Mutex<BTreeMap<String, Medida>>,
}

impl Medidas {
    /// Las guardadas en `ruta`. Un archivo que falta o que no se entiende es no tener
    /// ninguna: se vuelve a medir.
    #[must_use]
    pub fn abrir(ruta: &Path) -> Arc<Self> {
        let todas = std::fs::read(ruta)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Arc::new(Self {
            ruta: Some(ruta.to_path_buf()),
            todas: Mutex::new(todas),
        })
    }

    /// Sin archivo detrás.
    #[must_use]
    pub fn en_memoria() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// La medida de un modelo con esa revisión, si se tomó.
    #[must_use]
    pub fn de(&self, modelo: &str, revision: &str) -> Option<Prueba> {
        let todas = self.todas.lock().unwrap_or_else(|p| p.into_inner());
        todas
            .get(modelo)
            .filter(|m| m.revision == revision)
            .map(|m| Prueba {
                value: m.valor,
                measured_at: m.cuando.saturating_mul(1_000),
                same_machine: m.equipo == equipo(),
            })
    }

    /// Guarda una medida, sustituyendo la que hubiera del mismo modelo.
    ///
    /// No poder escribirla no es un fallo de quien mide: vale hasta cerrar y la próxima
    /// vez se mide otra vez.
    pub fn apuntar(&self, modelo: &str, revision: &str, valor: f32) {
        if !valor.is_finite() || valor <= 0.0 {
            return;
        }
        let mut todas = self.todas.lock().unwrap_or_else(|p| p.into_inner());
        todas.insert(
            modelo.to_owned(),
            Medida {
                valor,
                revision: revision.to_owned(),
                cuando: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX)),
                equipo: equipo().to_owned(),
            },
        );
        if let Some(ruta) = &self.ruta {
            if escribir(ruta, &todas).is_err() {
                tracing::warn!("no se pudo guardar la prueba de velocidad");
            }
        }
    }
}

/// Escribe al lado y renombra: un corte a medias no deja un archivo roto.
fn escribir(ruta: &Path, todas: &BTreeMap<String, Medida>) -> std::io::Result<()> {
    let nuevo = ruta.with_extension("json.nuevo");
    std::fs::write(&nuevo, serde_json::to_vec_pretty(todas)?)?;
    std::fs::rename(&nuevo, ruta)
}

/// Qué equipo es este, para saber si una medida sigue siendo suya: el procesador, sus
/// hilos y los gibibytes de memoria. No sale de aquí ni se enseña.
fn equipo() -> &'static str {
    static EQUIPO: OnceLock<String> = OnceLock::new();
    EQUIPO.get_or_init(|| {
        let recursos = crate::ai::hardware::detectar();
        let memoria = recursos
            .memoria_total
            .map_or(0, |b| (b + (1 << 29)) / (1 << 30));
        format!("{} · {} · {memoria}", procesador(), recursos.nucleos)
    })
}

/// El nombre del procesador, o la arquitectura donde el sistema no lo da sin más.
fn procesador() -> String {
    let nombre = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|texto| {
                texto
                    .lines()
                    .find(|l| l.starts_with("model name"))
                    .and_then(|l| l.split_once(':'))
                    .map(|(_, nombre)| nombre.trim().to_owned())
            })
    } else {
        std::env::var("PROCESSOR_IDENTIFIER").ok()
    };
    nombre.unwrap_or_else(|| std::env::consts::ARCH.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporal(nombre: &str) -> PathBuf {
        std::env::temp_dir().join(format!("nb-medidas-{nombre}-{}.json", std::process::id()))
    }

    #[test]
    fn una_medida_sobrevive_a_cerrar_la_aplicacion() {
        let ruta = temporal("sobrevive");
        Medidas::abrir(&ruta).apuntar("voz", "r1", 1.5);

        let otra = Medidas::abrir(&ruta);
        let prueba = otra.de("voz", "r1").expect("se guardó");
        assert!((prueba.value - 1.5).abs() < f32::EPSILON);
        assert!(prueba.same_machine);
        assert!(prueba.measured_at > 0);
        let _ = std::fs::remove_file(ruta);
    }

    #[test]
    fn otra_revision_del_modelo_no_hereda_la_medida() {
        let medidas = Medidas::en_memoria();
        medidas.apuntar("voz", "r1", 1.5);
        assert!(medidas.de("voz", "r2").is_none());
        assert!(medidas.de("otra", "r1").is_none());
    }

    #[test]
    fn la_de_otro_equipo_se_ensena_diciendo_que_no_es_de_aqui() {
        let ruta = temporal("otro-equipo");
        std::fs::write(
            &ruta,
            r#"{"voz":{"valor":0.4,"revision":"r1","cuando":10,"equipo":"otro"}}"#,
        )
        .expect("se escribe");
        let prueba = Medidas::abrir(&ruta).de("voz", "r1").expect("está");
        assert!(!prueba.same_machine);
        assert_eq!(prueba.measured_at, 10_000);
        let _ = std::fs::remove_file(ruta);
    }

    #[test]
    fn un_archivo_roto_o_una_medida_absurda_no_cuentan() {
        let ruta = temporal("roto");
        std::fs::write(&ruta, "{esto no es").expect("se escribe");
        let medidas = Medidas::abrir(&ruta);
        assert!(medidas.de("voz", "r1").is_none());
        medidas.apuntar("voz", "r1", f32::NAN);
        medidas.apuntar("voz", "r1", 0.0);
        assert!(medidas.de("voz", "r1").is_none());
        let _ = std::fs::remove_file(ruta);
    }
}
