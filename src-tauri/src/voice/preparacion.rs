//! Preparar el audio de un capítulo o de un libro, antes de escucharlo.
//!
//! # Por qué existe esto, y no solo la narración en vivo
//!
//! Porque **la mayoría de las máquinas no narran en vivo**. El factor de tiempo
//! real medido en el equipo de desarrollo es 1,67: decir un párrafo tarda más de
//! lo que el párrafo dura, así que adelantar la síntesis no lo arregla —un
//! adelanto que se consume más deprisa de lo que se llena se vacía siempre—.
//!
//! Se decidió el 2026-09-18: en lugar de no ofrecer la voz donde no llega,
//! **se ofrecen tres formas de escuchar**, y esta es la que funciona en cualquier
//! equipo. Se paga el tiempo una vez, con el coste delante y pudiendo cancelar, y
//! después se escucha como un audiolibro.
//!
//! # Lo que se guarda, y por qué no es solo un archivo
//!
//! Un archivo de audio dice cómo suena y nada más. Aquí hacen falta tres cosas
//! que no caben dentro de él: con qué voz y qué versión del modelo se hizo,
//! cuánto ocupa —porque cuenta contra el tope de lo derivado— y **por dónde va el
//! texto mientras suena**, que es lo que permite seguir la lectura y saltar a un
//! párrafo. Eso vive en `audio_sections` y `audio_marks` (V35).
//!
//! Contrato: `docs/architecture/voice-services.md`.

use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::neuronal::Sintetizador;
use crate::ai::generacion::Documentos;
use crate::db::Database;
// El sitio mínimo para audio es el de todo lo derivado: unas ciento noventa horas.
use crate::diagnostics::PISO_DERIVADO as PISO_DE_AUDIO;
use crate::error::{NbError, NbResult};
use crate::events::{DomainEvent, EventBus};
use crate::reader::provider::FragmentoNarrable;
use crate::reader::Locator;

/// Caracteres de texto por segundo de audio, **medido**.
///
/// La frase de la prueba —105 caracteres— dura 6,25 segundos con la voz
/// a velocidad normal: unos 17. Sirve para decir el coste **antes** de empezar;
/// en cuanto hay audio hecho, el tiempo restante sale de lo medido en esa pasada
/// y no de esta constante.
const CARACTERES_POR_SEGUNDO: f64 = 17.0;

/// Cuántos fragmentos caben en una preparación. Un libro largo ronda los 3.000.
const MAXIMO_DE_FRAGMENTOS: usize = 20_000;

/// Cuántos alcances caben esperando en la cola.
///
/// Cota del comando que la publica, por la regla 6 del contrato del puente. Son
/// libros enteros: quinientos es más de lo que nadie encola a mano, y encolar una
/// colección de mil no puede dejar la respuesta sin cota.
const MAXIMO_EN_COLA: usize = 500;

/// Cuántos fragmentos entran en la muestra que se escucha antes de decidir.
///
/// Tres: bastante para oír la voz diciendo **este** libro —sus nombres propios,
/// su puntuación— y poco para que llegue en menos de un minuto en cualquier
/// equipo.
const FRAGMENTOS_DE_MUESTRA: usize = 3;

/// Y, de esos fragmentos, cuánto texto como mucho: unos seiscientos caracteres
/// son treinta y cinco segundos de voz. Un fragmento puede tener más de mil, y
/// tres enteros serían cinco minutos de audio que sintetizar antes de oír nada.
const CARACTERES_DE_MUESTRA: usize = 600;

/// Corta `texto` a no más de `maximo` caracteres, al final de la última frase
/// que quepa entera; si no cabe ninguna, en el último espacio.
fn recortar_muestra(texto: &str, maximo: usize) -> &str {
    let Some((corte, _)) = texto.char_indices().nth(maximo) else {
        return texto;
    };
    let cabe = &texto[..corte];
    let fin_de_frase = cabe
        .char_indices()
        .filter(|(_, c)| matches!(c, '.' | '!' | '?' | '…'))
        .map(|(i, c)| i + c.len_utf8())
        .next_back();
    match fin_de_frase.or_else(|| cabe.rfind(char::is_whitespace)) {
        Some(fin) if fin > 0 => cabe[..fin].trim_end(),
        _ => cabe,
    }
}

/// Lo que se deja siempre libre en el disco, prepare lo que se prepare.
const MARGEN_DE_DISCO: u64 = 1024 * 1024 * 1024;

/// Lo que queda para audio: el mayor entre el tope por porcentaje y el
/// piso ([`PISO_DE_AUDIO`] fuera de las pruebas), menos lo ya derivado, y nunca más de lo que el disco
/// tiene libre por encima de [`MARGEN_DE_DISCO`].
fn sitio_para_audio(tope_por_porcentaje: u64, piso: u64, derivado: u64, disco: Option<u64>) -> u64 {
    let por_tope = tope_por_porcentaje.max(piso).saturating_sub(derivado);
    disco.map_or(por_tope, |libre| {
        por_tope.min(libre.saturating_sub(MARGEN_DE_DISCO))
    })
}

/// Qué parte del libro se prepara.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "AudioScope")]
pub enum Alcance {
    /// Las secciones de un capítulo, como las calcula la interfaz desde el índice.
    #[serde(rename_all = "camelCase")]
    Chapter {
        edition_id: String,
        hrefs: Vec<String>,
        /// En un documento paginado, la primera página del capítulo.
        from_position: Option<u32>,
        /// La primera página que **ya no** es del capítulo.
        to_position: Option<u32>,
        /// Cómo se llama, para poder enseñarlo mientras se prepara.
        title: String,
    },
    /// El libro entero.
    #[serde(rename_all = "camelCase")]
    Book { edition_id: String, title: String },
}

impl Alcance {
    #[must_use]
    pub fn edicion(&self) -> &str {
        match self {
            Self::Chapter { edition_id, .. } | Self::Book { edition_id, .. } => edition_id,
        }
    }

    #[must_use]
    pub fn titulo(&self) -> &str {
        match self {
            Self::Chapter { title, .. } | Self::Book { title, .. } => title,
        }
    }

    /// La clave con la que se guarda. El libro entero es la cadena vacía.
    ///
    /// Con sus páginas cuando las tiene: en un PDF todos los capítulos comparten
    /// recurso, y sin ellas preparar uno sustituía al anterior.
    #[must_use]
    pub fn clave(&self) -> String {
        match self {
            Self::Chapter {
                hrefs,
                from_position,
                to_position,
                ..
            } => {
                let recursos = hrefs.join("|");
                if from_position.is_none() && to_position.is_none() {
                    return recursos;
                }
                let pagina = |p: &Option<u32>| p.map(|p| p.to_string()).unwrap_or_default();
                format!(
                    "{recursos}@{}-{}",
                    pagina(from_position),
                    pagina(to_position)
                )
            }
            Self::Book { .. } => String::new(),
        }
    }
}

