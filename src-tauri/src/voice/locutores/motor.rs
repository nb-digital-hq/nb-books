//! La ejecución de una voz: ONNX Runtime, del texto a las muestras.
//!
//! La biblioteca nativa viaja con la aplicación y se carga la primera vez que alguien
//! escucha a un locutor. Sin ella la aplicación arranca igual y los locutores dicen que
//! no están disponibles en este equipo.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use ort::environment::Environment;
use ort::session::builder::GraphOptimizationLevel;
use ort::session::{Session, SessionInputValue};
use ort::value::Tensor;
use serde::Deserialize;

use super::catalogo::{Locutor, DICCIONARIO, MODELO, TABLA};
use super::estilo::Estilo;
use super::fonemas::{self, Diccionario};
use super::libro;
use crate::error::{NbError, NbResult};

/// Muestras por segundo de lo que se entrega: las de la voz neuronal, para que lo
/// preparado con una y con otra se guarde igual.
pub const MUESTREO: u32 = crate::voice::kokoro::MUESTREO;

/// Variable con la que las pruebas dicen dónde está la biblioteca.
const RUTA_DE_PRUEBA: &str = "NB_ONNXRUNTIME";

/// Dónde puede estar la biblioteca, por orden: al lado del ejecutable y en las carpetas
/// de recursos de cada formato de paquete. Las mismas que el motor de PDF.
fn candidatas() -> Vec<PathBuf> {
    let nombre = if cfg!(target_os = "windows") {
        "onnxruntime.dll"
    } else if cfg!(target_os = "macos") {
        "libonnxruntime.dylib"
    } else {
        "libonnxruntime.so"
    };
    if let Some(ruta) = std::env::var_os(RUTA_DE_PRUEBA) {
        return vec![PathBuf::from(ruta)];
    }
    let mut rutas = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        rutas.push(dir.join(nombre));
        rutas.push(dir.join("../lib/NB Books").join(nombre));
        rutas.push(dir.join("../Resources").join(nombre));
    }
    // En desarrollo, donde la deja `scripts/fetch-onnxruntime.mjs`.
    #[cfg(debug_assertions)]
    rutas.push(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("vendor/onnxruntime")
            .join(nombre),
    );
    rutas
}

/// La biblioteca, si esta instalación la trae.
fn biblioteca() -> Option<PathBuf> {
    candidatas().into_iter().find(|r| r.is_file())
}

/// Si esta instalación puede ejecutar locutores. No carga nada.
#[must_use]
pub fn disponible() -> bool {
    biblioteca().is_some()
}

/// El entorno de ONNX Runtime, cargado la primera vez. Solo se recuerda el que cargó:
/// un fallo se vuelve a intentar.
fn entorno() -> NbResult<&'static Environment> {
    static ENTORNO: OnceLock<Environment> = OnceLock::new();
    static CARGANDO: Mutex<()> = Mutex::new(());
    if let Some(e) = ENTORNO.get() {
        return Ok(e);
    }
    let _turno = CARGANDO.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(e) = ENTORNO.get() {
        return Ok(e);
    }
    let ruta = biblioteca().ok_or(NbError::ComponentUnavailable)?;
    match ort::init_from(ruta).map(|b| b.with_name("nb-books").with_telemetry(false).build()) {
        Ok(Ok(e)) => Ok(ENTORNO.get_or_init(|| e)),
        _ => {
            tracing::error!("no se pudo cargar ONNX Runtime");
            Err(NbError::ComponentUnavailable)
        }
    }
}

#[derive(Deserialize)]
struct Configuracion {
    audio: Audio,
    phoneme_id_map: HashMap<String, Vec<i64>>,
    #[serde(default)]
    inference: Inferencia,
}

#[derive(Deserialize)]
struct Audio {
    sample_rate: u32,
}

/// Los valores con los que la voz se entrenó para sonar.
#[derive(Deserialize)]
#[serde(default)]
struct Inferencia {
    noise_scale: f32,
    length_scale: f32,
    noise_w: f32,
}

impl Default for Inferencia {
    fn default() -> Self {
        Self {
            noise_scale: 0.667,
            length_scale: 1.0,
            noise_w: 0.8,
        }
    }
}

/// Una voz cargada y lista para hablar.
pub struct Voz {
    locutor: &'static Locutor,
    sesion: Session,
    tabla: HashMap<String, Vec<i64>>,
    tasa: u32,
    inferencia: Inferencia,
    con_hablante: bool,
    diccionario: Option<Diccionario>,
}

/// Cualquier fallo del motor, sin su texto: puede llevar rutas del usuario.
fn fallo<E>(_: E) -> NbError {
    NbError::Internal
}

