//! Protocolo de portadas para la interfaz: servicio directo con caché en disco y memoria.
//!
//! La interfaz pide `portada://localhost/<clase>/<id>/<tamaño>` (`http://portada.localhost/...`
//! en Windows) y el runtime resuelve el recurso, lo reduce si hace falta y devuelve los bytes
//! con cabeceras HTTP estables. Así las vistas no reciben rutas absolutas del disco ni sufren
//! dobles pasadas de reemplazo en la cuadrícula.

use std::collections::{HashMap, VecDeque};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use image::imageops::FilterType;
use rusqlite::OptionalExtension;

use crate::covers;
use crate::db::Database;
use crate::error::{NbError, NbResult};
use crate::paths::AppPaths;
use crate::security;

/// Tamaños discretos de entrega en píxeles de ancho.
pub const TAMANOS: [u32; 4] = [96, 200, 400, 640];

/// Límite de entradas en la caché de memoria del proceso.
const MAX_ENTRADAS_RAM: usize = 256;

/// Límite de bytes totales retenidos en memoria (24 MiB).
const MAX_BYTES_RAM: usize = 24 * 1024 * 1024;

/// Límite de píxeles al decodificar una imagen de origen.
const MAXIMO_PIXELES: u64 = 40_000_000;

/// Calidad JPEG de las miniaturas derivadas bajo demanda.
const CALIDAD_JPEG: u8 = 82;

/// Qué entidad pide la URL `portada://`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clase {
    Libro,
    Autor,
}

impl Clase {
    const fn prefijo(self) -> &'static str {
        match self {
            Self::Libro => "libro",
            Self::Autor => "autor",
        }
    }
}

/// Petición interpretada desde la ruta del protocolo `portada://`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peticion {
    pub clase: Clase,
    pub id: String,
    /// `None` sirve la miniatura canónica de 400 px o el archivo original disponible.
    pub tamano: Option<u32>,
}

struct EntradaMemoria {
    bytes: Vec<u8>,
    mime: &'static str,
}

#[derive(Default)]
struct CacheMemoria {
    entradas: HashMap<String, EntradaMemoria>,
    orden: VecDeque<String>,
    bytes_totales: usize,
}

impl CacheMemoria {
    fn obtener(&self, clave: &str) -> Option<(Vec<u8>, &'static str)> {
        self.entradas.get(clave).map(|e| (e.bytes.clone(), e.mime))
    }

    fn insertar(&mut self, clave: String, bytes: Vec<u8>, mime: &'static str) {
        let peso = bytes.len();
        if peso > MAX_BYTES_RAM / 2 {
            return;
        }
        if let Some(previa) = self.entradas.remove(&clave) {
            self.bytes_totales = self.bytes_totales.saturating_sub(previa.bytes.len());
            self.orden.retain(|k| k != &clave);
        }
        while (self.entradas.len() >= MAX_ENTRADAS_RAM
            || self.bytes_totales.saturating_add(peso) > MAX_BYTES_RAM)
            && !self.orden.is_empty()
        {
            if let Some(antigua) = self.orden.pop_front() {
                if let Some(retirada) = self.entradas.remove(&antigua) {
                    self.bytes_totales = self.bytes_totales.saturating_sub(retirada.bytes.len());
                }
            }
        }
        self.bytes_totales = self.bytes_totales.saturating_add(peso);
        self.orden.push_back(clave.clone());
        self.entradas.insert(clave, EntradaMemoria { bytes, mime });
    }

    fn invalidar_prefijo(&mut self, prefijo: &str) {
        let quitar: Vec<String> = self
            .entradas
            .keys()
            .filter(|k| k.starts_with(prefijo))
            .cloned()
            .collect();
        for clave in quitar {
            if let Some(retirada) = self.entradas.remove(&clave) {
                self.bytes_totales = self.bytes_totales.saturating_sub(retirada.bytes.len());
            }
            self.orden.retain(|k| k != &clave);
        }
    }

    fn limpiar(&mut self) {
        self.entradas.clear();
        self.orden.clear();
        self.bytes_totales = 0;
    }
}

fn cache_ram() -> &'static Mutex<CacheMemoria> {
    static CACHE: OnceLock<Mutex<CacheMemoria>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(CacheMemoria::default()))
}

fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Interpreta la ruta de una URL `portada://`: `/libro/<id>/<tamano>` o `/autor/<id>/<tamano>`.
///
/// Rechaza cualquier forma fuera de contrato, separadores extra o caracteres que
/// puedan introducir recorrido de rutas.
#[must_use]
pub fn interpretar(ruta: &str) -> Option<Peticion> {
    let limpia = ruta.split('?').next().unwrap_or(ruta);
    let mut partes = limpia.trim_start_matches('/').split('/');
    let clase = match partes.next()? {
        "libro" => Clase::Libro,
        "autor" => Clase::Autor,
        _ => return None,
    };
    let id = partes.next()?;
    if !id_valido(id) {
        return None;
    }
    let tamano = match partes.next() {
        None | Some("" | "original") => None,
        Some(t) => {
            let pedido = t.parse::<u32>().ok().filter(|v| *v > 0)?;
            Some(
                TAMANOS
                    .iter()
                    .copied()
                    .find(|x| *x >= pedido)
                    .unwrap_or(TAMANOS[TAMANOS.len() - 1]),
            )
        }
    };
    if partes.next().is_some() {
        return None;
    }
    Some(Peticion {
        clase,
        id: id.to_owned(),
        tamano,
    })
}

fn clave_cache(p: &Peticion) -> String {
    match p.tamano {
        Some(t) => format!("{}:{}:{t}", p.clase.prefijo(), p.id),
        None => format!("{}:{}:orig", p.clase.prefijo(), p.id),
    }
}

/// Invalida las entradas en memoria y miniaturas derivadas en disco para una edición.
pub fn invalidar_libro(paths: &AppPaths, edition_id: &str) {
    if !id_valido(edition_id) {
        return;
    }
    if let Ok(mut ram) = cache_ram().lock() {
        ram.invalidar_prefijo(&format!("libro:{edition_id}:"));
    }
    let mini_dir = paths.cache.join("portadas").join("mini");
    for t in TAMANOS {
        let _ = std::fs::remove_file(mini_dir.join(format!("{edition_id}-{t}.jpg")));
    }
}

/// Invalida las entradas en memoria para un autor.
pub fn invalidar_autor(paths: &AppPaths, autor_id: &str) {
    if !id_valido(autor_id) {
        return;
    }
    if let Ok(mut ram) = cache_ram().lock() {
        ram.invalidar_prefijo(&format!("autor:{autor_id}:"));
    }
    let mini_dir = paths.cache.join("autores").join("mini");
    for t in TAMANOS {
        let _ = std::fs::remove_file(mini_dir.join(format!("{autor_id}-{t}.jpg")));
    }
}

/// Vacía la caché de memoria de portadas (útil al reiniciar o vaciar biblioteca).
pub fn limpiar_cache_memoria() {
    if let Ok(mut ram) = cache_ram().lock() {
        ram.limpiar();
    }
}

fn mime_de_bytes(bytes: &[u8], ruta: &Path) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "image/webp";
    }
    if bytes.starts_with(b"GIF8") {
        return "image/gif";
    }
    if bytes
        .iter()
        .take(64)
        .copied()
        .collect::<Vec<_>>()
        .windows(4)
        .any(|w| w.eq_ignore_ascii_case(b"<svg"))
    {
        return "image/svg+xml";
    }
    match ruta
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("gif") => "image/gif",
        _ => "image/jpeg",
    }
}

fn reducir_a_jpeg(bytes: &[u8], ancho_objetivo: u32) -> Option<Vec<u8>> {
    let mut lector = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limites = image::Limits::default();
    limites.max_image_width = Some(20_000);
    limites.max_image_height = Some(20_000);
    limites.max_alloc = Some(MAXIMO_PIXELES * 4);
    lector.limits(limites);

    let imagen = lector.decode().ok()?;
    if imagen.width() <= ancho_objetivo {
        return None;
    }
    let alto =
        (u64::from(imagen.height()) * u64::from(ancho_objetivo) / u64::from(imagen.width())).max(1);
    let alto = u32::try_from(alto).ok()?;
    let reducida = imagen.resize_exact(ancho_objetivo, alto, FilterType::Triangle);
    let rgb = reducida.to_rgb8();

    let mut salida = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut salida, CALIDAD_JPEG)
        .encode_image(&rgb)
        .ok()?;
    Some(salida)
}

fn escribir_miniatura_disco(destino: &Path, bytes: &[u8]) {
    if let Some(dir) = destino.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let temporal = destino.with_extension(format!("{}.parcial", std::process::id()));
    if std::fs::write(&temporal, bytes).is_ok() && std::fs::rename(&temporal, destino).is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
}

