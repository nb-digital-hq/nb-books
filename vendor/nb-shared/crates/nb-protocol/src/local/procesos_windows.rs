//! Consulta acotada de ejecutables en Windows: API nativa y, de respaldo, CIM.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::{process::Command, time::timeout};

fn ruta_normalizada(ruta: &str) -> std::borrow::Cow<'_, str> {
    if let Some(unc) = ruta.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}").into();
    }
    ruta.strip_prefix(r"\\?\").unwrap_or(ruta).into()
}

/// Compara rutas ejecutables de CIM y del sistema de archivos.
pub fn misma_ruta(actual: &Path, esperada: &Path) -> bool {
    actual
        .to_str()
        .zip(esperada.to_str())
        .is_some_and(|(actual, esperada)| {
            ruta_normalizada(actual).eq_ignore_ascii_case(&ruta_normalizada(esperada))
        })
}

/// Devuelve los ejecutables en marcha. Un PID limita la consulta al proceso
/// anunciado. Primero la API nativa (milisegundos); solo si falla, CIM con un
/// plazo de 4 s. `None` si ninguna de las dos responde.
pub async fn ejecutables(pid: Option<u32>) -> Option<Vec<PathBuf>> {
    if let Ok(Some(lista)) =
        tokio::task::spawn_blocking(move || super::procesos::ejecutables_nativos(pid)).await
        && (pid.is_none() || !lista.is_empty())
    {
        return Some(lista);
    }
    ejecutables_cim(pid).await
}

async fn ejecutables_cim(pid: Option<u32>) -> Option<Vec<PathBuf>> {
    let filtro = pid.map_or_else(String::new, |pid| format!(" -Filter 'ProcessId = {pid}'"));
    // Solo el PID numérico entra en el guion. Las rutas se comparan en Rust.
    let guion = format!(
        "$ErrorActionPreference = 'Stop'; [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); \
         Get-CimInstance Win32_Process{filtro} | ForEach-Object {{ if ($_.ExecutablePath) {{ $_.ExecutablePath }} }}"
    );
    let sistema = PathBuf::from(std::env::var_os("SystemRoot")?);
    if !sistema.is_absolute() {
        return None;
    }
    let salida = timeout(
        Duration::from_secs(4),
        Command::new(sistema.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
            .creation_flags(0x0800_0000)
            .kill_on_drop(true)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &codificar_powershell(&guion),
            ])
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    if !salida.status.success() {
        return None;
    }
    Some(
        String::from_utf8(salida.stdout)
            .ok()?
            .lines()
            .map(PathBuf::from)
            .collect(),
    )
}

/// Base64 de UTF-16LE: lo que espera `-EncodedCommand`, y así ninguna comilla de la
/// ruta del programa rompe la orden.
fn codificar_powershell(guion: &str) -> String {
    const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = guion.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for trozo in bytes.chunks(3) {
        let b = [
            trozo[0],
            trozo.get(1).copied().unwrap_or(0),
            trozo.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, desplazamiento) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= trozo.len() {
                s.push(char::from(ALFABETO[((n >> desplazamiento) & 63) as usize]));
            } else {
                s.push('=');
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compara_rutas_locales_y_unc_con_prefijo_verbatim() {
        for (actual, esperada) in [
            (r"C:\Apps\Hub.exe", r"\\?\c:\apps\HUB.EXE"),
            (r"\\Servidor\Apps\Hub.exe", r"\\?\UNC\servidor\apps\HUB.EXE"),
        ] {
            assert!(misma_ruta(Path::new(actual), Path::new(esperada)));
        }
        assert!(!misma_ruta(
            Path::new(r"C:\Hub.exe"),
            Path::new(r"D:\Hub.exe")
        ));
    }
}