impl Voz {
    /// Carga la voz de su carpeta.
    ///
    /// # Errors
    ///
    /// - [`NbError::ComponentUnavailable`] si falta la biblioteca.
    /// - [`NbError::DocumentCorrupted`] si sus archivos no se dejan leer.
    pub fn cargar(locutor: &'static Locutor, carpeta: &Path, hilos: usize) -> NbResult<Self> {
        let roto = |_| NbError::DocumentCorrupted;
        let conf: Configuracion = serde_json::from_slice(
            &std::fs::read(carpeta.join(TABLA)).map_err(|_| NbError::DocumentCorrupted)?,
        )
        .map_err(|_| NbError::DocumentCorrupted)?;
        let sesion = Session::builder(entorno()?)
            .map_err(fallo)?
            .with_intra_threads(hilos.max(1))
            .map_err(fallo)?
            // Optimizar el grafo al cargar cuesta más de medio segundo antes de la primera
            // palabra y en estas voces no gana nada al hablar: medido el 2026-12-28, 0,80 s
            // con todo y 0,23 s sin nada, con el mismo factor de tiempo real.
            .with_optimization_level(GraphOptimizationLevel::Disable)
            .map_err(fallo)?
            // Sin esperas activas: entre frase y frase, los hilos no gastan.
            .with_intra_op_spinning(false)
            .map_err(fallo)?
            .commit_from_file(carpeta.join(MODELO))
            .map_err(|e: ort::Error| roto(e))?;
        let con_hablante = sesion.inputs().iter().any(|i| i.name() == "sid");
        let diccionario = locutor.idioma().starts_with("en").then(|| {
            std::fs::read_to_string(carpeta.join(DICCIONARIO))
                .map(|t| Diccionario::leer(&t))
                .unwrap_or_default()
        });
        Ok(Self {
            locutor,
            sesion,
            tabla: conf.phoneme_id_map,
            tasa: conf.audio.sample_rate.max(8_000),
            inferencia: conf.inference,
            con_hablante,
            diccionario,
        })
    }

    #[must_use]
    pub const fn locutor(&self) -> &'static Locutor {
        self.locutor
    }

    /// Dice un texto y devuelve muestras mono a [`MUESTREO`], con la pausa que pide su
    /// último signo.
    ///
    /// Un texto sin nada que decir devuelve silencio y no error: ver
    /// [`crate::voice::neuronal::VozNeuronal::sintetizar`].
    ///
    /// # Errors
    ///
    /// [`NbError::Internal`] si el modelo falla.
    pub fn decir(&mut self, texto: &str, velocidad: f32, estilo: Estilo) -> NbResult<Vec<f32>> {
        let velocidad = velocidad.clamp(0.4, 3.0);
        let texto = libro::preparar(texto, self.locutor.dialecto);
        let mut salida = Vec::new();
        // Frase a frase: las largas degradan la entonación de estos modelos.
        for frase in frases(&texto) {
            let hablado = self.frase(&frase, velocidad, estilo)?;
            if hablado.is_empty() {
                continue;
            }
            salida.extend_from_slice(recortar_silencio(&hablado, self.tasa));
            let pausa = pausa_tras(&frase) * estilo.pausas() / velocidad;
            #[allow(
                clippy::cast_precision_loss,
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss
            )]
            let silencio = (pausa * self.tasa as f32) as usize;
            salida.extend(std::iter::repeat_n(0.0, silencio));
        }
        nivelar(&mut salida);
        Ok(remuestrear(
            &salida,
            f64::from(self.tasa) * f64::from(estilo.tono()),
            f64::from(MUESTREO),
        ))
    }

    fn frase(&mut self, frase: &str, velocidad: f32, estilo: Estilo) -> NbResult<Vec<f32>> {
        let fonemas = fonemas::fonemas(frase, self.locutor.dialecto, self.diccionario.as_ref());
        let ids = fonemas::identificadores(&fonemas, &self.tabla);
        // Solo principio y fin: no había nada que decir.
        if ids.len() <= 3 {
            return Ok(Vec::new());
        }
        let largo = ids.len();
        #[allow(clippy::cast_possible_wrap)]
        let largo_i64 = largo as i64;
        // Subir el tono acelera la onda al remuestrear: se dice más despacio en la misma
        // medida y la frase dura lo mismo.
        let escalas = vec![
            self.inferencia.noise_scale * estilo.viveza(),
            self.inferencia.length_scale * estilo.tono() / velocidad,
            self.inferencia.noise_w * estilo.viveza(),
        ];
        let mut entradas: Vec<(Cow<'_, str>, SessionInputValue<'_>)> = vec![
            (
                "input".into(),
                Tensor::from_array(([1usize, largo], ids))
                    .map_err(fallo)?
                    .into(),
            ),
            (
                "input_lengths".into(),
                Tensor::from_array(([1usize], vec![largo_i64]))
                    .map_err(fallo)?
                    .into(),
            ),
            (
                "scales".into(),
                Tensor::from_array(([3usize], escalas))
                    .map_err(fallo)?
                    .into(),
            ),
        ];
        if self.con_hablante {
            let hablante = vec![self.locutor.hablante.unwrap_or(0)];
            entradas.push((
                "sid".into(),
                Tensor::from_array(([1usize], hablante))
                    .map_err(fallo)?
                    .into(),
            ));
        }
        let salidas = self.sesion.run(entradas).map_err(fallo)?;
        let (_, audio) = salidas[0].try_extract_tensor::<f32>().map_err(fallo)?;
        Ok(audio.to_vec())
    }
}

