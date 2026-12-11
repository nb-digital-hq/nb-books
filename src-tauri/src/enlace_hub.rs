//! ADR-017: consentimiento y ciclo de vida del enlace local con NB Hub, propiedad de NB Books.

use crate::{
    autorizacion_hub::Almacen,
    error::{NbError, NbResult},
    frecuencia_compartida::RecursoFrecuencia,
    paths::AppPaths,
};
#[cfg(any(target_os = "linux", test))]
use nb_protocol::capability::Identifier;
use serde::Serialize;
#[cfg(any(target_os = "linux", test))]
use sha2::{Digest, Sha256};
use std::fs::File;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, OnceLock,
    },
    thread::JoinHandle,
};
use tokio::sync::{oneshot, watch};
use ts_rs::TS;

#[cfg(target_os = "linux")]
mod native;

#[derive(Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct SolicitudHub {
    pub id: String,
    pub cambiar: bool,
    pub observar: bool,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoEnlaceHub {
    pub disponible: bool,
    pub pendiente: Option<SolicitudHub>,
    pub recordadas: Option<u32>,
    pub revocadas: Option<u32>,
}

enum Resolution {
    #[cfg(target_os = "linux")]
    Allow(oneshot::Sender<NbResult<()>>),
    #[cfg(target_os = "linux")]
    Reject,
    Revoked,
}

struct Pending {
    info: SolicitudHub,
    answer: oneshot::Sender<Resolution>,
}

