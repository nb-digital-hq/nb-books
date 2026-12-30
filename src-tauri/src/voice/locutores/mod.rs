//! Los locutores: voces naturales y ligeras, del mismo catálogo que las de NB Sound.
//!
//! Contrato: `docs/architecture/voice-services.md`, sección 5.5.
//!
//! # Por qué una cuarta forma de leer en voz alta
//!
//! Porque entre las otras no había una que sonara bien **y** fuera ligera. La de Kokoro
//! es la que mejor suena y en un equipo modesto tarda más de lo que dura lo que dice; la
//! de un servicio es lo mismo en otro equipo, y manda el texto fuera; la del sistema es
//! buena en Windows y en Linux suele ser un sintetizador de hace décadas. Un locutor pesa
//! unos sesenta megabytes, va muy por delante de lo que se escucha y no sale del equipo.
//!
//! # Las que ya bajó NB Sound no se bajan otra vez
//!
//! Los modelos de la suite viven en carpetas hermanas, una por aplicación. Una voz que
//! esté entera en la de NB Sound se usa desde allí, **solo leyéndola**: NB Books no la
//! mueve ni la borra, porque no es suya.

pub mod catalogo;
pub mod estilo;
mod extranjero;
pub mod fonemas;
pub mod libro;
pub mod motor;
mod numeros;
mod ritmo;
mod texto;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

use serde::Serialize;
use ts_rs::TS;

use catalogo::{Genero, Locutor, LOCUTORES};
use estilo::Estilo;

use super::neuronal::{Sintetizador, Sonido, VozNeuronal, INACTIVIDAD};
use crate::ai::instalacion::{self, Instalable};
use crate::ai::presupuesto::Presupuesto;
use crate::error::{NbError, NbResult};
use crate::medidas::{Medidas, Prueba};

/// Un locutor, para la interfaz.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "Announcer")]
pub struct VistaDeLocutor {
    /// Con el que se instala y con el que se pide.
    pub id: &'static str,
    pub name: &'static str,
    /// Si suena de mujer; si no, de hombre.
    pub woman: bool,
    /// Etiqueta BCP-47 con su región: de ahí sale el acento que se enseña.
    pub language: &'static str,
    pub installed: bool,
    /// Si la que se usa es la que bajó NB Sound: aquí no se puede quitar.
    pub shared: bool,
    #[ts(type = "number")]
    pub download_bytes: u64,
    /// La licencia de sus datos y a quién se nombra.
    pub licence: &'static str,
    pub credit: &'static str,
    /// La prueba de velocidad de este equipo, si ya se hizo.
    pub speed: Option<Prueba>,
}

/// Los locutores y si este equipo los puede ejecutar.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "Announcers")]
pub struct VistaDeLocutores {
    /// Si esta instalación trae el motor. Sin él no se ofrece descargar nada.
    pub supported: bool,
    /// Quién publica las voces y de dónde se bajan, que se dice antes de descargar.
    pub author: &'static str,
    pub host: &'static str,
    /// Cota: el catálogo, compilado en el binario.
    pub voices: Vec<VistaDeLocutor>,
}

struct Cargada {
    voz: motor::Voz,
    uso: Instant,
}

/// Qué locutor lee cada idioma y si son ellos quienes leen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Eleccion {
    /// Si el origen de voz elegido en Ajustes son los locutores.
    pub leen: bool,
    /// Idioma base (`es`) y el identificador de su locutor. Es la preferencia
    /// `announcer_voices`.
    pub por_idioma: BTreeMap<String, String>,
}

impl Eleccion {
    /// La guardada. Lo que no se entienda es como no haber elegido.
    #[must_use]
    pub fn leer(leen: bool, guardado: &str) -> Self {
        Self {
            leen,
            por_idioma: serde_json::from_str(guardado).unwrap_or_default(),
        }
    }
}

/// `es` de `es-MX`.
fn idioma_base(etiqueta: &str) -> String {
    etiqueta
        .trim()
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_lowercase()
}

/// Los locutores como proveedor: uno cargado a la vez, y se suelta sin uso.
pub struct Locutores {
    yo: Weak<Self>,
    /// La carpeta de modelos de NB Books.
    modelos: PathBuf,
    /// La de NB Sound, si la suite comparte carpeta.
    hermana: Option<PathBuf>,
    presupuesto: Mutex<Presupuesto>,
    estilo: Mutex<Estilo>,
    eleccion: Mutex<Eleccion>,
    /// El cerrojo es también el turno: quien sintetiza lo tiene.
    cargada: Mutex<Option<Cargada>>,
    medidas: Arc<Medidas>,
}