fn ruta_portada_libro(
    db: &Database,
    paths: &AppPaths,
    edition_id: &str,
) -> NbResult<Option<PathBuf>> {
    let conn = db.connection()?;
    let nombre: Option<String> = conn
        .query_row(
            "SELECT cover_path FROM editions WHERE id = ?1",
            [edition_id],
            |f| f.get(0),
        )
        .optional()
        .map_err(|_| NbError::StorageFailure)?
        .flatten();
    let Some(nombre) = nombre else {
        return Ok(None);
    };
    let dir_portadas = paths.cache.join("portadas");
    // Solo nombres de archivo planos: evita escapar de `cache/portadas`.
    if nombre.contains('/') || nombre.contains('\\') || nombre.contains("..") {
        return Ok(None);
    }
    let Some(candidata) = covers::para_rejilla(&dir_portadas, &nombre) else {
        return Ok(None);
    };
    let verificada = security::resolve_within(&dir_portadas, &candidata)?;
    Ok(Some(verificada))
}

fn ruta_retrato_autor(paths: &AppPaths, autor_id: &str) -> NbResult<Option<PathBuf>> {
    let dir_autores = paths.cache.join("autores");
    if !dir_autores.is_dir() {
        return Ok(None);
    }
    for ext in ["webp", "jpg", "jpeg", "png"] {
        let candidata = dir_autores.join(format!("{autor_id}.{ext}"));
        if candidata.is_file() {
            let verificada = security::resolve_within(&dir_autores, &candidata)?;
            return Ok(Some(verificada));
        }
    }
    Ok(None)
}