/// Lo que cuesta preparar un alcance, **antes** de empezar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "AudioEstimate"
)]
pub struct Estimacion {
    pub fragments: u32,
    #[ts(type = "number")]
    pub characters: u64,
    /// Cuánto durará el audio, en segundos.
    #[ts(type = "number")]
    pub audio_seconds: u64,
    /// Lo que ocupará en disco.
    #[ts(type = "number")]
    pub bytes: u64,
    /// Cuánto tardará en prepararse, con el factor medido en esta máquina.
    ///
    /// Nulo si la voz todavía no se ha medido aquí: decir un número inventado
    /// sobre una espera de una hora es peor que no decir ninguno.
    #[ts(type = "number | null")]
    pub work_seconds: Option<u64>,
    /// Si ya está preparado con la voz y el modelo de ahora.
    pub already: bool,
    /// Si lo que ocupará cabe en lo que queda del presupuesto de lo derivado.
    ///
    /// Es el criterio -"lo preparado cabe en el presupuesto, o no se
    /// prepara"- dicho **antes** de que nadie espere. Que se diga aquí no lo hace
    /// cumplir: quien lo hace cumplir es `empezar`, que se niega, y la propia
    /// preparación, que se detiene si el sitio se acaba mientras trabaja.
    pub fits: bool,
    /// Lo que queda hasta el tope, si se puede medir.
    #[ts(type = "number | null")]
    pub free_bytes: Option<u64>,
}

/// Una preparación guardada, con sus marcas.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    export,
    export_to = "../../src/lib/bindings/",
    rename = "PreparedAudio"
)]
pub struct Preparado {
    pub edition_id: String,
    pub title: String,
    pub voice: String,
    /// Cómo se llama esa voz: el identificador no se le enseña a nadie. Nulo si ya no
    /// está en ningún catálogo.
    pub voice_name: Option<String>,
    pub model_rev: String,
    pub matches_current: bool,
    /// Ruta del archivo, para que la ventana lo reproduzca.
    pub path: String,
    #[ts(type = "number")]
    pub duration_ms: u64,
    #[ts(type = "number")]
    pub bytes: u64,
    /// `ready` o `partial`: lo que quedó a medias también se puede escuchar.
    pub status: String,
    /// Cota: un fragmento por marca, y los fragmentos de un libro son miles pero
    /// finitos; `MAXIMO_DE_FRAGMENTOS` los acota al prepararlos.
    pub marks: Vec<Marca>,
}

pub use crate::reader::provider::Marca;

/// Lo que se está preparando ahora.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "AudioJob")]
pub struct EnCurso {
    pub edition_id: String,
    pub title: String,
    pub done: u32,
    pub total: u32,
    #[ts(type = "number | null")]
    pub remaining_ms: Option<u64>,
    /// Cuántos esperan detrás.
    pub queued: u32,
}

/// Uno de los que esperan turno.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/", rename = "AudioQueued")]
pub struct EnCola {
    pub edition_id: String,
    pub title: String,
}

/// Lo que quedó hecho de una preparación, para guardarlo de una pieza.
struct Hecho<'a> {
    voz: &'a str,
    archivo: &'a str,
    bytes: u64,
    duracion_ms: u64,
    marcas: &'a [(u64, u64, Locator)],
    lineas: &'a [LineaHecha],
    parcial: bool,
}

/// Una frase ya dicha, con su tiempo dentro del audio.
struct LineaHecha {
    marca: usize,
    desde_ms: u64,
    hasta_ms: u64,
    frase: super::frases::Frase,
}

/// El audio mientras se hace, con su nombre provisional. Si no llega a guardarse
/// —se canceló, falló la voz—, se borra al soltarlo.
struct Provisional(PathBuf);

/// Cómo acaba el nombre de lo que todavía se está haciendo.
const PROVISIONAL: &str = ".haciendose.opus";

impl Drop for Provisional {
    fn drop(&mut self) {
        // Tras guardarlo ya no está con este nombre, y no hay nada que borrar.
        let _ = std::fs::remove_file(&self.0);
    }
}

struct Estado {
    /// Lo que espera turno, con lo que cada uno ocupará.
    ///
    /// Los bytes viajan con el alcance porque el presupuesto se mira **sumando
    /// lo que ya está prometido**: mirar solo lo que hay en disco dejaría pasar
    /// veinte libros de uno en uno, cada uno cabiendo, y el vigésimo empezaría
    /// con el tope ya pasado por los diecinueve anteriores.
    cola: VecDeque<(Alcance, Option<String>, u64)>,
    actual: Option<EnCurso>,
    /// La suma de lo prometido y aún no escrito.
    bytes_encolados: u64,
}

/// Quien prepara el audio: uno a la vez, con cola y cancelable.
pub struct Preparador {
    db: Database,
    documentos: Arc<dyn Documentos>,
    voz: Arc<dyn Sintetizador>,
    paths: crate::paths::AppPaths,
    carpeta: PathBuf,
    bus: EventBus,
    cancelado: AtomicBool,
    estado: Mutex<Estado>,
    /// Los audiolibros con los capítulos ya comprobados en este arranque.
    mirados: Mutex<HashSet<String>>,
    /// El sitio mínimo para audio; [`PISO_DE_AUDIO`] salvo en pruebas.
    piso: u64,
}

impl Preparador {
    #[must_use]
    pub fn nuevo(
        db: Database,
        documentos: Arc<dyn Documentos>,
        voz: Arc<dyn Sintetizador>,
        paths: &crate::paths::AppPaths,
        bus: EventBus,
    ) -> Arc<Self> {
        Self::con_piso(db, documentos, voz, paths, bus, PISO_DE_AUDIO)
    }

    /// Como [`Self::nuevo`], con otro sitio mínimo para audio. Las pruebas del
    /// presupuesto lo ponen a cero para medir el tope por porcentaje con
    /// bibliotecas de pocos bytes.
    #[doc(hidden)]
    #[must_use]
    pub fn con_piso(
        db: Database,
        documentos: Arc<dyn Documentos>,
        voz: Arc<dyn Sintetizador>,
        paths: &crate::paths::AppPaths,
        bus: EventBus,
        piso: u64,
    ) -> Arc<Self> {
        Arc::new(Self {
            db,
            documentos,
            voz,
            carpeta: paths.audio(),
            paths: paths.clone(),
            bus,
            cancelado: AtomicBool::new(false),
            mirados: Mutex::default(),
            estado: Mutex::new(Estado {
                cola: VecDeque::new(),
                actual: None,
                bytes_encolados: 0,
            }),
            piso,
        })
    }