/// La frase con la que se mide, de unos tres segundos y en el idioma de cada voz.
fn calibracion(locutor: &Locutor) -> &'static str {
    match locutor.dialecto.idioma() {
        "en" => "The printing press reached the city and the work was shared.",
        "pt" => "A imprensa chegou à cidade e o trabalho foi repartido.",
        _ => "La imprenta llegó a Sevilla y el trabajo se reparte.",
    }
}

impl Locutores {
    /// Prepara el proveedor. **No carga nada.**
    #[must_use]
    pub fn nuevos(modelos: &Path, presupuesto: Presupuesto, medidas: Arc<Medidas>) -> Arc<Self> {
        let hermana = modelos
            .file_name()
            .filter(|n| *n == "nb.books")
            .and_then(|_| modelos.parent())
            .map(|suite| suite.join("nb.sound"));
        Arc::new_cyclic(|yo| Self {
            yo: yo.clone(),
            modelos: modelos.to_path_buf(),
            hermana,
            presupuesto: Mutex::new(presupuesto),
            estilo: Mutex::new(Estilo::default()),
            eleccion: Mutex::new(Eleccion::default()),
            cargada: Mutex::new(None),
            medidas,
        })
    }

    /// Dónde está una voz entera: aquí o en NB Sound.
    fn carpeta(&self, locutor: &Locutor) -> Option<PathBuf> {
        std::iter::once(&self.modelos)
            .chain(self.hermana.as_ref())
            .find(|raiz| instalacion::instalado(raiz, locutor))
            .map(|raiz| instalacion::carpeta(raiz, locutor))
    }

    #[must_use]
    pub fn instalado(&self, locutor: &Locutor) -> bool {
        self.carpeta(locutor).is_some()
    }

