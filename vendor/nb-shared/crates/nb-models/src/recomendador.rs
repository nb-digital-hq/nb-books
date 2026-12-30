//! Ruta única de modelos compartida por la suite y recomendador según el hardware.
//!
//! Todas las apps (NB Sound para Whisper, NB Books, NB SelfCare, NB Capital) resuelven sus
//! modelos desde la misma carpeta por usuario, administrada por NB Hub: un modelo se descarga
//! una sola vez. El recomendador cruza RAM, VRAM, GPU y AVX2 con los requisitos declarados de
//! cada perfil y explica cada decisión con códigos estables que traduce la interfaz.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Carpeta compartida de modelos de la suite para el usuario actual.
///
/// * Linux: `$XDG_DATA_HOME/nb-digital/models` (o `~/.local/share/nb-digital/models`).
/// * Windows: `%LOCALAPPDATA%\NB Digital\models`.
/// * macOS: `~/Library/Application Support/NB Digital/models`.
///
/// `NB_MODELS_DIR` la sustituye (entornos portátiles o pruebas). Devuelve `None` si el
/// sistema no expone un directorio de usuario.
pub fn ruta_compartida() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("NB_MODELS_DIR").filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(p));
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA").map(|b| PathBuf::from(b).join("NB Digital").join("models"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("NB Digital")
                .join("models")
        })
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
            })
            .map(|b| b.join("nb-digital").join("models"))
    }
}

/// Capacidades del equipo relevantes para ejecutar modelos locales.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub sistema: String,
    pub arquitectura: String,
    pub ram_bytes: u64,
    pub vram_bytes: Option<u64>,
    pub gpu: Option<String>,
    pub avx2: bool,
    pub nucleos: usize,
    /// Memoria unificada (Apple Silicon): la GPU comparte la RAM.
    pub memoria_unificada: bool,
}

fn ram_total() -> u64 {
    #[cfg(target_os = "linux")]
    if let Ok(t) = std::fs::read_to_string("/proc/meminfo")
        && let Some(kb) = t
            .lines()
            .find_map(|l| l.strip_prefix("MemTotal:"))
            .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok())
    {
        return kb * 1024;
    }
    sysinfo::System::new().map_or(0, |mut s| {
        s.refresh_memory();
        s.total_memory()
    })
}

/// VRAM y nombre de la GPU dedicada, por las vías sin privilegios de cada fabricante.
fn gpu() -> (Option<u64>, Option<String>) {
    // NVIDIA (Linux y Windows): nvidia-smi viene con el controlador.
    if let Ok(out) = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=memory.total,name",
            "--format=csv,noheader,nounits",
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        && out.status.success()
    {
        let texto = String::from_utf8_lossy(&out.stdout);
        if let Some((mib, nombre)) = texto.lines().next().and_then(|l| l.split_once(','))
            && let Ok(mib) = mib.trim().parse::<u64>()
        {
            return (Some(mib * 1024 * 1024), Some(nombre.trim().to_owned()));
        }
    }
    // AMD (amdgpu) en Linux publica la VRAM en sysfs.
    #[cfg(target_os = "linux")]
    if let Ok(dir) = std::fs::read_dir("/sys/class/drm") {
        let mut mejor: Option<u64> = None;
        for e in dir.flatten() {
            let p = e.path().join("device").join("mem_info_vram_total");
            if let Some(v) = std::fs::read_to_string(&p)
                .ok()
                .and_then(|t| t.trim().parse::<u64>().ok())
            {
                mejor = Some(mejor.map_or(v, |m| m.max(v)));
            }
        }
        if let Some(v) = mejor {
            return (Some(v), Some("AMD".into()));
        }
    }
    (None, None)
}

