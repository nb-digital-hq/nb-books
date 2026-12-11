//! Tamaño, posición, estado maximizado y pantalla completa de la ventana
//! principal entre sesiones.
//!
//! Se guarda en `config/ventana.json` al cerrar y se restaura al abrir, **siempre
//! dentro de un monitor que exista ahora**: si la pantalla es más pequeña que la de
//! la última vez, el tamaño se recorta a su área útil; si la posición cae fuera de
//! todos los monitores (se desconectó uno), se centra. En Wayland el compositor no
//! deja colocar ventanas: allí solo cuentan el tamaño y el maximizado.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const ARCHIVO: &str = "ventana.json";
const MIN_ANCHO: f64 = 640.0;
const MIN_ALTO: f64 = 480.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Geometria {
    pub ancho: f64,
    pub alto: f64,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub maximizada: bool,
    /// Pantalla completa al cerrar. Con valor por defecto para que el archivo
    /// escrito por una versión que no la guardaba se siga leyendo.
    #[serde(default)]
    pub pantalla_completa: bool,
}

/// Un rectángulo lógico de monitor (área útil).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub ancho: f64,
    pub alto: f64,
}

impl Area {
    fn contiene(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.ancho && y < self.y + self.alto
    }
}

/// Lo último que se vio, para escribirlo al cerrar.
#[derive(Default)]
pub struct Ultima(pub Mutex<Option<Geometria>>);

pub fn ruta(config: &Path) -> PathBuf {
    config.join(ARCHIVO)
}

pub fn leer(config: &Path) -> Option<Geometria> {
    let g: Geometria = serde_json::from_slice(&std::fs::read(ruta(config)).ok()?).ok()?;
    (g.ancho.is_finite() && g.alto.is_finite() && g.ancho > 0.0 && g.alto > 0.0).then_some(g)
}

pub fn guardar(config: &Path, g: &Geometria) {
    let Ok(json) = serde_json::to_vec(g) else {
        return;
    };
    let destino = ruta(config);
    let temporal = config.join(format!("{ARCHIVO}.{}.parcial", std::process::id()));
    if std::fs::write(&temporal, json).is_ok() && std::fs::rename(&temporal, &destino).is_err() {
        let _ = std::fs::remove_file(&temporal);
    }
}

/// Encaja lo guardado en los monitores de ahora. Sin monitores conocidos, solo
/// se respetan los mínimos.
pub fn encajar(g: Geometria, monitores: &[Area]) -> Geometria {
    let destino = match (g.x, g.y) {
        (Some(x), Some(y)) => monitores.iter().find(|m| m.contiene(x + 24.0, y + 24.0)),
        _ => None,
    }
    .or(monitores.first());
    let Some(m) = destino else {
        return Geometria {
            ancho: g.ancho.max(MIN_ANCHO),
            alto: g.alto.max(MIN_ALTO),
            ..g
        };
    };
    let ancho = g
        .ancho
        .clamp(MIN_ANCHO.min(m.ancho), m.ancho.max(MIN_ANCHO.min(m.ancho)));
    let alto = g
        .alto
        .clamp(MIN_ALTO.min(m.alto), m.alto.max(MIN_ALTO.min(m.alto)));
    let posicion = match (g.x, g.y) {
        (Some(x), Some(y)) if m.contiene(x + 24.0, y + 24.0) => Some((
            x.clamp(m.x, m.x + m.ancho - ancho),
            y.clamp(m.y, m.y + m.alto - alto),
        )),
        _ => None,
    };
    Geometria {
        ancho,
        alto,
        x: posicion.map(|p| p.0),
        y: posicion.map(|p| p.1),
        maximizada: g.maximizada,
        pantalla_completa: g.pantalla_completa,
    }
}

/// Lee la geometría actual de la ventana en coordenadas lógicas.
pub fn observar(ventana: &tauri::WebviewWindow) -> Option<Geometria> {
    let escala = ventana.scale_factor().ok()?;
    let maximizada = ventana.is_maximized().unwrap_or(false);
    let pantalla_completa = ventana.is_fullscreen().unwrap_or(false);
    let tamano = ventana.inner_size().ok()?.to_logical::<f64>(escala);
    let posicion = ventana
        .outer_position()
        .ok()
        .map(|p| p.to_logical::<f64>(escala));
    Some(Geometria {
        ancho: tamano.width,
        alto: tamano.height,
        x: posicion.map(|p| p.x),
        y: posicion.map(|p| p.y),
        maximizada,
        pantalla_completa,
    })
}