    /// El que lee un texto en `idioma`: el elegido para él, uno de su mismo país, uno de
    /// su idioma y, si no hay ninguno, el primero instalado. Es la misma regla con la que
    /// elige la interfaz (`src/lib/voz/eleccion.ts`).
    #[must_use]
    pub fn para(&self, idioma: Option<&str>) -> Option<&'static Locutor> {
        let etiqueta = idioma.unwrap_or_default().trim().replace('_', "-");
        let base = idioma_base(&etiqueta);
        let elegido = self
            .eleccion
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .por_idioma
            .get(&base)
            .and_then(|id| catalogo::locutor(id));
        let instalados = || LOCUTORES.iter().filter(|l| self.instalado(l));
        elegido
            .filter(|l| self.instalado(l))
            .or_else(|| instalados().find(|l| l.idioma().eq_ignore_ascii_case(&etiqueta)))
            .or_else(|| instalados().find(|l| l.dialecto.idioma() == base))
            .or_else(|| instalados().next())
    }

    /// Cambia quién lee cada idioma, y si leen ellos.
    pub fn con_eleccion(&self, nueva: Eleccion) {
        *self.eleccion.lock().unwrap_or_else(|p| p.into_inner()) = nueva;
    }

    fn leen(&self) -> bool {
        self.eleccion.lock().unwrap_or_else(|p| p.into_inner()).leen
    }

    /// Cambia los hilos y el tope de memoria. Se suelta lo cargado para que valgan ya.
    pub fn aplicar(&self, nuevo: Presupuesto) {
        *self.presupuesto.lock().unwrap_or_else(|p| p.into_inner()) = nuevo;
        self.soltar();
    }

    /// Cambia cómo leen.
    pub fn con_estilo(&self, nuevo: Estilo) {
        *self.estilo.lock().unwrap_or_else(|p| p.into_inner()) = nuevo;
    }

    /// Suelta la voz cargada, si nadie la está usando. Antes de borrar sus archivos: en
    /// Windows no se puede borrar lo que está abierto.
    pub fn soltar(&self) {
        if let Ok(mut cargada) = self.cargada.try_lock() {
            *cargada = None;
        }
    }

    fn estilo(&self) -> Estilo {
        *self.estilo.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn prueba(&self, locutor: &Locutor) -> Option<Prueba> {
        self.medidas.de(locutor.id, catalogo::REVISION)
    }

    /// La vista para la interfaz. No carga nada.
    #[must_use]
    pub fn vista(&self) -> VistaDeLocutores {
        let voices = LOCUTORES
            .iter()
            .map(|l| {
                let propia = instalacion::instalado(&self.modelos, l);
                let installed = propia || self.instalado(l);
                VistaDeLocutor {
                    id: l.id,
                    name: l.nombre,
                    woman: l.genero == Genero::Mujer,
                    language: l.idioma(),
                    installed,
                    shared: installed && !propia,
                    download_bytes: l.disco(),
                    licence: l.licencia,
                    credit: l.atribucion,
                    speed: self.prueba(l),
                }
            })
            .collect();
        VistaDeLocutores {
            supported: motor::disponible(),
            author: catalogo::AUTOR,
            host: crate::ai::catalogo::ANFITRION,
            voices,
        }
    }

    /// Hace algo con la voz cargada, cargándola si no era la que estaba.
    fn con_voz<T>(
        &self,
        locutor: &'static Locutor,
        hacer: impl FnOnce(&mut motor::Voz) -> NbResult<T>,
    ) -> NbResult<T> {
        let carpeta = self.carpeta(locutor).ok_or(NbError::ComponentUnavailable)?;
        let mut cargada = self.cargada.lock().unwrap_or_else(|p| p.into_inner());
        if cargada
            .as_ref()
            .is_none_or(|c| c.voz.locutor().id != locutor.id)
        {
            // Se suelta antes de traer la otra: no se quedan las dos.
            *cargada = None;
            let hilos = self
                .presupuesto
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .hilos;
            let inicio = Instant::now();
            let voz = motor::Voz::cargar(locutor, &carpeta, hilos)?;
            tracing::info!(
                voz = locutor.id,
                ms = inicio.elapsed().as_millis(),
                "locutor cargado"
            );
            *cargada = Some(Cargada {
                voz,
                uso: Instant::now(),
            });
            self.vigilar();
        }
        let actual = cargada.as_mut().ok_or(NbError::Internal)?;
        // Un pánico de aquí dentro no sale de aquí: ver `neuronal::VozNeuronal::decir`.
        let hecho =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| hacer(&mut actual.voz)))
                .unwrap_or_else(|_| {
                    tracing::error!("un locutor entró en pánico al decir un texto");
                    Err(NbError::Internal)
                });
        actual.uso = Instant::now();
        hecho
    }

    /// Ejecuta la prueba de velocidad de un locutor y la guarda.
    ///
    /// # Errors
    ///
    /// [`NbError::ComponentUnavailable`] si no está instalado, y los de la síntesis.
    pub fn medir(&self, locutor: &'static Locutor) -> NbResult<Prueba> {
        let factor = self.con_voz(locutor, |voz| {
            // La primera pasada paga reservar memoria: cuenta la mejor.
            let mut mejor = f32::INFINITY;
            for _ in 0..3 {
                let reloj = Instant::now();
                let muestras = voz.decir(calibracion(locutor), 1.0, Estilo::default())?;
                #[allow(clippy::cast_precision_loss)]
                let dura = muestras.len() as f32 / motor::MUESTREO as f32;
                if dura > 0.0 {
                    mejor = mejor.min(reloj.elapsed().as_secs_f32() / dura);
                }
            }
            Ok(mejor)
        })?;
        self.medidas.apuntar(locutor.id, catalogo::REVISION, factor);
        tracing::info!(
            voz = locutor.id,
            factor,
            "prueba de velocidad de un locutor"
        );
        self.prueba(locutor).ok_or(NbError::Internal)
    }

    /// Dice un texto con un locutor.
    ///
    /// # Errors
    ///
    /// [`NbError::ComponentUnavailable`] si no está instalado, y los de la síntesis.
    pub fn decir(
        &self,
        locutor: &'static Locutor,
        texto: &str,
        velocidad: f32,
    ) -> NbResult<Sonido> {
        let estilo = self.estilo();
        let muestras = if texto.trim().is_empty() {
            Vec::new()
        } else {
            self.con_voz(locutor, |voz| voz.decir(texto, velocidad, estilo))?
        };
        Ok(Sonido {
            muestras,
            muestreo: motor::MUESTREO,
        })
    }

    /// Dice un texto y lo deja en la caché, con la misma regla que la voz neuronal: el
    /// nombre sale de la petición, y pedir lo mismo no vuelve a sintetizarlo.
    fn a_archivo(
        &self,
        locutor: &'static Locutor,
        carpeta: &Path,
        texto: &str,
        velocidad: f32,
    ) -> NbResult<PathBuf> {
        let huella = crate::library::hash_reader(
            format!(
                "{}|{}|{velocidad}|{}|{}",
                locutor.id,
                catalogo::REVISION,
                self.estilo().clave(),
                texto.trim()
            )
            .as_bytes(),
        )?;
        let archivo = carpeta.join(format!("{}.opus", huella.0.as_str().replace(':', "-")));
        if !archivo.is_file() {
            let sonido = self.decir(locutor, texto, velocidad)?;
            super::audio::escribir_opus(&archivo, &sonido.muestras, sonido.muestreo)?;
        }
        Ok(archivo)
    }

    /// Suelta la voz si lleva su periodo sin usarse. Ver `neuronal::VozNeuronal::vigilar`.
    fn vigilar(&self) {
        let debil = Weak::clone(&self.yo);
        let _ = std::thread::Builder::new()
            .name("nb-locutor-inactividad".to_owned())
            .spawn(move || loop {
                std::thread::sleep(INACTIVIDAD / 4);
                let Some(yo) = debil.upgrade() else {
                    return;
                };
                let Ok(mut cargada) = yo.cargada.try_lock() else {
                    continue;
                };
                if cargada
                    .as_ref()
                    .is_none_or(|c| c.uso.elapsed() >= INACTIVIDAD)
                {
                    *cargada = None;
                    return;
                }
            });
    }
}