/// Detecta el hardware del equipo actual (sin red y sin privilegios).
pub fn detectar() -> Hardware {
    #[cfg(target_arch = "x86_64")]
    let avx2 = std::arch::is_x86_feature_detected!("avx2");
    #[cfg(not(target_arch = "x86_64"))]
    let avx2 = false;
    let (vram_bytes, gpu) = gpu();
    let unificada = cfg!(all(target_os = "macos", target_arch = "aarch64"));
    Hardware {
        sistema: std::env::consts::OS.into(),
        arquitectura: std::env::consts::ARCH.into(),
        ram_bytes: ram_total(),
        vram_bytes,
        gpu,
        avx2,
        nucleos: std::thread::available_parallelism().map_or(1, usize::from),
        memoria_unificada: unificada,
    }
}

/// Familia de uso de un modelo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Uso {
    Transcripcion,
    Lenguaje,
    Voz,
    Incrustaciones,
}

/// Requisitos declarados de un perfil de modelo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Perfil {
    pub id: String,
    pub nombre: String,
    pub uso: Uso,
    pub bytes: u64,
    pub ram_minima: u64,
    /// VRAM con la que corre acelerado; `None` si es solo CPU.
    pub vram_recomendada: Option<u64>,
    pub requiere_avx2: bool,
    pub licencia: String,
    pub apps: Vec<String>,
}

const GIB: u64 = 1024 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;

#[allow(
    clippy::too_many_arguments,
    reason = "tabla literal de perfiles: un argumento por columna"
)]
fn perfil(
    id: &str,
    nombre: &str,
    uso: Uso,
    bytes: u64,
    ram: u64,
    vram: Option<u64>,
    licencia: &str,
    apps: &[&str],
) -> Perfil {
    Perfil {
        id: id.into(),
        nombre: nombre.into(),
        uso,
        bytes,
        ram_minima: ram,
        vram_recomendada: vram,
        requiere_avx2: false,
        licencia: licencia.into(),
        apps: apps.iter().map(|a| (*a).to_owned()).collect(),
    }
}

/// Perfiles de referencia de la suite. Todos con licencia compatible con Apache-2.0
/// (Whisper: MIT; all-MiniLM: Apache-2.0; Qwen2.5 0.5B/1.5B/3B-Instruct GGUF: Apache-2.0).
pub fn perfiles_suite() -> Vec<Perfil> {
    let whisper = ["nb.sound", "nb.hub", "nb.selfcare", "nb.capital"];
    let mut v = vec![
        perfil(
            "whisper-tiny",
            "Whisper tiny",
            Uso::Transcripcion,
            75 * MIB,
            GIB,
            None,
            "MIT",
            &whisper,
        ),
        perfil(
            "whisper-base",
            "Whisper base",
            Uso::Transcripcion,
            142 * MIB,
            2 * GIB,
            None,
            "MIT",
            &whisper,
        ),
        perfil(
            "whisper-small",
            "Whisper small",
            Uso::Transcripcion,
            466 * MIB,
            3 * GIB,
            Some(2 * GIB),
            "MIT",
            &whisper,
        ),
        perfil(
            "whisper-medium",
            "Whisper medium",
            Uso::Transcripcion,
            1533 * MIB,
            6 * GIB,
            Some(5 * GIB),
            "MIT",
            &whisper,
        ),
        perfil(
            "whisper-large-v3-turbo",
            "Whisper large-v3 turbo",
            Uso::Transcripcion,
            1624 * MIB,
            8 * GIB,
            Some(6 * GIB),
            "MIT",
            &whisper,
        ),
        perfil(
            "minilm-l6",
            "all-MiniLM-L6-v2",
            Uso::Incrustaciones,
            90 * MIB,
            GIB,
            None,
            "Apache-2.0",
            &["nb.books", "nb.hub"],
        ),
        perfil(
            "qwen2.5-0.5b-q4",
            "Qwen2.5 0.5B Instruct (Q4)",
            Uso::Lenguaje,
            400 * MIB,
            2 * GIB,
            Some(GIB),
            "Apache-2.0",
            &["nb.books", "nb.selfcare", "nb.capital"],
        ),
        perfil(
            "qwen2.5-1.5b-q4",
            "Qwen2.5 1.5B Instruct (Q4)",
            Uso::Lenguaje,
            1100 * MIB,
            4 * GIB,
            Some(2 * GIB),
            "Apache-2.0",
            &["nb.books", "nb.selfcare", "nb.capital"],
        ),
        perfil(
            "qwen2.5-3b-q4",
            "Qwen2.5 3B Instruct (Q4)",
            Uso::Lenguaje,
            2000 * MIB,
            8 * GIB,
            Some(4 * GIB),
            "Apache-2.0",
            &["nb.books", "nb.selfcare", "nb.capital"],
        ),
    ];
    // Los runtimes de LLM en CPU (llama.cpp) dependen de AVX2 para un rendimiento útil en x86.
    for p in &mut v {
        p.requiere_avx2 = p.uso == Uso::Lenguaje;
    }
    v
}