/// Aplica lo guardado; devuelve `false` si no había nada que aplicar.
pub fn restaurar(ventana: &tauri::WebviewWindow, config: &Path) -> bool {
    let Some(guardada) = leer(config) else {
        return false;
    };
    let monitores: Vec<Area> = ventana
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(|m| {
            let e = m.scale_factor();
            let pos = m.work_area().position.to_logical::<f64>(e);
            let tam = m.work_area().size.to_logical::<f64>(e);
            Area {
                x: pos.x,
                y: pos.y,
                ancho: tam.width,
                alto: tam.height,
            }
        })
        .collect();
    let g = encajar(guardada, &monitores);
    let _ = ventana.set_size(tauri::LogicalSize::new(g.ancho, g.alto));
    match (g.x, g.y) {
        (Some(x), Some(y)) => {
            let _ = ventana.set_position(tauri::LogicalPosition::new(x, y));
        }
        _ => {
            let _ = ventana.center();
        }
    }
    if g.maximizada {
        let _ = ventana.maximize();
    }
    if g.pantalla_completa {
        let _ = ventana.set_fullscreen(true);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_HD: Area = Area {
        x: 0.0,
        y: 0.0,
        ancho: 1920.0,
        alto: 1040.0,
    };
    const PORTATIL: Area = Area {
        x: 0.0,
        y: 0.0,
        ancho: 1280.0,
        alto: 760.0,
    };

    fn g(ancho: f64, alto: f64, x: Option<f64>, y: Option<f64>) -> Geometria {
        Geometria {
            ancho,
            alto,
            x,
            y,
            maximizada: false,
            pantalla_completa: false,
        }
    }

    #[test]
    fn se_restaura_tal_cual_si_cabe() {
        let guardada = g(1400.0, 900.0, Some(100.0), Some(60.0));
        assert_eq!(encajar(guardada, &[FULL_HD]), guardada);
    }

    #[test]
    fn en_una_pantalla_mas_pequena_se_recorta_y_no_se_sale() {
        let r = encajar(g(1800.0, 1000.0, Some(100.0), Some(20.0)), &[PORTATIL]);
        assert_eq!((r.ancho, r.alto), (1280.0, 760.0));
        assert_eq!((r.x, r.y), (Some(0.0), Some(0.0)));
    }

    #[test]
    fn fuera_de_todo_monitor_se_centra() {
        let r = encajar(g(1000.0, 700.0, Some(4000.0), Some(100.0)), &[FULL_HD]);
        assert_eq!((r.x, r.y), (None, None));
        assert_eq!((r.ancho, r.alto), (1000.0, 700.0));
    }

    #[test]
    fn respeta_los_minimos() {
        let r = encajar(g(100.0, 100.0, None, None), &[FULL_HD]);
        assert_eq!((r.ancho, r.alto), (MIN_ANCHO, MIN_ALTO));
    }

    #[test]
    fn un_archivo_sin_pantalla_completa_se_lee_como_ventana_normal() {
        let anterior = r#"{"ancho":1000.0,"alto":700.0,"x":null,"y":null,"maximizada":false}"#;
        let g: Geometria = serde_json::from_str(anterior).unwrap();
        assert!(!g.pantalla_completa);
    }

    #[test]
    fn guarda_y_lee_y_rechaza_basura() {
        let dir = std::env::temp_dir().join(format!("nb-geometria-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let original = Geometria {
            maximizada: true,
            ..g(1234.0, 777.0, Some(10.0), Some(20.0))
        };
        guardar(&dir, &original);
        assert_eq!(leer(&dir), Some(original));
        let completa = Geometria {
            pantalla_completa: true,
            ..original
        };
        guardar(&dir, &completa);
        assert_eq!(leer(&dir), Some(completa));
        std::fs::write(ruta(&dir), b"{basura").unwrap();
        assert_eq!(leer(&dir), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