    /// Lo que costaría preparar este alcance.
    ///
    /// # Errors
    ///
    /// - [`NbError::DocumentNotFound`] si la edición no existe o no tiene texto.
    /// - [`NbError::StorageFailure`] si la base no responde.
    pub fn estimar(&self, alcance: &Alcance, voz: Option<&str>) -> NbResult<Estimacion> {
        let fragmentos = self.fragmentos(alcance)?;
        let caracteres: u64 = fragmentos
            .iter()
            .map(|f| f.texto.chars().count() as u64)
            .sum();
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let segundos = (caracteres as f64 / CARACTERES_POR_SEGUNDO) as u64;
        let voz = self.voz_para(alcance, voz);
        let voz = Some(voz.as_str());
        let factor = self.voz.factor_medido(voz);

        let bytes = segundos * super::audio::bytes_por_segundo();
        let libre = self.sitio_libre();

        Ok(Estimacion {
            fragments: u32::try_from(fragmentos.len()).unwrap_or(u32::MAX),
            characters: caracteres,
            audio_seconds: segundos,
            bytes,
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            work_seconds: factor.map(|f| (segundos as f64 * f64::from(f)) as u64),
            already: self
                .preparado(alcance, voz)?
                .is_some_and(|p| p.matches_current && p.status == "ready"),
            fits: libre.is_none_or(|queda| bytes <= queda),
            free_bytes: libre,
        })
    }

