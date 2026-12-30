//! Spotlight Global NB: contrato de búsqueda entre apps.
//!
//! NB Hub envía una `Consulta` a cada app conectada que publica la capacidad
//! `spotlight.search` (localmente por el bus de NB Hub o, desde el teléfono, por NB Mesh con
//! ese ámbito). Cada app responde con `Resultado`s de su propio dominio; NB Hub nunca lee
//! bases ajenas. `fusionar` ordena y limita la lista combinada de forma determinista.

use serde::{Deserialize, Serialize};

/// Consulta de búsqueda.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Consulta {
    pub texto: String,
    pub limite: u16,
}

impl Consulta {
    /// Consulta normalizada: recortada, 1–200 caracteres y límite entre 1 y 50.
    pub fn nueva(texto: &str, limite: u16) -> Option<Self> {
        let t = texto.trim();
        let n = t.chars().count();
        ((1..=200).contains(&n) && !t.chars().any(char::is_control)).then(|| Self {
            texto: t.to_owned(),
            limite: limite.clamp(1, 50),
        })
    }
}

/// Resultado de una app; `accion` es un enlace profundo propio de la app: `nb-<app>://…`
/// (`nb.books` → `nb-books://libro/123`). NB Hub lo devuelve a esa misma app con la orden
/// `abrir` (`{ruta: accion}`) cuando el usuario elige el resultado.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Resultado {
    pub app: String,
    pub tipo: String,
    pub titulo: String,
    pub detalle: String,
    pub accion: String,
    /// Relevancia 0–1 calculada por la app.
    pub puntuacion: f32,
}

/// Prefijo obligatorio del enlace de `app`: `nb.books` → `nb-books://`.
pub fn prefijo_accion(app: &str) -> Option<String> {
    let nombre = app.strip_prefix("nb.")?;
    (!nombre.is_empty() && nombre.bytes().all(|b| b.is_ascii_lowercase()))
        .then(|| format!("nb-{nombre}://"))
}

/// Un resultado vale si su enlace es de la propia app, tiene ruta y respeta los límites.
///
/// # Errors
///
/// No falla: devuelve `false` para un resultado que no cumple el contrato.
pub fn valido(r: &Resultado) -> bool {
    r.puntuacion.is_finite()
        && (0.0..=1.0).contains(&r.puntuacion)
        && r.titulo.len() <= 300
        && r.detalle.len() <= 600
        && r.accion.len() <= 1024
        && !r
            .accion
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
        && prefijo_accion(&r.app)
            .is_some_and(|p| r.accion.len() > p.len() && r.accion.starts_with(&p))
}

/// Combina resultados de varias apps: descarta inválidos y duplicados, ordena por puntuación
/// (y luego por app y título para que el orden sea estable) y corta al límite.
///
/// # Errors
///
/// No falla: los resultados inválidos se descartan.
pub fn fusionar(consulta: &Consulta, listas: Vec<Vec<Resultado>>) -> Vec<Resultado> {
    let mut todos: Vec<Resultado> = listas.into_iter().flatten().filter(valido).collect();
    todos.sort_by(|a, b| {
        b.puntuacion
            .total_cmp(&a.puntuacion)
            .then_with(|| a.app.cmp(&b.app))
            .then_with(|| a.titulo.cmp(&b.titulo))
    });
    todos.dedup_by(|a, b| a.app == b.app && a.accion == b.accion);
    todos.truncate(usize::from(consulta.limite));
    todos
}

/// Lado NB Hub: deja la consulta a cada app que anuncia la acción `buscar` en su instantánea
/// del tablero y espera sus respuestas hasta `espera`. Las apps que no responden a tiempo no
/// bloquean el resultado.
///
/// # Errors
///
/// No falla: las apps que no responden se omiten.
pub fn consultar_buzon(
    dir: &std::path::Path,
    consulta: &Consulta,
    espera: std::time::Duration,
) -> Vec<Resultado> {
    let apps: Vec<String> = crate::tablero::leer_todas(dir)
        .into_iter()
        .filter(|i| i.acciones.iter().any(|a| a == "buscar"))
        .map(|i| i.app)
        .collect();
    let Ok(cuerpo) = serde_json::to_vec(consulta) else {
        return vec![];
    };
    for app in &apps {
        let _ = std::fs::remove_file(dir.join(format!("{app}.resultados.json")));
        let tmp = dir.join(format!("{app}.consulta.tmp"));
        if std::fs::write(&tmp, &cuerpo).is_ok() {
            let _ = std::fs::rename(&tmp, dir.join(format!("{app}.consulta.json")));
        }
    }
    let limite = std::time::Instant::now() + espera;
    let mut listas: std::collections::BTreeMap<String, Vec<Resultado>> = Default::default();
    while listas.len() < apps.len() && std::time::Instant::now() < limite {
        for app in &apps {
            if listas.contains_key(app) {
                continue;
            }
            let ruta = dir.join(format!("{app}.resultados.json"));
            if std::fs::metadata(&ruta).is_ok_and(|m| m.len() <= crate::tablero::MAX_BYTES)
                && let Ok(b) = std::fs::read(&ruta)
                && let Ok(v) = serde_json::from_slice::<Vec<Resultado>>(&b)
            {
                let _ = std::fs::remove_file(&ruta);
                listas.insert(
                    app.clone(),
                    v.into_iter().filter(|r| &r.app == app).collect(),
                );
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    fusionar(consulta, listas.into_values().collect())
}

/// Lado app: retira la consulta pendiente, si la hay.
pub fn tomar_consulta(dir: &std::path::Path, app: &str) -> Option<Consulta> {
    let ruta = dir.join(format!("{app}.consulta.json"));
    let b = std::fs::read(&ruta).ok()?;
    let _ = std::fs::remove_file(&ruta);
    serde_json::from_slice(&b).ok()
}

/// Lado app: publica sus resultados para la consulta en curso.
///
/// # Errors
///
/// Devuelve el error de E/S si no se pueden escribir.
pub fn responder(dir: &std::path::Path, app: &str, r: &[Resultado]) -> std::io::Result<()> {
    let tmp = dir.join(format!("{app}.resultados.tmp"));
    std::fs::write(&tmp, serde_json::to_vec(r).map_err(std::io::Error::other)?)?;
    std::fs::rename(tmp, dir.join(format!("{app}.resultados.json")))
}