/// Cuánto se calla después de una frase, en segundos: lo que haría quien lee.
fn pausa_tras(frase: &str) -> f32 {
    match frase.chars().last() {
        Some('.' | '!' | '?') => 0.34,
        Some(',') => 0.14,
        Some(';' | ':') => 0.22,
        // Sin signo: un título o un verso.
        _ => 0.45,
    }
}

/// Parte por la puntuación final, sin perder los signos.
///
/// La acotación de un diálogo va con lo que se dijo: «¿Quién vive ahí? —preguntó» es una
/// sola frase, y suelta, de dos palabras, la voz la atropella.
fn frases(texto: &str) -> Vec<String> {
    let mut salida: Vec<String> = Vec::new();
    for trozo in texto.split_inclusive(['.', '?', '!']) {
        let trozo = trozo.trim();
        let Some(primera) = trozo.chars().find(|c| c.is_alphanumeric()) else {
            continue;
        };
        match salida.last_mut() {
            Some(anterior) if primera.is_lowercase() && !anterior.ends_with('.') => {
                anterior.push(' ');
                anterior.push_str(trozo);
            }
            _ => salida.push(trozo.to_owned()),
        }
    }
    salida
}

/// Quita el silencio de los bordes, con treinta milisegundos de margen para no comerse el
/// ataque ni la caída de la voz.
fn recortar_silencio(muestras: &[f32], tasa: u32) -> &[f32] {
    const UMBRAL: f32 = 0.01;
    let margen = tasa as usize * 3 / 100;
    let (Some(desde), Some(hasta)) = (
        muestras.iter().position(|x| x.abs() > UMBRAL),
        muestras.iter().rposition(|x| x.abs() > UMBRAL),
    ) else {
        return muestras;
    };
    &muestras[desde.saturating_sub(margen)..(hasta + margen + 1).min(muestras.len())]
}

/// El nivel eficaz al que se lleva la voz: unos −19 dBFS, cómodo para horas de escucha.
const NIVEL: f32 = 0.112;
/// Desde aquí los picos se redondean en vez de recortarse.
const RODILLA: f32 = 0.8;
const TECHO: f32 = 0.97;

/// Lleva la voz a un nivel fijo, midiendo solo donde hay voz, y redondea los picos: cada
/// voz sale con el suyo y todas deben oírse igual de claras.
fn nivelar(muestras: &mut [f32]) {
    const VENTANA: usize = 480;
    // Por debajo de −45 dBFS es silencio o respiración: no cuenta.
    const PUERTA: f32 = 0.0056 * 0.0056;
    let (mut energia, mut cuantas) = (0.0_f32, 0.0_f32);
    for tramo in muestras.chunks(VENTANA) {
        #[allow(clippy::cast_precision_loss)]
        let media = tramo.iter().map(|x| x * x).sum::<f32>() / tramo.len() as f32;
        if media > PUERTA {
            energia += media;
            cuantas += 1.0;
        }
    }
    if cuantas == 0.0 {
        return;
    }
    let ganancia = (NIVEL / (energia / cuantas).sqrt()).clamp(0.1, 30.0);
    let margen = TECHO - RODILLA;
    for x in muestras {
        let y = *x * ganancia;
        *x = if y.abs() <= RODILLA {
            y
        } else {
            y.signum() * (RODILLA + margen * ((y.abs() - RODILLA) / margen).tanh())
        };
    }
}