/// Resuelve y sirve los bytes y el tipo MIME de una portada o retrato.
///
/// # Errors
///
/// - [`NbError::FileNotFound`] si la entidad no tiene imagen disponible.
/// - [`NbError::StorageFailure`] si falla la lectura de base de datos o disco.
pub fn servir(
    db: &Database,
    paths: &AppPaths,
    peticion: &Peticion,
) -> NbResult<(Vec<u8>, &'static str)> {
    let clave = clave_cache(peticion);
    if let Ok(ram) = cache_ram().lock() {
        if let Some(hit) = ram.obtener(&clave) {
            return Ok(hit);
        }
    }

    let (ruta_base, dir_mini) = match peticion.clase {
        Clase::Libro => (
            ruta_portada_libro(db, paths, &peticion.id)?,
            paths.cache.join("portadas").join("mini"),
        ),
        Clase::Autor => (
            ruta_retrato_autor(paths, &peticion.id)?,
            paths.cache.join("autores").join("mini"),
        ),
    };

    let Some(ruta_archivo) = ruta_base else {
        return Err(NbError::FileNotFound);
    };

    // Para tamaños más pequeños que la miniatura canónica (400 px), cachea la variante en disco.
    if let Some(tamano) = peticion.tamano.filter(|t| *t < 400) {
        let en_disco = dir_mini.join(format!("{}-{tamano}.jpg", peticion.id));
        if let Ok(bytes) = std::fs::read(&en_disco) {
            if let Ok(mut ram) = cache_ram().lock() {
                ram.insertar(clave, bytes.clone(), "image/jpeg");
            }
            return Ok((bytes, "image/jpeg"));
        }
        let originales = std::fs::read(&ruta_archivo).map_err(|_| NbError::FileNotFound)?;
        if let Some(reducidos) = reducir_a_jpeg(&originales, tamano) {
            escribir_miniatura_disco(&en_disco, &reducidos);
            if let Ok(mut ram) = cache_ram().lock() {
                ram.insertar(clave, reducidos.clone(), "image/jpeg");
            }
            return Ok((reducidos, "image/jpeg"));
        }
        let mime = mime_de_bytes(&originales, &ruta_archivo);
        if let Ok(mut ram) = cache_ram().lock() {
            ram.insertar(clave, originales.clone(), mime);
        }
        return Ok((originales, mime));
    }

    let bytes = std::fs::read(&ruta_archivo).map_err(|_| NbError::FileNotFound)?;
    let mime = mime_de_bytes(&bytes, &ruta_archivo);
    if let Ok(mut ram) = cache_ram().lock() {
        ram.insertar(clave, bytes.clone(), mime);
    }
    Ok((bytes, mime))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::catalog::{Edition, NewEdition, NewWork, Work};
    use image::{Rgb, RgbImage};

    #[test]
    fn interpretar_solo_acepta_rutas_con_forma_exacta() {
        assert_eq!(
            interpretar("/libro/ed-123_abc/180"),
            Some(Peticion {
                clase: Clase::Libro,
                id: "ed-123_abc".to_owned(),
                tamano: Some(200),
            })
        );
        assert_eq!(
            interpretar("/libro/ed-1/400?v=2"),
            Some(Peticion {
                clase: Clase::Libro,
                id: "ed-1".to_owned(),
                tamano: Some(400),
            })
        );
        assert_eq!(
            interpretar("/autor/aut_42/96"),
            Some(Peticion {
                clase: Clase::Autor,
                id: "aut_42".to_owned(),
                tamano: Some(96),
            })
        );
        assert_eq!(
            interpretar("/libro/ed-1"),
            Some(Peticion {
                clase: Clase::Libro,
                id: "ed-1".to_owned(),
                tamano: None,
            })
        );
        for invalida in [
            "",
            "/",
            "/libro/../etc/passwd",
            "/libro/ed-1/400/extra",
            "/disco/1/400",
            "/libro/con%20espacio/400",
            "/libro/ed-1/0",
            "/autor/a/b/c",
        ] {
            assert_eq!(interpretar(invalida), None, "debió rechazarse: {invalida}");
        }
    }

    #[test]
    fn sirve_portada_de_libro_con_cache_y_retrato_de_autor_ausente_limpio() {
        let base = crate::paths::temporal_de_pruebas()
            .join(format!("nb-portadas-proto-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let paths = AppPaths {
            data: base.join("data"),
            config: base.join("config"),
            cache: base.join("cache"),
            logs: base.join("logs"),
        };
        std::fs::create_dir_all(&paths.cache).expect("directorios");
        let db = Database::open_in_memory().expect("db");

        let edition = {
            let conn = db.connection().expect("conn");
            let work = Work::create(
                &conn,
                &NewWork {
                    canonical_title: "Novela de prueba".to_owned(),
                    original_language: None,
                },
            )
            .expect("work");
            let edition = Edition::create(
                &conn,
                &NewEdition {
                    work_id: work.id,
                    title: "Novela de prueba".to_owned(),
                    subtitle: None,
                    publisher: None,
                    published_date: None,
                    edition_statement: None,
                    language: None,
                    series_title: None,
                    series_index: None,
                },
            )
            .expect("edition");
            conn.execute(
                "UPDATE editions SET cover_path = ?1 WHERE id = ?2",
                rusqlite::params![format!("{}.png", edition.id), edition.id],
            )
            .expect("cover_path");
            edition
        };

        let dir_portadas = paths.cache.join("portadas");
        std::fs::create_dir_all(&dir_portadas).expect("portadas dir");
        RgbImage::from_pixel(600, 900, Rgb([40, 100, 160]))
            .save(dir_portadas.join(format!("{}.png", edition.id)))
            .expect("guardar png");

        limpiar_cache_memoria();

        let peticion = interpretar(&format!("/libro/{}/200", edition.id)).expect("peticion");
        let (bytes, mime) = servir(&db, &paths, &peticion).expect("servir");
        assert_eq!(mime, "image/jpeg");
        let img = image::load_from_memory(&bytes).expect("decode");
        assert_eq!(img.width(), 200);
        assert!(paths
            .cache
            .join("portadas/mini")
            .join(format!("{}-200.jpg", edition.id))
            .is_file());

        // Segunda petición llega desde caché en memoria.
        let (bytes2, mime2) = servir(&db, &paths, &peticion).expect("servir cache");
        assert_eq!(mime2, "image/jpeg");
        assert_eq!(bytes, bytes2);

        // Autor sin retrato devuelve FileNotFound limpio.
        let autor = interpretar("/autor/autor_inexistente/96").expect("autor");
        assert_eq!(servir(&db, &paths, &autor), Err(NbError::FileNotFound));

        // Con retrato presente en cache/autores, se sirve correctamente.
        let dir_autores = paths.cache.join("autores");
        std::fs::create_dir_all(&dir_autores).expect("autores dir");
        RgbImage::from_pixel(240, 240, Rgb([180, 90, 50]))
            .save(dir_autores.join("aut_1.png"))
            .expect("guardar autor");
        let autor_ok = interpretar("/autor/aut_1/96").expect("autor ok");
        let (bytes_aut, mime_aut) = servir(&db, &paths, &autor_ok).expect("servir autor");
        assert_eq!(mime_aut, "image/jpeg");
        assert_eq!(
            image::load_from_memory(&bytes_aut).expect("decode").width(),
            96
        );

        let _ = std::fs::remove_dir_all(&base);
    }
}