/// Veredicto del recomendador.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Optimo,
    Posible,
    NoRecomendado,
}

/// Recomendación para un perfil, con motivos como códigos estables.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recomendacion {
    pub id: String,
    pub nombre: String,
    pub uso: Uso,
    pub nivel: Nivel,
    pub acelerado: bool,
    pub motivos: Vec<String>,
    /// El mejor perfil de su familia para este equipo.
    pub sugerido: bool,
}

/// Evalúa cada perfil contra el hardware y marca el mejor de cada familia.
pub fn recomendar(hw: &Hardware, perfiles: &[Perfil]) -> Vec<Recomendacion> {
    let x86 = hw.arquitectura == "x86_64";
    let vram = if hw.memoria_unificada {
        Some(hw.ram_bytes * 2 / 3)
    } else {
        hw.vram_bytes
    };
    let mut out: Vec<Recomendacion> = perfiles
        .iter()
        .map(|p| {
            let mut motivos = vec![];
            let mut nivel = Nivel::Optimo;
            let acelerado = matches!((p.vram_recomendada, vram), (Some(r), Some(v)) if v >= r);
            if hw.ram_bytes < p.ram_minima {
                nivel = Nivel::NoRecomendado;
                motivos.push("MODEL_RAM_LOW".into());
            } else if hw.ram_bytes < p.ram_minima + p.ram_minima / 2 {
                nivel = nivel.max(Nivel::Posible);
                motivos.push("MODEL_RAM_TIGHT".into());
            }
            if p.requiere_avx2 && x86 && !hw.avx2 {
                nivel = Nivel::NoRecomendado;
                motivos.push("MODEL_NO_AVX2".into());
            }
            if p.vram_recomendada.is_some() && !acelerado {
                if hw.nucleos < 4 {
                    nivel = Nivel::NoRecomendado;
                    motivos.push("MODEL_FEW_CORES".into());
                } else {
                    nivel = nivel.max(Nivel::Posible);
                }
                motivos.push("MODEL_CPU_ONLY".into());
            }
            if acelerado {
                motivos.push("MODEL_GPU_OK".into());
            }
            Recomendacion {
                id: p.id.clone(),
                nombre: p.nombre.clone(),
                uso: p.uso,
                nivel,
                acelerado,
                motivos,
                sugerido: false,
            }
        })
        .collect();
    // En cada familia, el sugerido es el más grande que queda en «óptimo»; si ninguno, el
    // más pequeño «posible». Los perfiles vienen ordenados de menor a mayor.
    for uso in [
        Uso::Transcripcion,
        Uso::Lenguaje,
        Uso::Voz,
        Uso::Incrustaciones,
    ] {
        let idx: Vec<usize> = out
            .iter()
            .enumerate()
            .filter(|(_, r)| r.uso == uso)
            .map(|(i, _)| i)
            .collect();
        let elegido = idx
            .iter()
            .rev()
            .find(|i| out[**i].nivel == Nivel::Optimo)
            .or_else(|| idx.iter().find(|i| out[**i].nivel == Nivel::Posible))
            .copied();
        if let Some(i) = elegido {
            out[i].sugerido = true;
        }
    }
    out
}