/// Las voces que se calculan en este equipo, detrás de un solo contrato: la neuronal y
/// los locutores. **La voz pedida dice cuál**, así que preparar un audiolibro, oír una
/// muestra y leer en directo no saben que son dos.
pub struct Voces {
    pub neuronal: Arc<VozNeuronal>,
    pub locutores: Arc<Locutores>,
}

impl Voces {
    /// Ejecuta la prueba de velocidad de una voz por su identificador de catálogo.
    /// `None` si no es de ninguna.
    #[must_use]
    pub fn medir(&self, id: &str) -> Option<NbResult<Prueba>> {
        if id == self.neuronal.modelo().id {
            return Some(self.neuronal.medir());
        }
        catalogo::locutor(id).map(|l| self.locutores.medir(l))
    }

    /// El locutor que corresponde a lo pedido, o `None` si le toca a la neuronal.
    fn locutor(&self, voz: Option<&str>) -> Option<&'static Locutor> {
        match voz {
            Some(id) => catalogo::locutor(id),
            None => self.locutor_para(None),
        }
    }

    /// El locutor que lee un idioma sin que se pida una voz: si leen ellos, o si la
    /// neuronal no está instalada.
    fn locutor_para(&self, idioma: Option<&str>) -> Option<&'static Locutor> {
        (self.locutores.leen() || !self.neuronal.instalada())
            .then(|| self.locutores.para(idioma))
            .flatten()
    }
}