    /// Lo que queda hasta el tope de lo derivado, en bytes.
    ///
    /// `None` cuando no se puede medir o cuando el catálogo no tiene documentos:
    /// el tope es un porcentaje de lo que ocupan los libros, y un porcentaje de
    /// cero no acota nada. En ese caso no se frena a nadie, igual que hace el
    /// indexador, porque frenar por una medida que no existe sería negarse sin
    /// motivo.
    fn sitio_libre(&self) -> Option<u64> {
        let conn = self.db.connection().ok()?;
        let medida = crate::diagnostics::medir_almacenamiento(&conn, &self.paths)?;
        if medida.documents_bytes == 0 {
            return None;
        }
        #[allow(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss
        )]
        let tope = (medida.documents_bytes as f64 * medida.budget_percent / 100.0) as u64;
        let disco = self
            .paths
            .database()
            .parent()
            .and_then(crate::ai::hardware::disco_libre);
        Some(sitio_para_audio(
            tope,
            self.piso,
            medida.derived_bytes,
            disco,
        ))
    }

    /// Sintetiza **una muestra corta** del propio libro, para decidir antes de
    /// esperar.
    ///
    /// Se pidió el 2026-09-18, y no es un detalle de cortesía: quien va a
    /// esperar cuarenta minutos tiene derecho a oír antes cómo suena **su** libro
    /// —sus nombres propios, su puntuación— y no una frase de ejemplo.
    ///
    /// # Errors
    ///
    /// Los de [`VozNeuronal::sintetizar_a_archivo`], y
    /// [`NbError::DocumentNotFound`] si el alcance no tiene texto.
    pub fn muestra(&self, alcance: &Alcance, voz: Option<&str>) -> NbResult<String> {
        let fragmentos = self.fragmentos(alcance)?;
        let texto: String = fragmentos
            .iter()
            .take(FRAGMENTOS_DE_MUESTRA)
            .map(|f| f.texto.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let texto = recortar_muestra(&texto, CARACTERES_DE_MUESTRA);
        if texto.trim().is_empty() {
            return Err(NbError::DocumentNotFound);
        }
        let voz = self.voz_para(alcance, voz);
        let archivo = self.voz.sintetizar_a_archivo(
            &self.carpeta.join("muestras"),
            texto,
            Some(&voz),
            1.0,
        )?;
        Ok(archivo.to_string_lossy().into_owned())
    }

    /// El índice de un libro, para elegir qué capítulos preparar sin abrirlo.
    ///
    /// # Errors
    ///
    /// Los de abrir el documento.
    pub fn capitulos(&self, edicion: &str) -> NbResult<crate::reader::provider::Navigation> {
        self.documentos.abrir(edicion)?.navigation()
    }

    /// Encola un alcance y arranca si no había nada en marcha.
    ///
    /// # Errors
    ///
    /// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
    /// - [`NbError::DocumentNotFound`] si el alcance no tiene texto.
    /// - [`NbError::StorageBudgetReached`] si lo que ocuparía no cabe en lo que
    ///   queda del presupuesto de lo derivado. **No se empieza y se dice antes**:
    ///   es el criterio, y descubrirlo a los treinta minutos de espera
    ///   sería exactamente lo que el criterio existe para evitar.
    pub fn empezar(self: &Arc<Self>, alcance: Alcance, voz: Option<String>) -> NbResult<()> {
        if !self.voz.instalada(voz.as_deref()) {
            return Err(NbError::ComponentUnavailable);
        }
        let estimacion = self.estimar(&alcance, voz.as_deref())?;
        let cuantos = estimacion.fragments as usize;
        if cuantos == 0 {
            return Err(NbError::DocumentNotFound);
        }

        let arrancar = {
            let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
            let ya =
                estado.actual.as_ref().is_some_and(|a| {
                    a.edition_id == alcance.edicion() && a.title == alcance.titulo()
                }) || estado.cola.iter().any(|(otro, _, _)| *otro == alcance);
            if !ya {
                // El tope se mira contra lo que hay en disco **más lo prometido**,
                // y la cola tiene además su propia cota: las dos dicen lo mismo
                // -no cabe más trabajo-, y por eso comparten código.
                let no_cabe = estimacion
                    .free_bytes
                    .is_some_and(|queda| estimacion.bytes + estado.bytes_encolados > queda);
                if no_cabe || estado.cola.len() >= MAXIMO_EN_COLA {
                    return Err(NbError::StorageBudgetReached);
                }
                estado.bytes_encolados += estimacion.bytes;
                estado
                    .cola
                    .push_back((alcance.clone(), voz, estimacion.bytes));
            }
            let arrancar = estado.actual.is_none();
            // Lo que se prepara se anuncia **aquí**, antes de arrancar el hilo. Sin
            // esto, entre que esta llamada vuelve y el hilo empieza hay un hueco en
            // el que preguntar qué se está preparando contesta "nada", y quien
            // pregunte -la interfaz, o una prueba- da por terminado algo que aún no
            // ha empezado.
            if arrancar {
                let queued = u32::try_from(estado.cola.len().saturating_sub(1)).unwrap_or(u32::MAX);
                estado.actual = Some(EnCurso {
                    edition_id: alcance.edicion().to_owned(),
                    title: alcance.titulo().to_owned(),
                    done: 0,
                    total: u32::try_from(cuantos).unwrap_or(u32::MAX),
                    remaining_ms: None,
                    queued,
                });
            }
            arrancar
        };

        if arrancar {
            self.cancelado.store(false, Ordering::SeqCst);
            let suyo = Arc::clone(self);
            std::thread::Builder::new()
                .name("nb-voz-preparacion".to_owned())
                .spawn(move || suyo.trabajar())
                .map_err(|_| NbError::Internal)?;
        }
        Ok(())
    }

    /// Encola el libro entero de cada obra de una colección.
    ///
    /// Devuelve **cuántas entraron**, que no tiene por qué ser cuántas hay: lo que
    /// no cabe en el presupuesto no se encola, y decir "se encolaron doce de
    /// treinta" es lo único honesto que se puede enseñar. Se para al primer "no
    /// cabe" en lugar de seguir probando, porque la cola es una fila y lo que no
    /// cupo ahora tampoco cabe detrás de lo que ya está prometido.
    ///
    /// Las obras sin texto se saltan sin ruido: una colección con un PDF
    /// escaneado no puede quedarse sin preparar por él.
    ///
    /// # Errors
    ///
    /// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
    /// - [`NbError::StorageFailure`] si la base no responde.
    /// - [`NbError::StorageBudgetReached`] si no cupo ninguna.
    pub fn encolar_coleccion(
        self: &Arc<Self>,
        collection_id: &str,
        voz: Option<String>,
    ) -> NbResult<u32> {
        if !self.voz.instalada(voz.as_deref()) {
            return Err(NbError::ComponentUnavailable);
        }
        let conn = self.db.connection()?;
        let miembros = crate::collections::Collection::members(&conn, collection_id)?;
        let mut titulos = Vec::with_capacity(miembros.len());
        for id in miembros {
            let titulo: String = conn
                .query_row("SELECT title FROM editions WHERE id = ?1", [&id], |fila| {
                    fila.get(0)
                })
                .unwrap_or_default();
            titulos.push((id, titulo));
        }
        drop(conn);
        self.encolar_ediciones(titulos, voz)
    }

    /// Encola en orden todas las ediciones de una serie.
    ///
    /// # Errors
    ///
    /// - [`NbError::ComponentUnavailable`] si la voz no está instalada.
    /// - [`NbError::StorageFailure`] si la base no responde.
    /// - [`NbError::StorageBudgetReached`] si no cupo ninguna.
    pub fn encolar_serie(
        self: &Arc<Self>,
        series_title: &str,
        voz: Option<String>,
    ) -> NbResult<u32> {
        if !self.voz.instalada(voz.as_deref()) {
            return Err(NbError::ComponentUnavailable);
        }
        let conn = self.db.connection()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title FROM editions
             WHERE series_title = ?1
             ORDER BY coalesce(series_index, 999999), title COLLATE NOCASE, id
             LIMIT 500",
            )
            .map_err(|_| NbError::StorageFailure)?;
        let filas = stmt
            .query_map([series_title], |fila| {
                Ok((fila.get::<_, String>(0)?, fila.get::<_, String>(1)?))
            })
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(|_| NbError::StorageFailure)?;
        drop(stmt);
        drop(conn);
        self.encolar_ediciones(filas, voz)
    }

    fn encolar_ediciones(
        self: &Arc<Self>,
        titulos: Vec<(String, String)>,
        voz: Option<String>,
    ) -> NbResult<u32> {
        let mut encoladas = 0_u32;
        let mut sin_sitio = false;
        for (edition_id, title) in titulos {
            match self.empezar(Alcance::Book { edition_id, title }, voz.clone()) {
                Ok(()) => encoladas += 1,
                Err(NbError::StorageBudgetReached) => {
                    sin_sitio = true;
                    break;
                }
                Err(_) => continue,
            }
        }

        if encoladas == 0 && sin_sitio {
            return Err(NbError::StorageBudgetReached);
        }
        Ok(encoladas)
    }

    /// Corta lo que se esté preparando y vacía la cola. **No deja nada**: quien
    /// cancela no quiere ese audiolibro, y guardar la mitad lo daba por creado. Lo que
    /// hubiera de antes de ese mismo libro sigue como estaba.
    pub fn cancelar(&self) {
        self.cancelado.store(true, Ordering::SeqCst);
        let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
        estado.cola.clear();
        estado.bytes_encolados = 0;
    }

    /// Los que esperan turno, en orden.
    ///
    /// Cota: `MAXIMO_EN_COLA`, que es lo que `empezar` admite empujar.
    #[must_use]
    pub fn cola(&self) -> Vec<EnCola> {
        self.estado
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .cola
            .iter()
            .map(|(alcance, _, _)| EnCola {
                edition_id: alcance.edicion().to_owned(),
                title: alcance.titulo().to_owned(),
            })
            .collect()
    }

    /// Lo que se está preparando ahora, si hay algo.
    #[must_use]
    pub fn en_curso(&self) -> Option<EnCurso> {
        self.estado
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .actual
            .clone()
    }

    /// Lo preparado de un alcance, si lo hay.
    ///
    /// Busca preferentemente lo preparado con la voz y el modelo de ahora
    /// (`matches_current = true`). Si no coincide pero hay una preparación anterior
    /// en disco, la devuelve con `matches_current = false` para que la interfaz
    /// pueda informar de qué voz y modelo tiene y ofrecer regenerarla sin hacerlo
    /// sola.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn preparado(&self, alcance: &Alcance, voz: Option<&str>) -> NbResult<Option<Preparado>> {
        let elegida = self.voz_para(alcance, voz);
        let conn = self.db.connection()?;
        let revision_actual = self.voz.revision(Some(&elegida));

        let mut consulta = conn
            .prepare(
                "SELECT id, title, voice, model_rev, file_name, bytes, duration_ms, status
                 FROM audio_sections
                 WHERE edition_id = ?1 AND scope_key = ?2
                 ORDER BY
                     CASE WHEN voice = ?3 AND model_rev = ?4 THEN 0 ELSE 1 END,
                     created_at DESC",
            )
            .map_err(|_| NbError::StorageFailure)?;

        let filas = consulta
            .query_map(
                rusqlite::params![
                    alcance.edicion(),
                    alcance.clave(),
                    &elegida,
                    revision_actual
                ],
                |fila| {
                    Ok((
                        fila.get::<_, String>(0)?,
                        fila.get::<_, String>(1)?,
                        fila.get::<_, String>(2)?,
                        fila.get::<_, String>(3)?,
                        fila.get::<_, String>(4)?,
                        fila.get::<_, i64>(5)?,
                        fila.get::<_, i64>(6)?,
                        fila.get::<_, String>(7)?,
                    ))
                },
            )
            .map_err(|_| NbError::StorageFailure)?;

        let mut encontrado = None;
        for item in filas.flatten() {
            let (id, titulo, voz_fila, rev_fila, archivo, bytes, duracion, estado) = item;
            let ruta = self.carpeta.join(&archivo);
            if ruta.is_file() {
                let matches_current = voz_fila == elegida && rev_fila == revision_actual;
                encontrado = Some((
                    id,
                    titulo,
                    voz_fila,
                    rev_fila,
                    ruta,
                    bytes,
                    duracion,
                    estado,
                    matches_current,
                ));
                break;
            }
        }

        let Some((id, titulo, voz_fila, rev_fila, ruta, bytes, duracion, estado, matches_current)) =
            encontrado
        else {
            return Ok(None);
        };

        let mut consulta_marcas = conn
            .prepare(
                "SELECT start_ms, end_ms, anchor FROM audio_marks
                 WHERE section_id = ?1 ORDER BY ordinal",
            )
            .map_err(|_| NbError::StorageFailure)?;
        let marcas = consulta_marcas
            .query_map([&id], |fila| {
                Ok((
                    fila.get::<_, i64>(0)?,
                    fila.get::<_, i64>(1)?,
                    fila.get::<_, String>(2)?,
                ))
            })
            .map_err(|_| NbError::StorageFailure)?
            .filter_map(Result::ok)
            .filter_map(|(desde, hasta, ancla)| {
                serde_json::from_str::<Locator>(&ancla)
                    .ok()
                    .map(|locator| Marca {
                        start_ms: desde.unsigned_abs(),
                        end_ms: hasta.unsigned_abs(),
                        locator,
                    })
            })
            .collect();

        Ok(Some(Preparado {
            edition_id: alcance.edicion().to_owned(),
            title: titulo,
            voice_name: super::nombre_de(&voz_fila).map(str::to_owned),
            voice: voz_fila,
            model_rev: rev_fila,
            matches_current,
            path: ruta.to_string_lossy().into_owned(),
            duration_ms: duracion.unsigned_abs(),
            bytes: bytes.unsigned_abs(),
            status: estado,
            marks: marcas,
        }))
    }

    /// Quita lo preparado de **un alcance**: sus filas, sus marcas y sus archivos,
    /// con cualquier voz y revisión del modelo.
    ///
    /// Antes recibía la edición y borraba todo lo de ese libro, así que
    /// "quitar lo preparado" de un capítulo se llevaba también el libro entero, que
    /// son horas de procesador. Ahora quita lo que se pide y nada más.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn olvidar(&self, alcance: &Alcance) -> NbResult<()> {
        let conn = self.db.connection()?;
        let mut consulta = conn
            .prepare(
                "SELECT file_name FROM audio_sections WHERE edition_id = ?1 AND scope_key = ?2",
            )
            .map_err(|_| NbError::StorageFailure)?;
        let archivos: Vec<String> = consulta
            .query_map(
                rusqlite::params![alcance.edicion(), alcance.clave()],
                |fila| fila.get::<_, String>(0),
            )
            .map_err(|_| NbError::StorageFailure)?
            .filter_map(Result::ok)
            .collect();
        drop(consulta);

        conn.execute(
            "DELETE FROM audio_sections WHERE edition_id = ?1 AND scope_key = ?2",
            rusqlite::params![alcance.edicion(), alcance.clave()],
        )
        .map_err(|_| NbError::StorageFailure)?;
        for archivo in archivos {
            let _ = std::fs::remove_file(self.carpeta.join(archivo));
        }
        Ok(())
    }

    /// Borra del disco el audio de unos libros que se han quitado.
    ///
    /// Sus filas ya se fueron con el libro, así que aquí se mira el nombre del
    /// archivo, que empieza por la edición. Lo que no se pueda borrar ahora -en
    /// Windows, si está sonando- se lo lleva [`Self::barrer_sin_libro`].
    pub fn quitar_de(&self, ediciones: &[String]) {
        let quitados = self.borrar_audio_si(|edicion| ediciones.iter().any(|e| e == edicion));
        if quitados > 0 {
            tracing::info!(quitados, "audio de libros quitados, borrado");
        }
    }

    /// Borra el audio de libros que ya no están. Se hace al arrancar.
    ///
    /// Con la biblioteca vacía no toca nada: puede ser una base recién rehecha tras
    /// un daño, y quien recupere la suya querrá encontrar lo que costó horas.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn barrer_sin_libro(&self) -> NbResult<u32> {
        // Lo que se estaba haciendo cuando la aplicación se cerró de golpe.
        if self.en_curso().is_none() {
            for archivo in std::fs::read_dir(&self.carpeta)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
            {
                if archivo
                    .file_name()
                    .to_str()
                    .is_some_and(|n| n.ends_with(PROVISIONAL))
                {
                    let _ = std::fs::remove_file(archivo.path());
                }
            }
        }
        let conocidas: std::collections::HashSet<String> = {
            let conn = self.db.connection()?;
            let mut consulta = conn
                .prepare("SELECT id FROM editions")
                .map_err(|_| NbError::StorageFailure)?;
            let filas = consulta
                .query_map([], |f| f.get(0))
                .and_then(Iterator::collect::<rusqlite::Result<_>>)
                .map_err(|_| NbError::StorageFailure)?;
            filas
        };
        if conocidas.is_empty() {
            return Ok(0);
        }
        let quitados = self.borrar_audio_si(|edicion| !conocidas.contains(edicion));
        if quitados > 0 {
            tracing::info!(quitados, "audio sin libro, borrado");
        }
        Ok(quitados)
    }

    /// Borra los audios de las ediciones que se digan, y cuenta cuántos.
    fn borrar_audio_si(&self, sobra: impl Fn(&str) -> bool) -> u32 {
        let Ok(carpeta) = std::fs::read_dir(&self.carpeta) else {
            return 0;
        };
        let mut quitados = 0;
        for archivo in carpeta.filter_map(Result::ok) {
            let nombre = archivo.file_name();
            let Some((edicion, resto)) = nombre.to_str().and_then(|n| n.split_once("-sha256-"))
            else {
                continue;
            };
            if !resto.ends_with(".opus") || !sobra(edicion) {
                continue;
            }
            match std::fs::remove_file(archivo.path()) {
                Ok(()) => quitados += 1,
                Err(error) => {
                    tracing::warn!(clase = %error.kind(), "no se pudo borrar un audio sin libro");
                }
            }
        }
        quitados
    }

    /// Retira lo preparado con una voz que ya no existe en el catálogo.
    ///
    /// Lo preparado con **otra** voz o con otra revisión del modelo se conserva:
    /// el audio sigue sonando y sus marcas siguen apuntando al texto, así que es
    /// compatible, y la interfaz ofrece regenerarlo sin hacerlo sola. Lo que ya no
    /// es compatible es lo de una voz que una actualización retiró: no se puede
    /// regenerar igual ni continuar, y ocuparía disco contra el tope de lo
    /// derivado para siempre. Eso se borra solo, y la cuenta queda apuntada para
    /// que la interfaz lo diga una vez (`aviso_de_audio_retirado`).
    ///
    /// Devuelve cuántas preparaciones se retiraron.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn retirar_de_voces_retiradas(&self, voces: &[&str]) -> NbResult<u32> {
        let conn = self.db.connection()?;
        let filas: Vec<(String, String, String)> = {
            let mut consulta = conn
                .prepare("SELECT id, voice, file_name FROM audio_sections")
                .map_err(|_| NbError::StorageFailure)?;
            let filas: Vec<(String, String, String)> = consulta
                .query_map([], |f| Ok((f.get(0)?, f.get(1)?, f.get(2)?)))
                .map_err(|_| NbError::StorageFailure)?
                .filter_map(Result::ok)
                .collect();
            filas
        };
        let mut retiradas = 0_u32;
        for (id, voz, archivo) in filas {
            if voces.contains(&voz.as_str()) {
                continue;
            }
            conn.execute("DELETE FROM audio_sections WHERE id = ?1", [&id])
                .map_err(|_| NbError::StorageFailure)?;
            let _ = std::fs::remove_file(self.carpeta.join(archivo));
            retiradas += 1;
        }
        if retiradas > 0 {
            let _ = conn.execute(
                "INSERT INTO app_metadata (key, value) VALUES ('audio_retirado', ?1)
                 ON CONFLICT(key) DO UPDATE SET value = CAST(value AS INTEGER) + ?1",
                [retiradas],
            );
            tracing::info!(retiradas, "audio preparado con voces retiradas, borrado");
        }
        Ok(retiradas)
    }

    /// Cuántas preparaciones se retiraron desde el último aviso, y lo da por dicho.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn aviso_de_audio_retirado(&self) -> NbResult<Option<u32>> {
        let conn = self.db.connection()?;
        let cuenta: Option<String> = conn
            .query_row(
                "SELECT value FROM app_metadata WHERE key = 'audio_retirado'",
                [],
                |f| f.get(0),
            )
            .ok();
        let _ = conn.execute("DELETE FROM app_metadata WHERE key = 'audio_retirado'", []);
        Ok(cuenta.and_then(|c| c.parse().ok()).filter(|&n: &u32| n > 0))
    }

    /// El audiolibro de una preparación: qué suena, sus capítulos y por dónde se
    /// iba. Nulo si ya no está o si su archivo falta.
    ///
    /// Los capítulos se guardan al preparar. Lo preparado antes de la V49 los recibe
    /// aquí, la primera vez que se abre.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn audiolibro(&self, seccion: &str) -> NbResult<Option<super::escucha::Audiolibro>> {
        let conn = self.db.connection()?;
        let Some(mut libro) = super::escucha::abrir(&conn, &self.carpeta, seccion)? else {
            return Ok(None);
        };
        drop(conn);
        // Los guardados se vuelven a mirar una vez por arranque: hasta la 1.1.0, los
        // capítulos que comparten archivo en el libro caían todos en su principio.
        let mirado = !self
            .mirados
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(seccion.to_owned());
        if libro.chapters.is_empty() || !mirado {
            self.situar_capitulos(&mut libro);
        }
        Ok(Some(libro))
    }

    /// Sitúa los capítulos del índice en el audio y los guarda, si el documento se
    /// deja abrir. Que no se deje no es un fallo: suena igual, sin ellos.
    fn situar_capitulos(&self, libro: &mut super::escucha::Audiolibro) {
        let situados = self
            .documentos
            .abrir(&libro.edition_id)
            .and_then(|documento| documento.navigation())
            .map(|indice| super::escucha::capitulos(&indice, &libro.marks, libro.duration_ms));
        let Ok(capitulos) = situados else {
            return;
        };
        if capitulos == libro.chapters {
            return;
        }
        if let Err(fallo) =
            super::escucha::guardar_capitulos(&self.db, &libro.section_id, &capitulos)
        {
            tracing::warn!(error = %fallo, "no se guardaron los capítulos de un audiolibro");
        }
        libro.chapters = capitulos;
    }

    /// Los audiolibros de esta instalación cuyo archivo sigue en disco.
    ///
    /// # Errors
    ///
    /// [`NbError::StorageFailure`] si la base no responde.
    pub fn estanteria(
        &self,
        limite: u32,
        desde: u32,
    ) -> NbResult<Vec<super::escucha::EnEstanteria>> {
        let conn = self.db.connection()?;
        super::escucha::estanteria(&conn, &self.carpeta, limite, desde)
    }

    /// La voz con la que se lee un alcance: la pedida o, si no se pide ninguna, la que
    /// corresponde al idioma de su libro. Se resuelve por libro y no al encolar, porque
    /// una colección puede tenerlos en varios idiomas.
    fn voz_para(&self, alcance: &Alcance, voz: Option<&str>) -> String {
        let idioma = self.db.connection().ok().and_then(|conn| {
            conn.query_row(
                "SELECT coalesce(e.language, w.original_language)
                 FROM editions e JOIN works w ON w.id = e.work_id WHERE e.id = ?1",
                [alcance.edicion()],
                |fila| fila.get::<_, Option<String>>(0),
            )
            .ok()
            .flatten()
        });
        self.voz.elegir(voz, idioma.as_deref())
    }

    /// Los fragmentos del alcance, con su locator y en el orden del documento.
    fn fragmentos(&self, alcance: &Alcance) -> NbResult<Vec<FragmentoNarrable>> {
        let documento = self.documentos.abrir(alcance.edicion())?;
        let todos = documento.narration_chunks(crate::search::FRAGMENTO)?;

        let dentro: Vec<FragmentoNarrable> = match alcance {
            Alcance::Book { .. } => todos
                .into_iter()
                .filter(|f| !f.texto.trim().is_empty())
                .collect(),
            Alcance::Chapter {
                hrefs,
                from_position,
                to_position,
                ..
            } => {
                // Sin la parte de ancla: el índice de un capítulo apunta a veces a un
                // título dentro del recurso, y los fragmentos son del recurso entero.
                let hrefs: std::collections::HashSet<&str> = hrefs
                    .iter()
                    .map(|h| h.split('#').next().unwrap_or(h))
                    .collect();
                todos
                    .into_iter()
                    .filter(|f| {
                        let dentro = match f.locator.locations.position {
                            Some(p) => {
                                from_position.is_none_or(|desde| p >= desde)
                                    && to_position.is_none_or(|hasta| p < hasta)
                            }
                            None => true,
                        };
                        dentro
                            && hrefs.contains(f.locator.href.as_str())
                            && !f.texto.trim().is_empty()
                    })
                    .collect()
            }
        };

        Ok(dentro.into_iter().take(MAXIMO_DE_FRAGMENTOS).collect())
    }

    fn trabajar(self: &Arc<Self>) {
        loop {
            let siguiente = {
                let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
                let siguiente = estado.cola.pop_front();
                if siguiente.is_none() {
                    estado.actual = None;
                }
                siguiente
            };
            let Some((alcance, voz, bytes)) = siguiente else {
                return;
            };

            // Un pánico se convierte en un fallo **con su final**: sin esto, el hilo
            // moría, `actual` se quedaba puesto para siempre, no llegaba ningún
            // `AudioJobFinished` y todo lo que se encolara después esperaba a un
            // trabajo que ya no existía.
            let resultado = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.preparar(&alcance, voz.as_deref())
            }))
            .unwrap_or_else(|_| {
                tracing::error!("la preparación de audio entró en pánico");
                Err(NbError::Internal)
            });
            // Lo que se está preparando **sigue contando como prometido hasta que
            // termina**, y no deja de contar al salir de la cola. Descontarlo al
            // empezar dejaba pasar un segundo libro mientras el primero llevaba
            // escritos cuatro megabytes de los novecientos que va a ocupar: el
            // disco todavía no sabe lo que viene, así que quien tiene que saberlo
            // es esto.
            {
                let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
                estado.bytes_encolados = estado.bytes_encolados.saturating_sub(bytes);
            }
            let (outcome, reason_code) = match resultado {
                Ok(()) => ("done", None),
                Err(NbError::Cancelled) => ("cancelled", None),
                // Quedarse sin sitio no es un fallo: lo hecho sirve, y lo que hay
                // que ofrecer -liberar sitio o subir el tope- no es "reintentar".
                // Por eso tiene desenlace propio y no cae en "failed".
                Err(NbError::StorageBudgetReached) => {
                    ("paused", Some(NbError::StorageBudgetReached.code()))
                }
                Err(error) => {
                    tracing::warn!(codigo = error.code(), "la preparación de audio se detuvo");
                    ("failed", Some(error.code()))
                }
            };
            self.bus.emit(DomainEvent::AudioJobFinished {
                edition_id: alcance.edicion().to_owned(),
                outcome,
                reason_code,
            });

            if outcome == "cancelled" || outcome == "paused" {
                let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
                estado.cola.clear();
                estado.bytes_encolados = 0;
            }
        }
    }

    /// Prepara un alcance entero. Es lo que corre en el hilo.
    fn preparar(&self, alcance: &Alcance, voz: Option<&str>) -> NbResult<()> {
        let fragmentos = self.fragmentos(alcance)?;
        let total = u32::try_from(fragmentos.len()).unwrap_or(u32::MAX);
        let elegida = self.voz_para(alcance, voz);

        let nombre = format!(
            "{}-{}.opus",
            alcance.edicion(),
            crate::library::hash_reader(
                format!(
                    "{}|{elegida}|{}",
                    alcance.clave(),
                    self.voz.revision(Some(&elegida))
                )
                .as_bytes()
            )?
            .0
            .as_str()
            .replace(':', "-")
        );
        let destino = self.carpeta.join(&nombre);
        // Se graba aparte y ocupa su sitio al terminar: cancelar no puede llevarse por
        // delante lo que ya estaba preparado.
        let haciendose = Provisional(self.carpeta.join(nombre.replace(".opus", PROVISIONAL)));

        {
            let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
            estado.actual = Some(EnCurso {
                edition_id: alcance.edicion().to_owned(),
                title: alcance.titulo().to_owned(),
                done: 0,
                total,
                remaining_ms: None,
                queued: u32::try_from(estado.cola.len()).unwrap_or(u32::MAX),
            });
        }

        let mut grabadora = super::audio::Grabadora::nueva(&haciendose.0, super::kokoro::MUESTREO)?;
        let mut marcas: Vec<(u64, u64, Locator)> = Vec::with_capacity(fragmentos.len());
        let mut lineas: Vec<LineaHecha> = Vec::new();
        let reloj = Instant::now();
        let mut desde_ms = 0_u64;
        let mut cancelado = false;
        let mut sin_sitio = false;
        // Lo que queda hasta el tope se mide **una vez**, al empezar, y a partir
        // de ahí lo que se gasta es lo que pesa este archivo. Volver a medir por
        // fragmento recorrería la caché entera -ciento cincuenta mil portadas-
        // cada dos segundos, que es más trabajo que el que vigila. Lo que otro
        // subsistema gaste mientras tanto lo ve la vuelta siguiente de la cola,
        // que sí vuelve a medir.
        let libre = self.sitio_libre();

        for (indice, fragmento) in fragmentos.iter().enumerate() {
            if self.cancelado.load(Ordering::SeqCst) {
                cancelado = true;
                break;
            }
            // Cada veinte fragmentos, porque `metadata` es una llamada al sistema
            // y veinte fragmentos son medio minuto de audio: el exceso posible es
            // de kilobytes, no de megabytes.
            if indice % 20 == 0 && indice > 0 {
                if let Some(queda) = libre {
                    let escrito = std::fs::metadata(&haciendose.0).map_or(0, |m| m.len());
                    if escrito >= queda {
                        sin_sitio = true;
                        break;
                    }
                }
            }

            // Frase a frase, para medir cuándo se dice cada una. Y se mira si hay
            // que parar entre frases: un fragmento son casi dos minutos de voz, y
            // quien cancela no tiene por qué esperarlos.
            let mut hasta_ms = desde_ms;
            for frase in
                super::frases::en_frases(&fragmento.texto, &fragmento.bloques, fragmento.abre)
            {
                if self.cancelado.load(Ordering::SeqCst) {
                    cancelado = true;
                    break;
                }
                let sonido = self.voz.sintetizar(&frase.texto, Some(&elegida), 1.0)?;
                let empieza = hasta_ms;
                hasta_ms = grabadora.anadir(&sonido.muestras)?;
                lineas.push(LineaHecha {
                    marca: marcas.len(),
                    desde_ms: empieza,
                    hasta_ms,
                    frase,
                });
            }
            if hasta_ms > desde_ms {
                marcas.push((desde_ms, hasta_ms, fragmento.locator.clone()));
                desde_ms = hasta_ms;
            }
            if cancelado {
                break;
            }

            let hechos = u32::try_from(indice + 1).unwrap_or(u32::MAX);
            self.avisar(alcance, hechos, total, reloj, desde_ms);
        }

        let duracion = grabadora.cerrar()?;
        if cancelado {
            return Err(NbError::Cancelled);
        }
        if marcas.is_empty() {
            return Err(if sin_sitio {
                NbError::StorageBudgetReached
            } else {
                NbError::DocumentNotFound
            });
        }
        let bytes = std::fs::metadata(&haciendose.0).map_or(0, |m| m.len());
        std::fs::rename(&haciendose.0, &destino).map_err(|_| NbError::StorageFailure)?;

        let guardada = self.guardar(
            alcance,
            &Hecho {
                voz: &elegida,
                archivo: &nombre,
                bytes,
                duracion_ms: duracion,
                marcas: &marcas,
                lineas: &lineas,
                parcial: sin_sitio,
            },
        )?;
        // Abrirlo es lo que sitúa los capítulos, y así ya están al escucharlo sin el
        // documento o desde el teléfono. No tenerlos no estropea lo preparado.
        let _ = self.audiolibro(&guardada);

        if sin_sitio {
            return Err(NbError::StorageBudgetReached);
        }
        Ok(())
    }

    /// Publica el avance y **el tiempo que falta según lo medido en esta pasada**.
    fn avisar(&self, alcance: &Alcance, hechos: u32, total: u32, reloj: Instant, audio_ms: u64) {
        // Con menos de tres fragmentos hechos no se dice nada: el primero incluye
        // la carga del modelo y daría una cuenta atrás de horas que después cae en
        // picado, que es la clase de número que nadie vuelve a creerse.
        let restante = (hechos >= 3 && total > hechos).then(|| {
            let por_fragmento = reloj.elapsed().as_millis() as u64 / u64::from(hechos);
            por_fragmento * u64::from(total - hechos)
        });

        let queued = {
            let mut estado = self.estado.lock().unwrap_or_else(|p| p.into_inner());
            let queued = u32::try_from(estado.cola.len()).unwrap_or(u32::MAX);
            if let Some(actual) = estado.actual.as_mut() {
                actual.done = hechos;
                actual.remaining_ms = restante;
                actual.queued = queued;
            }
            queued
        };

        self.bus.emit(DomainEvent::AudioJobProgress {
            edition_id: alcance.edicion().to_owned(),
            done: hechos,
            total,
            remaining_ms: restante,
            seconds: audio_ms / 1_000,
            queued,
        });
    }

    /// Guarda lo preparado y devuelve su identificador.
    fn guardar(&self, alcance: &Alcance, hecho: &Hecho<'_>) -> NbResult<String> {
        let Hecho {
            voz,
            archivo,
            bytes,
            duracion_ms,
            marcas,
            lineas,
            parcial,
        } = *hecho;
        let mut conn = self.db.connection()?;
        // Inmediata: en WAL, una transacción diferida que lee y después escribe
        // recibe `SQLITE_BUSY` sin respetar el plazo. Es la regla de `storage.md`.
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|_| NbError::StorageFailure)?;

        tx.execute(
            "DELETE FROM audio_sections
             WHERE edition_id = ?1 AND scope_key = ?2 AND voice = ?3 AND model_rev = ?4",
            rusqlite::params![
                alcance.edicion(),
                alcance.clave(),
                voz,
                self.voz.revision(Some(voz))
            ],
        )
        .map_err(|_| NbError::StorageFailure)?;

        let id: String = tx
            .query_row(
                "INSERT INTO audio_sections
                   (edition_id, scope_key, title, voice, model_rev, file_name, bytes,
                    duration_ms, fragments, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 RETURNING id",
                rusqlite::params![
                    alcance.edicion(),
                    alcance.clave(),
                    alcance.titulo(),
                    voz,
                    self.voz.revision(Some(voz)),
                    archivo,
                    i64::try_from(bytes).unwrap_or(i64::MAX),
                    i64::try_from(duracion_ms).unwrap_or(i64::MAX),
                    i64::try_from(marcas.len()).unwrap_or(i64::MAX),
                    if parcial { "partial" } else { "ready" },
                ],
                |fila| fila.get(0),
            )
            .map_err(|_| NbError::StorageFailure)?;

        {
            let mut insertar = tx
                .prepare(
                    "INSERT INTO audio_marks (section_id, ordinal, start_ms, end_ms, anchor)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                )
                .map_err(|_| NbError::StorageFailure)?;
            for (orden, (desde, hasta, locator)) in marcas.iter().enumerate() {
                let ancla = serde_json::to_string(locator).map_err(|_| NbError::Internal)?;
                insertar
                    .execute(rusqlite::params![
                        &id,
                        i64::try_from(orden).unwrap_or(i64::MAX),
                        i64::try_from(*desde).unwrap_or(i64::MAX),
                        i64::try_from(*hasta).unwrap_or(i64::MAX),
                        ancla,
                    ])
                    .map_err(|_| NbError::StorageFailure)?;
            }
            let mut insertar = tx
                .prepare(
                    "INSERT INTO audio_lines
                       (section_id, ordinal, mark, start_ms, end_ms, text, paragraph)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )
                .map_err(|_| NbError::StorageFailure)?;
            // Una línea que no sonó -tres asteriscos- no tiene marca ni tiempo.
            for (orden, linea) in lineas
                .iter()
                .filter(|l| l.hasta_ms > l.desde_ms && l.marca < marcas.len())
                .enumerate()
            {
                insertar
                    .execute(rusqlite::params![
                        &id,
                        i64::try_from(orden).unwrap_or(i64::MAX),
                        i64::try_from(linea.marca).unwrap_or(i64::MAX),
                        i64::try_from(linea.desde_ms).unwrap_or(i64::MAX),
                        i64::try_from(linea.hasta_ms).unwrap_or(i64::MAX),
                        linea.frase.texto,
                        linea.frase.parrafo,
                    ])
                    .map_err(|_| NbError::StorageFailure)?;
            }
        }

        tx.commit().map_err(|_| NbError::StorageFailure)?;
        Ok(id)
    }
}