pub struct Servicio {
    pending: Mutex<Option<Pending>>,
    store: OnceLock<Arc<Almacen>>,
    available: AtomicBool,
    shutdown: watch::Sender<bool>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Servicio {
    pub fn nuevo() -> Arc<Self> {
        let (shutdown, _) = watch::channel(false);
        Arc::new(Self {
            pending: Mutex::new(None),
            store: OnceLock::new(),
            available: AtomicBool::new(false),
            shutdown,
            thread: Mutex::new(None),
        })
    }

    pub fn iniciar(
        self: &Arc<Self>,
        app: tauri::AppHandle,
        rutas: AppPaths,
        resource: RecursoFrecuencia,
    ) {
        #[cfg(target_os = "linux")]
        {
            let service = Arc::clone(self);
            let thread = std::thread::Builder::new()
                .name("hub-local".into())
                .spawn(move || {
                    if let Err(error) =
                        native::run(Arc::clone(&service), app.clone(), rutas, resource)
                    {
                        tracing::warn!(
                            codigo = error.code(),
                            "el enlace local de Hub no está disponible"
                        );
                    }
                    service.available.store(false, Ordering::Release);
                    service.cancel_pending(Resolution::Reject);
                    notificar(&app);
                });
            if let Ok(thread) = thread {
                if let Ok(mut slot) = self.thread.lock() {
                    *slot = Some(thread);
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (app, rutas, resource);
    }

    /// Prepara política antes del puerto heredado; un error de política nunca lo habilita.
    pub fn preparar(&self, rutas: &AppPaths, resource: &RecursoFrecuencia) -> NbResult<()> {
        #[cfg(target_os = "linux")]
        {
            let key = resource
                .read()
                .map_err(|_| NbError::ComponentUnavailable)?
                .key
                .clone();
            let almacen = Arc::new(Almacen::abrir(
                &rutas.data.join("autorizaciones-hub.sqlite3"),
                key,
            )?);
            let _ = self.store.set(almacen);
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (rutas, resource);
        Ok(())
    }

    pub fn bloqueo_heredado(&self) -> NbResult<Option<watch::Receiver<bool>>> {
        #[cfg(target_os = "linux")]
        {
            self.store
                .get()
                .map(|store| Some(store.bloqueo_heredado()))
                .ok_or(NbError::ComponentUnavailable)
        }
        #[cfg(not(target_os = "linux"))]
        {
            Ok(None)
        }
    }

    fn cancel_pending(&self, resolution: Resolution) {
        if let Ok(mut slot) = self.pending.lock() {
            if let Some(pending) = slot.take() {
                let _ = pending.answer.send(resolution);
            }
        }
    }

    pub fn estado(&self) -> NbResult<EstadoEnlaceHub> {
        let counts = self.store.get().map(|store| store.resumen()).transpose()?;
        Ok(EstadoEnlaceHub {
            disponible: self.available.load(Ordering::Acquire),
            pendiente: self
                .pending
                .lock()
                .map_err(|_| NbError::Internal)?
                .as_ref()
                .map(|pending| pending.info.clone()),
            recordadas: counts.map(|(recordadas, _)| recordadas),
            revocadas: counts.map(|(_, revocadas)| revocadas),
        })
    }

    #[cfg(target_os = "linux")]
    pub async fn responder(&self, id: &str, accept: bool) -> NbResult<()> {
        let pending = {
            let mut slot = self.pending.lock().map_err(|_| NbError::Internal)?;
            if slot.as_ref().is_none_or(|pending| pending.info.id != id) {
                return Err(NbError::Cancelled);
            }
            slot.take().ok_or(NbError::Cancelled)?
        };
        if !accept {
            return pending
                .answer
                .send(Resolution::Reject)
                .map_err(|_| NbError::Cancelled);
        }
        let (ack, received) = oneshot::channel();
        pending
            .answer
            .send(Resolution::Allow(ack))
            .map_err(|_| NbError::Cancelled)?;
        tokio::time::timeout(std::time::Duration::from_secs(60), received)
            .await
            .map_err(|_| NbError::Cancelled)?
            .map_err(|_| NbError::Cancelled)?
    }

    #[cfg(not(target_os = "linux"))]
    pub async fn responder(&self, _id: &str, _accept: bool) -> NbResult<()> {
        Err(NbError::ComponentUnavailable)
    }

    pub fn revocar(&self) -> NbResult<()> {
        self.store
            .get()
            .ok_or(NbError::ComponentUnavailable)?
            .revocar_todas()?;
        self.cancel_pending(Resolution::Revoked);
        Ok(())
    }

    pub fn permitir_solicitudes(&self) -> NbResult<()> {
        self.store
            .get()
            .ok_or(NbError::ComponentUnavailable)?
            .permitir_nuevas_solicitudes()
    }

    pub fn detener(&self) {
        self.shutdown.send_replace(true);
    }

    pub fn unir(&self) {
        self.detener();
        if let Ok(mut slot) = self.thread.lock() {
            if let Some(thread) = slot.take() {
                let _ = thread.join();
            }
        }
    }
}

pub fn notificar(app: &tauri::AppHandle) {
    use tauri::Emitter;
    let _ = app.emit("hub:cambio", ());
}

/// Bloqueo portátil adquirido antes de abrir la biblioteca; no depende del anuncio.
pub struct Instancia {
    _lock: File,
}

pub fn adquirir_instancia(rutas: &AppPaths) -> NbResult<Option<Instancia>> {
    let lock = crate::autorizacion_hub::private_file(&rutas.data.join("instance.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(Instancia { _lock: lock })),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(_) => Err(NbError::StorageFailure),
    }
}

pub fn activar_instancia(rutas: &AppPaths) {
    #[cfg(target_os = "linux")]
    native::activate(rutas);
    #[cfg(not(target_os = "linux"))]
    let _ = rutas;
}

/// Identificador estable del perfil portable sobre Linux, macOS y Windows.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn profile(rutas: &AppPaths) -> NbResult<Identifier> {
    let path = rutas
        .data
        .canonicalize()
        .map_err(|_| NbError::StorageFailure)?;
    format!("{:x}", Sha256::digest(bytes_perfil(path.as_os_str())))
        .try_into()
        .map_err(|_| NbError::Internal)
}

#[cfg(unix)]
#[cfg(any(target_os = "linux", test))]
fn bytes_perfil(path: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_bytes().to_vec()
}

#[cfg(windows)]
#[cfg(test)]
fn bytes_perfil(path: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.encode_wide().flat_map(u16::to_le_bytes).collect()
}

#[cfg(test)]
mod pruebas_perfil {
    use super::*;

    #[test]
    fn perfil_canonico_e_instancia_unica_comparten_identidad_portatil() {
        let base = std::env::temp_dir().join(format!(
            "nbb-perfil-{}",
            String::from(nb_protocol::local::new_session().unwrap())
        ));
        std::fs::create_dir(&base).unwrap();
        let rutas = AppPaths {
            data: base.clone(),
            cache: base.join("cache"),
            config: base.join("config"),
            logs: base.join("logs"),
        };
        let primera = adquirir_instancia(&rutas).unwrap().unwrap();
        assert!(adquirir_instancia(&rutas).unwrap().is_none());
        let esperado = format!(
            "{:x}",
            Sha256::digest(bytes_perfil(base.canonicalize().unwrap().as_os_str()))
        );
        assert_eq!(String::from(profile(&rutas).unwrap()), esperado);
        let alias = AppPaths {
            data: base.join("."),
            cache: rutas.cache.clone(),
            config: rutas.config.clone(),
            logs: rutas.logs.clone(),
        };
        assert_eq!(profile(&rutas).unwrap(), profile(&alias).unwrap());
        drop(primera);
        let segunda = adquirir_instancia(&rutas).unwrap().unwrap();
        drop(segunda);
        std::fs::remove_dir_all(base).unwrap();
    }
}
