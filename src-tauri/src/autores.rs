//! Resolución y caché local de retratos de autores desde Wikidata y Wikimedia Commons.
//!
//! Sigue exactamente el criterio de `NB_Books_Mobile`:
//! - Solo se consulta si el usuario lo permite desde Ajustes y la puerta de red lo autoriza.
//! - Se envía únicamente el nombre del autor; nunca datos de la biblioteca ni del equipo.
//! - Se verifica en Wikidata (`P31 = Q5`, persona física, y `P106` oficio literario/académico)
//!   para evitar retratos de homónimos, y se descarga la miniatura a 400 px desde Commons
//!   conservando autoría, licencia y página de atribución en `cache/autores/indice-v2.json`.
//! - Los intentos sin foto no se reintentan hasta pasados 30 días.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::db::Database;
use crate::error::{NbError, NbResult};
use crate::net::{Network, Purpose};
use crate::paths::AppPaths;
use crate::settings::{self, SettingKey, SettingValue};

/// Cuántos autores se resuelven como máximo por petición desde la interfaz.
pub const MAXIMO_LOTE: usize = 24;

/// Reintento cuando un autor no devolvió foto en Wikidata/Commons: 30 días.
const REINTENTO_SIN_FOTO_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// Límite de descarga por retrato (4 MiB).
const MAXIMO_RETRATO: usize = 4 * 1024 * 1024;

/// Anfitriones de Wikimedia permitidos para retratos de autores.
pub const ANFITRIONES_WIKIMEDIA: [&str; 4] = [
    "www.wikidata.org",
    "commons.wikimedia.org",
    "upload.wikimedia.org",
    "thumb.wikimedia.org",
];

const OCUPACIONES_AUTOR: [&str; 19] = [
    "Q36180",    // escritor
    "Q6625963",  // novelista
    "Q49757",    // poeta
    "Q482980",   // autor
    "Q214917",   // dramaturgo
    "Q11774202", // ensayista
    "Q4853732",  // escritor de literatura infantil
    "Q18844224", // escritor de ciencia ficción
    "Q1930187",  // periodista
    "Q4964182",  // filósofo
    "Q1231865",  // pedagogo
    "Q201788",   // historiador
    "Q901",      // científico
    "Q1622272",  // profesor universitario
    "Q28389",    // guionista
    "Q333634",   // traductor
    "Q15949613", // cuentista
    "Q12144794", // prosista
    "Q3332711",  // escritor de ficción
];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct EntradaIndice {
    #[serde(default)]
    archivo: Option<String>,
    #[serde(default)]
    buscada_ms: i64,
    #[serde(default)]
    autoria: String,
    #[serde(default)]
    licencia: String,
    #[serde(default)]
    pagina: String,
}

/// Estado de retrato de un autor expuesto hacia la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct AuthorPhoto {
    pub name: String,
    pub author_id: String,
    pub has_photo: bool,
    pub attribution: String,
    pub license: String,
    pub page_url: String,
}

/// Respuesta acotada de resolución de retratos de un lote de autores.
///
/// Cota: `photos.len() <= MAXIMO_LOTE`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct AuthorPhotosLookup {
    /// Cota: [`MAXIMO_LOTE`].
    pub photos: Vec<AuthorPhoto>,
    pub needs_consent: bool,
    pub network_disabled: bool,
}

/// Identificador determinista válido para URL `portada://autor/<id>` y nombres de archivo.
#[must_use]
pub fn clave_autor(nombre: &str) -> String {
    let normalizado = nombre
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    let digest = Sha256::digest(normalizado.as_bytes());
    let mut salida = String::with_capacity(24);
    for b in digest.iter().take(12) {
        use std::fmt::Write as _;
        let _ = write!(&mut salida, "{b:02x}");
    }
    salida
}

fn ahora_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn hay_que_buscar(entrada: Option<&EntradaIndice>, ahora: i64, dir_autores: &Path) -> bool {
    let Some(f) = entrada else {
        return true;
    };
    if let Some(ref archivo) = f.archivo {
        return !dir_autores.join(archivo).is_file();
    }
    ahora.saturating_sub(f.buscada_ms) > REINTENTO_SIN_FOTO_MS
}