#[cfg(test)]
mod tests_sitio {
    use super::{recortar_muestra, sitio_para_audio, Alcance, MARGEN_DE_DISCO, PISO_DE_AUDIO};

    #[test]
    fn dos_capitulos_de_un_pdf_no_se_guardan_con_la_misma_clave() {
        let capitulo = |href: &str, desde, hasta| Alcance::Chapter {
            edition_id: "e".into(),
            hrefs: vec![href.into()],
            from_position: desde,
            to_position: hasta,
            title: String::new(),
        };
        let primero = capitulo("/", Some(1), Some(9)).clave();
        assert_ne!(primero, capitulo("/", Some(9), None).clave());
        assert!(!primero.is_empty());
        // Un EPUB conserva la suya: lo ya preparado se sigue encontrando.
        assert_eq!(capitulo("c1.xhtml", None, None).clave(), "c1.xhtml");
    }

    #[test]
    fn la_muestra_corta_al_final_de_una_frase() {
        let texto = "Primera frase. Segunda frase algo más larga. Tercera";
        assert_eq!(recortar_muestra(texto, 30), "Primera frase.");
        assert_eq!(recortar_muestra(texto, 500), texto);
    }

    #[test]
    fn la_muestra_sin_frases_corta_en_un_espacio_y_respeta_los_acentos() {
        assert_eq!(recortar_muestra("canción árbol núcleo", 10), "canción");
        assert_eq!(recortar_muestra("ñññññññññññ", 4), "ññññ");
    }