/// Cambia el ritmo de muestreo con un seno cardinal en ventana: sin él, los agudos que no
/// caben en la salida vuelven doblados como un silbido.
fn remuestrear(entrada: &[f32], de: f64, a: f64) -> Vec<f32> {
    const LADO: i64 = 16;
    if entrada.is_empty() || (de - a).abs() < 0.5 {
        return entrada.to_vec();
    }
    let paso = de / a;
    let corte = (a / de).min(1.0);
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let total = (entrada.len() as f64 / paso) as usize;
    (0..total)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let centro = i as f64 * paso;
            #[allow(clippy::cast_possible_truncation)]
            let base = centro.floor() as i64;
            let (mut suma, mut pesos) = (0.0_f64, 0.0_f64);
            for k in (base - LADO + 1)..=(base + LADO) {
                #[allow(clippy::cast_precision_loss)]
                let d = centro - k as f64;
                let x = std::f64::consts::PI * d * corte;
                let seno = if x.abs() < 1e-9 { 1.0 } else { x.sin() / x };
                #[allow(clippy::cast_precision_loss)]
                let ventana = 0.5 + 0.5 * (std::f64::consts::PI * d / LADO as f64).cos();
                let peso = seno * ventana;
                pesos += peso;
                if let Some(m) = usize::try_from(k).ok().and_then(|k| entrada.get(k)) {
                    suma += f64::from(*m) * peso;
                }
            }
            #[allow(clippy::cast_possible_truncation)]
            let muestra = (suma / pesos) as f32;
            muestra
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::cast_precision_loss)]
    fn tono(hz: f32, tasa: u32, segundos: f32) -> Vec<f32> {
        (0..(tasa as f32 * segundos) as usize)
            .map(|i| (std::f32::consts::TAU * hz * i as f32 / tasa as f32).sin() * 0.5)
            .collect()
    }

    /// Cruces por cero hacia arriba por segundo: el tono de una señal pura.
    #[allow(clippy::cast_precision_loss)]
    fn hercios(m: &[f32], tasa: u32) -> f32 {
        let cruces = m.windows(2).filter(|v| v[0] <= 0.0 && v[1] > 0.0).count();
        cruces as f32 * tasa as f32 / m.len() as f32
    }

    #[test]
    fn remuestrear_conserva_la_duracion_y_el_tono() {
        let entrada = tono(440.0, 22_050, 1.0);
        let salida = remuestrear(&entrada, 22_050.0, 24_000.0);
        assert!(salida.len().abs_diff(24_000) <= 2);
        assert!((hercios(&salida, 24_000) - 440.0).abs() < 3.0);
        let pico = salida[2_000..20_000]
            .iter()
            .fold(0.0_f32, |a, x| a.max(x.abs()));
        assert!((pico - 0.5).abs() < 0.01, "{pico}");
    }

    #[test]
    fn remuestrear_mas_deprisa_sube_el_tono() {
        let entrada = tono(200.0, 22_050, 1.0);
        let salida = remuestrear(&entrada, 22_050.0 * 1.1, 24_000.0);
        assert!((hercios(&salida, 24_000) - 220.0).abs() < 3.0);
        assert!(remuestrear(&[], 22_050.0, 24_000.0).is_empty());
    }

    #[test]
    fn las_frases_se_cortan_en_su_punto_y_lo_que_no_dice_nada_no_cuenta() {
        assert_eq!(
            frases("Hola. ¿Qué tal? Bien"),
            ["Hola.", "¿Qué tal?", "Bien"]
        );
        assert!(frases(". . .").is_empty());
        assert_eq!(
            frases("¿Quién vive ahí? preguntó el muchacho. Nadie respondió."),
            ["¿Quién vive ahí? preguntó el muchacho.", "Nadie respondió."]
        );
    }

    #[test]
    fn nivelar_iguala_las_voces_sin_recortar() {
        for amplitud in [0.02_f32, 0.9] {
            let mut voz: Vec<f32> = tono(150.0, 24_000, 1.0)
                .iter()
                .map(|x| x * 2.0 * amplitud)
                .collect();
            nivelar(&mut voz);
            let eficaz = (voz.iter().map(|x| x * x).sum::<f32>() / 24_000.0).sqrt();
            assert!((eficaz - NIVEL).abs() < 0.01, "{eficaz}");
            assert!(voz.iter().all(|x| x.abs() <= TECHO));
        }
        let mut callada = vec![0.0_f32; 1_000];
        nivelar(&mut callada);
        assert!(callada.iter().all(|x| *x == 0.0));
    }

    #[test]
    fn tras_un_titulo_se_calla_mas_que_tras_una_coma() {
        assert!(pausa_tras("Capítulo uno") > pausa_tras("Llegó."));
        assert!(pausa_tras("Llegó.") > pausa_tras("Llegó,"));
    }
}