impl Sintetizador for Voces {
    fn instalada(&self, voz: Option<&str>) -> bool {
        self.locutor(voz).map_or_else(
            || self.neuronal.instalada(),
            |l| self.locutores.instalado(l),
        )
    }
    fn revision(&self, voz: Option<&str>) -> &'static str {
        self.locutor(voz)
            .map_or_else(|| self.neuronal.modelo().revision, |_| catalogo::REVISION)
    }
    fn elegir(&self, voz: Option<&str>, idioma: Option<&str>) -> String {
        // Una voz que no es de ninguna de las dos —la del sistema, guardada de antes— no
        // se le puede pedir a nadie: se lee con la que toca.
        let pedida = voz.filter(|id| {
            catalogo::locutor(id).is_some_and(|l| self.locutores.instalado(l))
                || self.neuronal.modelo().voces.iter().any(|v| v.id == *id)
        });
        match pedida {
            Some(id) => id.to_owned(),
            None => self
                .locutor_para(idioma)
                .map_or_else(|| self.neuronal.elegir(None, idioma), |l| l.id.to_owned()),
        }
    }
    fn factor_medido(&self, voz: Option<&str>) -> Option<f32> {
        self.locutor(voz).map_or_else(
            || self.neuronal.factor_medido(),
            |l| self.locutores.prueba(l).map(|p| p.value),
        )
    }
    fn sintetizar(&self, texto: &str, voz: Option<&str>, velocidad: f32) -> NbResult<Sonido> {
        match self.locutor(voz) {
            Some(l) => self.locutores.decir(l, texto, velocidad),
            None => self.neuronal.sintetizar(texto, voz, velocidad),
        }
    }
    fn sintetizar_a_archivo(
        &self,
        carpeta: &Path,
        texto: &str,
        voz: Option<&str>,
        velocidad: f32,
    ) -> NbResult<PathBuf> {
        match self.locutor(voz) {
            Some(l) => self.locutores.a_archivo(l, carpeta, texto, velocidad),
            None => self
                .neuronal
                .sintetizar_a_archivo(carpeta, texto, voz, velocidad),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raiz(nombre: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("nb-locutores-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        r
    }

    /// Deja los archivos de una voz con su tamaño y sin contenido.
    fn poner(modelos: &Path, locutor: &Locutor) {
        let carpeta = instalacion::carpeta(modelos, locutor);
        std::fs::create_dir_all(&carpeta).expect("carpeta");
        for a in locutor.archivos() {
            std::fs::File::create(carpeta.join(a.nombre))
                .and_then(|f| f.set_len(a.bytes))
                .expect("archivo");
        }
    }

    #[test]
    fn la_voz_que_bajo_nb_sound_se_usa_y_no_es_nuestra() {
        let suite = raiz("hermana");
        let (books, sound) = (suite.join("nb.books"), suite.join("nb.sound"));
        poner(&sound, &LOCUTORES[0]);
        poner(&books, &LOCUTORES[1]);
        let locutores =
            Locutores::nuevos(&books, Presupuesto::de_fabrica(4), Medidas::en_memoria());

        let vista = locutores.vista();
        assert!(vista.voices[0].installed && vista.voices[0].shared);
        assert!(vista.voices[1].installed && !vista.voices[1].shared);
        assert!(!vista.voices[2].installed && !vista.voices[2].shared);
        let _ = std::fs::remove_dir_all(suite);
    }

    #[test]
    fn fuera_de_la_carpeta_de_la_suite_no_se_mira_al_lado() {
        let suelta = raiz("suelta");
        poner(&suelta.join("nb.sound"), &LOCUTORES[0]);
        let locutores = Locutores::nuevos(
            &suelta.join("modelos"),
            Presupuesto::de_fabrica(4),
            Medidas::en_memoria(),
        );
        assert!(!locutores.instalado(&LOCUTORES[0]));
        let _ = std::fs::remove_dir_all(suelta);
    }

    #[test]
    fn la_voz_pedida_decide_quien_habla() {
        let suite = raiz("quien");
        let books = suite.join("nb.books");
        poner(&books, &LOCUTORES[0]);
        let presupuesto = Presupuesto::de_fabrica(4);
        let voces = Voces {
            neuronal: VozNeuronal::nueva(&books, presupuesto),
            locutores: Locutores::nuevos(&books, presupuesto, Medidas::en_memoria()),
        };
        assert!(voces.instalada(Some(LOCUTORES[0].id)));
        assert!(!voces.instalada(Some(LOCUTORES[1].id)));
        assert!(!voces.instalada(Some("ef_dora")));
        assert_eq!(voces.revision(Some(LOCUTORES[0].id)), catalogo::REVISION);
        // Sin la neuronal, lo que haya.
        assert_eq!(voces.elegir(None, None), LOCUTORES[0].id);
        assert_eq!(voces.elegir(Some("ef_dora"), None), "ef_dora");
        // Una voz del sistema o una que se quitó no se le puede pedir a nadie.
        assert_eq!(voces.elegir(Some("Afrikaans"), None), LOCUTORES[0].id);
        assert_eq!(voces.elegir(Some(LOCUTORES[1].id), None), LOCUTORES[0].id);
        let _ = std::fs::remove_dir_all(suite);
    }

    #[test]
    fn cada_libro_lo_lee_alguien_de_su_idioma() {
        let suite = raiz("idiomas");
        let books = suite.join("nb.books");
        let id = |etiqueta: &str| {
            LOCUTORES
                .iter()
                .filter(|l| l.idioma() == etiqueta)
                .map(|l| l.id)
                .collect::<Vec<_>>()
        };
        let (es, mx, br) = (id("es-ES"), id("es-MX"), id("pt-BR"));
        for l in LOCUTORES
            .iter()
            .filter(|l| [es[0], es[1], mx[0], br[0]].contains(&l.id))
        {
            poner(&books, l);
        }
        let locutores =
            Locutores::nuevos(&books, Presupuesto::de_fabrica(4), Medidas::en_memoria());
        let lee = |idioma| locutores.para(idioma).map(|l| l.id);

        assert_eq!(lee(Some("es-MX")), Some(mx[0]));
        assert_eq!(lee(Some("es_mx")), Some(mx[0]));
        assert_eq!(lee(Some("es")), Some(es[0]));
        // De Portugal no hay ninguno: antes uno de Brasil que uno en español.
        assert_eq!(lee(Some("pt-PT")), Some(br[0]));
        assert_eq!(lee(None), Some(es[0]));

        let guardada = format!(r#"{{"es":"{}","pt":"voz-que-no-existe"}}"#, es[1]);
        locutores.con_eleccion(Eleccion::leer(true, &guardada));
        assert_eq!(lee(Some("es-MX")), Some(es[1]));
        assert_eq!(lee(Some("pt")), Some(br[0]));
        assert_eq!(Eleccion::leer(true, "{mal").por_idioma.len(), 0);
        let _ = std::fs::remove_dir_all(suite);
    }
}