    #[test]
    fn una_biblioteca_pequena_deja_preparar_audio() {
        // 200 KB de EPUB al 20 %: el porcentaje solo daría 40 KB.
        assert_eq!(
            sitio_para_audio(40_000, PISO_DE_AUDIO, 1_500_000, None),
            PISO_DE_AUDIO - 1_500_000
        );
    }

    #[test]
    fn una_biblioteca_grande_conserva_su_porcentaje() {
        let tope = 10 * PISO_DE_AUDIO;
        assert_eq!(
            sitio_para_audio(tope, PISO_DE_AUDIO, 1_000, None),
            tope - 1_000
        );
    }

    #[test]
    fn nunca_promete_mas_de_lo_que_hay_en_disco() {
        let disco = MARGEN_DE_DISCO + 5_000_000;
        assert_eq!(
            sitio_para_audio(0, PISO_DE_AUDIO, 0, Some(disco)),
            5_000_000
        );
        assert_eq!(
            sitio_para_audio(0, PISO_DE_AUDIO, 0, Some(MARGEN_DE_DISCO / 2)),
            0
        );
    }

    #[test]
    fn lo_derivado_por_encima_del_tope_no_deja_sitio() {
        assert_eq!(
            sitio_para_audio(0, PISO_DE_AUDIO, PISO_DE_AUDIO + 1, None),
            0
        );
    }
}