/// Índice actual. El de versiones anteriores (`indice.json`) pudo grabar «sin foto»
/// por los 403 de Wikimedia al User-Agent antiguo: de él solo se heredan los retratos
/// descargados; las búsquedas fallidas se vuelven a intentar.
const INDICE: &str = "indice-v2.json";
const INDICE_ANTERIOR: &str = "indice.json";

fn leer_indice(dir_autores: &Path) -> HashMap<String, EntradaIndice> {
    if let Ok(contenido) = std::fs::read_to_string(dir_autores.join(INDICE)) {
        return serde_json::from_str(&contenido).unwrap_or_default();
    }
    let Ok(contenido) = std::fs::read_to_string(dir_autores.join(INDICE_ANTERIOR)) else {
        return HashMap::new();
    };
    let mut anterior: HashMap<String, EntradaIndice> =
        serde_json::from_str(&contenido).unwrap_or_default();
    anterior.retain(|_, e| e.archivo.is_some());
    anterior
}

fn guardar_indice(dir_autores: &Path, indice: &HashMap<String, EntradaIndice>) {
    let _ = std::fs::create_dir_all(dir_autores);
    let ruta = dir_autores.join(INDICE);
    let temporal = dir_autores.join(format!("indice.{}.parcial", std::process::id()));
    if let Ok(json) = serde_json::to_string_pretty(indice) {
        if std::fs::write(&temporal, json).is_ok() && std::fs::rename(&temporal, &ruta).is_err() {
            let _ = std::fs::remove_file(&temporal);
        }
    }
}

fn codificar_param(valor: &str) -> String {
    let mut out = String::with_capacity(valor.len() * 2);
    for &b in valor.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            otro => {
                use std::fmt::Write as _;
                let _ = write!(&mut out, "%{otro:02X}");
            }
        }
    }
    out
}

fn idioma_corto(idioma: &str) -> &'static str {
    match idioma.split('-').next().unwrap_or("en") {
        "es" => "es",
        "pt" => "pt",
        _ => "en",
    }
}

fn valores_item(lista: Option<&serde_json::Value>) -> HashSet<String> {
    let mut salida = HashSet::new();
    let Some(items) = lista.and_then(serde_json::Value::as_array) else {
        return salida;
    };
    for c in items {
        if let Some(id) = c
            .get("mainsnak")
            .and_then(|m| m.get("datavalue"))
            .and_then(|d| d.get("value"))
            .and_then(|v| v.get("id"))
            .and_then(serde_json::Value::as_str)
        {
            salida.insert(id.to_owned());
        }
    }
    salida
}

/// Selecciona el nombre de archivo de Commons (`P18`) del primer candidato de Wikidata
/// que sea persona física (`P31 = Q5`) y tenga al menos un oficio de [`OCUPACIONES_AUTOR`].
#[must_use]
pub fn archivo_de_autor(entidades: &serde_json::Value, ids: &[String]) -> Option<String> {
    let todas = entidades.get("entities")?.as_object()?;
    for id in ids {
        let Some(claims) = todas
            .get(id)
            .and_then(|e| e.get("claims"))
            .and_then(serde_json::Value::as_object)
        else {
            continue;
        };
        let instancias = valores_item(claims.get("P31"));
        let oficios = valores_item(claims.get("P106"));
        if !instancias.contains("Q5") || !OCUPACIONES_AUTOR.iter().any(|o| oficios.contains(*o)) {
            continue;
        }
        if let Some(lista) = claims.get("P18").and_then(serde_json::Value::as_array) {
            for c in lista {
                if let Some(nombre) = c
                    .get("mainsnak")
                    .and_then(|m| m.get("datavalue"))
                    .and_then(|d| d.get("value"))
                    .and_then(serde_json::Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    return Some(nombre.to_owned());
                }
            }
        }
    }
    None
}

/// Limpia etiquetas HTML simples y entidades comunes de `extmetadata` de Wikimedia.
#[must_use]
pub fn texto_plano(html: &str) -> String {
    let mut sin_etiquetas = String::with_capacity(html.len());
    let mut dentro = false;
    for ch in html.chars() {
        match ch {
            '<' => dentro = true,
            '>' => dentro = false,
            _ if !dentro => sin_etiquetas.push(ch),
            _ => {}
        }
    }
    let decoded = sin_etiquetas
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Debug, PartialEq, Eq)]
struct ImagenCommons {
    url: String,
    autoria: String,
    licencia: String,
    pagina: String,
}

