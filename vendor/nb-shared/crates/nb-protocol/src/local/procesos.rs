//! Rutas de ejecutables en marcha con la API nativa del sistema (sin consola ni
//! guiones intermedios): en Windows y macOS sustituye a la consulta por CIM.

use std::path::PathBuf;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Ejecutables visibles. Con un PID solo se consulta ese proceso. `None` si el
/// sistema no deja leer la lista.
pub fn ejecutables_nativos(pid: Option<u32>) -> Option<Vec<PathBuf>> {
    let mut sistema = System::new().ok()?;
    let que = ProcessRefreshKind::nothing().with_exe(UpdateKind::Always);
    let pids;
    let alcance = match pid {
        Some(pid) => {
            pids = [Pid::from_u32(pid)];
            ProcessesToUpdate::Some(&pids)
        }
        None => ProcessesToUpdate::All,
    };
    sistema.refresh_processes_specifics(alcance, true, que);
    Some(
        sistema
            .processes()
            .values()
            .filter_map(|p| p.exe().map(PathBuf::from))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn el_propio_proceso_aparece() {
        let propio = std::env::current_exe().unwrap();
        let lista = super::ejecutables_nativos(Some(std::process::id())).unwrap();
        assert!(lista.iter().any(|p| p.file_name() == propio.file_name()));
    }
}