fn imagen_de_commons(respuesta: &serde_json::Value) -> Option<ImagenCommons> {
    let paginas = respuesta
        .get("query")
        .and_then(|q| q.get("pages"))
        .and_then(serde_json::Value::as_object)?;
    for p in paginas.values() {
        let Some(info) = p
            .get("imageinfo")
            .and_then(serde_json::Value::as_array)
            .and_then(|a| a.first())
        else {
            continue;
        };
        let url_bruta = info
            .get("thumburl")
            .or_else(|| info.get("url"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let Ok(host) = crate::net::host_de(url_bruta) else {
            continue;
        };
        if !ANFITRIONES_WIKIMEDIA.contains(&host.as_str()) {
            continue;
        }
        // Quitar query string opcional manteniendo URL HTTPS limpia.
        let url_limpia = url_bruta.split('?').next().unwrap_or(url_bruta).to_owned();
        let meta = info
            .get("extmetadata")
            .and_then(serde_json::Value::as_object);
        let campo = |clave: &str| -> String {
            meta.and_then(|m| m.get(clave))
                .and_then(|v| v.get("value"))
                .and_then(serde_json::Value::as_str)
                .map(texto_plano)
                .unwrap_or_default()
        };
        return Some(ImagenCommons {
            url: url_limpia,
            autoria: campo("Artist"),
            licencia: campo("LicenseShortName"),
            pagina: info
                .get("descriptionurl")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_owned(),
        });
    }
    None
}

fn extension_de_bytes(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        "jpg"
    }
}

struct FotoDescargada {
    bytes: Vec<u8>,
    ext: &'static str,
    autoria: String,
    licencia: String,
    pagina: String,
}

/// Clasifica la respuesta: `Ok(true)` si sirve, `Ok(false)` si el recurso no existe
/// (ausencia real, cacheable) y `Err` en cualquier otro estado. Un 403 por cabecera
/// rechazada, un 429 por límite o un 5xx son transitorios y nunca deben grabar la
/// caché negativa de 30 días.
fn respuesta_util(status: u16) -> NbResult<bool> {
    match status {
        200 => Ok(true),
        404 | 410 => Ok(false),
        _ => Err(NbError::NetworkFailure),
    }
}

/// Normaliza el nombre tal como suele venir en los metadatos: primer autor de una
/// lista (`,` con varios, `;`, `&`, ` y `/` and `) y `"Apellido, Nombre"` invertido.
pub fn nombre_para_buscar(bruto: &str) -> String {
    let limpio = bruto.trim();
    let primero = limpio
        .split([';', '&'])
        .next()
        .unwrap_or(limpio)
        .split(" and ")
        .next()
        .unwrap_or(limpio)
        .split(" y ")
        .next()
        .unwrap_or(limpio)
        .trim();
    let partes: Vec<&str> = primero
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    match partes.as_slice() {
        // "Apellido, Nombre": una sola coma y la parte tras ella sin más espacios que nombres.
        [apellido, nombre] if !apellido.contains(' ') || nombre.split(' ').count() <= 3 => {
            if apellido.split(' ').count() <= 3 {
                format!("{nombre} {apellido}")
            } else {
                (*apellido).to_owned()
            }
        }
        // Varios autores separados por comas: el primero.
        [primero, ..] => (*primero).to_owned(),
        [] => primero.to_owned(),
    }
}

fn buscar_en_wikimedia(
    db: &Database,
    net: &Arc<Network>,
    nombre: &str,
    idioma: &str,
) -> NbResult<Option<FotoDescargada>> {
    let conn = db.connection()?;
    let lang = idioma_corto(idioma);
    let nombre = nombre_para_buscar(nombre);
    let nombre = nombre.as_str();
    let url_busqueda = format!(
        "https://www.wikidata.org/w/api.php?action=wbsearchentities\
         &search={}&language={lang}&uselang={lang}&type=item&limit=7&format=json",
        codificar_param(nombre)
    );
    let res_busqueda = net.get(&conn, &url_busqueda, Purpose::Metadata)?;
    if !respuesta_util(res_busqueda.status)? {
        return Ok(None);
    }
    let json_busqueda: serde_json::Value =
        serde_json::from_slice(&res_busqueda.body).map_err(|_| NbError::NetworkFailure)?;
    let ids: Vec<String> = json_busqueda
        .get("search")
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|e| e.get("id").and_then(serde_json::Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if ids.is_empty() {
        return Ok(None);
    }

    let url_entidades = format!(
        "https://www.wikidata.org/w/api.php?action=wbgetentities&ids={}&props=claims&format=json",
        codificar_param(&ids.join("|"))
    );
    let res_entidades = net.get(&conn, &url_entidades, Purpose::Metadata)?;
    if !respuesta_util(res_entidades.status)? {
        return Ok(None);
    }
    let json_entidades: serde_json::Value =
        serde_json::from_slice(&res_entidades.body).map_err(|_| NbError::NetworkFailure)?;
    let Some(archivo) = archivo_de_autor(&json_entidades, &ids) else {
        return Ok(None);
    };

    let url_info = format!(
        "https://commons.wikimedia.org/w/api.php?action=query&titles=File:{}\
         &prop=imageinfo&iiprop=url|extmetadata&iiurlwidth=400&format=json",
        codificar_param(&archivo)
    );
    let res_info = net.get(&conn, &url_info, Purpose::Metadata)?;
    if !respuesta_util(res_info.status)? {
        return Ok(None);
    }
    let json_info: serde_json::Value =
        serde_json::from_slice(&res_info.body).map_err(|_| NbError::NetworkFailure)?;
    let Some(img) = imagen_de_commons(&json_info) else {
        return Ok(None);
    };

    let res_bytes = net.get(&conn, &img.url, Purpose::Metadata)?;
    if !respuesta_util(res_bytes.status)?
        || res_bytes.body.is_empty()
        || res_bytes.body.len() > MAXIMO_RETRATO
    {
        return Ok(None);
    }
    let ext = extension_de_bytes(&res_bytes.body);
    Ok(Some(FotoDescargada {
        bytes: res_bytes.body,
        ext,
        autoria: img.autoria,
        licencia: img.licencia,
        pagina: img.pagina,
    }))
}

fn preferencia_activa(conn: &rusqlite::Connection, clave: SettingKey, defecto: bool) -> bool {
    match settings::get(conn, clave) {
        Ok(SettingValue::Flag(v)) => v,
        _ => defecto,
    }
}

/// Resuelve los retratos de un lote de autores desde caché local y, si procede, Wikimedia.
///
/// Nunca falla por falta de consentimiento ni modo sin red: devuelve las entradas resueltas
/// e indica `needs_consent` o `network_disabled` para que la interfaz informe sin molestar.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede abrir la base de datos.
pub fn resolver_lote(
    db: &Database,
    net: &Arc<Network>,
    paths: &AppPaths,
    nombres: &[String],
    idioma: &str,
) -> NbResult<AuthorPhotosLookup> {
    let dir_autores = paths.cache.join("autores");
    let mut indice = leer_indice(&dir_autores);
    let mut modifico_indice = false;

    let (habilitado, sin_red) = {
        let conn = db.connection()?;
        (
            preferencia_activa(&conn, SettingKey::AuthorPhotos, true),
            preferencia_activa(&conn, SettingKey::OfflineMode, false),
        )
    };

    let mut needs_consent = false;
    let mut network_disabled = sin_red || !habilitado;
    let mut bloqueado = network_disabled;
    let mut photos = Vec::with_capacity(nombres.len().min(MAXIMO_LOTE));
    let mut vistos = HashSet::new();
    let ahora = ahora_ms();

    for bruto in nombres.iter().take(MAXIMO_LOTE) {
        let nombre = bruto.trim();
        if nombre.is_empty() || !vistos.insert(nombre.to_owned()) {
            continue;
        }
        let author_id = clave_autor(nombre);

        if !bloqueado && hay_que_buscar(indice.get(&author_id), ahora, &dir_autores) {
            match buscar_en_wikimedia(db, net, nombre, idioma) {
                Ok(Some(foto)) => {
                    let _ = std::fs::create_dir_all(&dir_autores);
                    let archivo = format!("{author_id}.{}", foto.ext);
                    let destino = dir_autores.join(&archivo);
                    let temporal =
                        dir_autores.join(format!("{author_id}.{}.parcial", std::process::id()));
                    if std::fs::write(&temporal, &foto.bytes).is_ok()
                        && std::fs::rename(&temporal, &destino).is_ok()
                    {
                        crate::portadas::invalidar_autor(paths, &author_id);
                        indice.insert(
                            author_id.clone(),
                            EntradaIndice {
                                archivo: Some(archivo),
                                buscada_ms: ahora,
                                autoria: foto.autoria,
                                licencia: foto.licencia,
                                pagina: foto.pagina,
                            },
                        );
                        modifico_indice = true;
                    } else {
                        let _ = std::fs::remove_file(&temporal);
                    }
                }
                Ok(None) => {
                    indice.insert(
                        author_id.clone(),
                        EntradaIndice {
                            archivo: None,
                            buscada_ms: ahora,
                            autoria: String::new(),
                            licencia: String::new(),
                            pagina: String::new(),
                        },
                    );
                    modifico_indice = true;
                }
                Err(NbError::ConsentRequired) => {
                    needs_consent = true;
                    bloqueado = true;
                }
                Err(NbError::NetworkDisabled) => {
                    network_disabled = true;
                    bloqueado = true;
                }
                Err(_) => {
                    // Fallo transitorio de red: no se marca caché negativa para reintentar luego.
                    bloqueado = true;
                }
            }
        }

        let entrada = indice.get(&author_id);
        let has_photo = entrada
            .and_then(|e| e.archivo.as_ref())
            .is_some_and(|a| dir_autores.join(a).is_file());
        photos.push(AuthorPhoto {
            name: nombre.to_owned(),
            author_id,
            has_photo,
            attribution: if has_photo {
                entrada.map_or_else(String::new, |e| e.autoria.clone())
            } else {
                String::new()
            },
            license: if has_photo {
                entrada.map_or_else(String::new, |e| e.licencia.clone())
            } else {
                String::new()
            },
            page_url: if has_photo {
                entrada.map_or_else(String::new, |e| e.pagina.clone())
            } else {
                String::new()
            },
        });
    }

    if modifico_indice {
        guardar_indice(&dir_autores, &indice);
    }

    Ok(AuthorPhotosLookup {
        photos,
        needs_consent,
        network_disabled,
    })
}

/// Autoriza los anfitriones de Wikimedia necesarios para los retratos de autores.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir el consentimiento.
pub fn autorizar_anfitriones(db: &Database) -> NbResult<()> {
    let conn = db.connection()?;
    for host in ANFITRIONES_WIKIMEDIA {
        crate::net::grant(&conn, host, Purpose::Metadata)?;
    }
    Ok(())
}

/// Olvida las búsquedas sin foto para que se reintenten ya (al autorizar o pedir reintento).
/// Conserva los retratos descargados.
pub fn purgar_negativas(paths: &AppPaths) {
    let dir_autores = paths.cache.join("autores");
    let mut indice = leer_indice(&dir_autores);
    let antes = indice.len();
    indice.retain(|_, e| e.archivo.is_some());
    if indice.len() != antes {
        guardar_indice(&dir_autores, &indice);
    }
}

/// Elimina las fotos de autores cacheadas en disco y memoria.
pub fn limpiar_cache(paths: &AppPaths) {
    let dir_autores = paths.cache.join("autores");
    if dir_autores.exists() {
        let _ = std::fs::remove_dir_all(&dir_autores);
    }
    crate::portadas::limpiar_cache_memoria();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn el_indice_anterior_solo_hereda_los_retratos() {
        let dir = std::env::temp_dir().join(format!("nb-autores-v1-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(INDICE_ANTERIOR),
            r#"{"a":{"archivo":"a.jpg","buscada_ms":1,"autoria":"","licencia":"","pagina":""},
                "b":{"archivo":null,"buscada_ms":1,"autoria":"","licencia":"","pagina":""}}"#,
        )
        .unwrap();
        let leido = leer_indice(&dir);
        assert!(leido.contains_key("a") && !leido.contains_key("b"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn solo_la_ausencia_real_es_negativa() {
        assert!(respuesta_util(200).unwrap());
        assert!(!respuesta_util(404).unwrap());
        for transitorio in [403, 429, 500, 502, 503] {
            assert!(respuesta_util(transitorio).is_err(), "{transitorio}");
        }
    }

    #[test]
    fn normaliza_nombres_de_metadatos() {
        assert_eq!(
            nombre_para_buscar("Cervantes, Miguel de"),
            "Miguel de Cervantes"
        );
        assert_eq!(
            nombre_para_buscar("García Márquez, Gabriel"),
            "Gabriel García Márquez"
        );
        assert_eq!(
            nombre_para_buscar("Jorge Luis Borges; Adolfo Bioy Casares"),
            "Jorge Luis Borges"
        );
        assert_eq!(
            nombre_para_buscar("Neil Gaiman & Terry Pratchett"),
            "Neil Gaiman"
        );
        assert_eq!(nombre_para_buscar("Ursula K. Le Guin"), "Ursula K. Le Guin");
        assert_eq!(
            nombre_para_buscar("  Clarice Lispector "),
            "Clarice Lispector"
        );
    }

    #[test]
    fn purgar_negativas_conserva_los_retratos() {
        let base = std::env::temp_dir().join(format!("nb-autores-purga-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let paths = AppPaths {
            data: base.join("data"),
            config: base.join("config"),
            cache: base.join("cache"),
            logs: base.join("logs"),
        };
        let dir = paths.cache.join("autores");
        std::fs::create_dir_all(&dir).unwrap();
        let mut indice = HashMap::new();
        let entrada = |archivo: Option<&str>| EntradaIndice {
            archivo: archivo.map(str::to_owned),
            buscada_ms: 1,
            autoria: String::new(),
            licencia: String::new(),
            pagina: String::new(),
        };
        indice.insert("a".to_owned(), entrada(Some("a.jpg")));
        indice.insert("b".to_owned(), entrada(None));
        guardar_indice(&dir, &indice);
        purgar_negativas(&paths);
        let leido = leer_indice(&dir);
        assert!(leido.contains_key("a") && !leido.contains_key("b"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn clave_autor_es_determinista_e_id_valido() {
        let a = clave_autor("Gabriel García Márquez");
        let b = clave_autor("  gabriel   garcía márquez ");
        assert_eq!(a, b);
        assert_eq!(a.len(), 24);
        assert!(a.bytes().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn archivo_de_autor_filtra_por_persona_y_oficio() {
        let entidades = json!({
            "entities": {
                "Q1": {
                    "claims": {
                        "P31": [{"mainsnak": {"datavalue": {"value": {"id": "Q5"}}}}],
                        "P106": [{"mainsnak": {"datavalue": {"value": {"id": "Q937857"}}}}], // futbolista
                        "P18": [{"mainsnak": {"datavalue": {"value": "Futbolista.jpg"}}}]
                    }
                },
                "Q2": {
                    "claims": {
                        "P31": [{"mainsnak": {"datavalue": {"value": {"id": "Q5"}}}}],
                        "P106": [{"mainsnak": {"datavalue": {"value": {"id": "Q6625963"}}}}], // novelista
                        "P18": [{"mainsnak": {"datavalue": {"value": "Novelista.jpg"}}}]
                    }
                }
            }
        });
        assert_eq!(
            archivo_de_autor(&entidades, &["Q1".into(), "Q2".into()]),
            Some("Novelista.jpg".to_owned())
        );
    }

    #[test]
    fn texto_plano_limpia_html_y_entidades() {
        assert_eq!(
            texto_plano("<span>Pedro &amp; Pablo&#39;s&nbsp;Photo</span>"),
            "Pedro & Pablo's Photo"
        );
    }

    #[test]
    fn hay_que_buscar_respeta_ttl_treinta_dias() {
        let dir = Path::new("/tmp/no-existe-nb-autores");
        let ahora = 10_000_000_000_i64;
        let reciente = EntradaIndice {
            archivo: None,
            buscada_ms: ahora - 1_000,
            ..Default::default()
        };
        assert!(!hay_que_buscar(Some(&reciente), ahora, dir));

        let caducada = EntradaIndice {
            archivo: None,
            buscada_ms: ahora - REINTENTO_SIN_FOTO_MS - 1,
            ..Default::default()
        };
        assert!(hay_que_buscar(Some(&caducada), ahora, dir));
    }
}
