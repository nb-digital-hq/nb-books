//! Registro de modelos: catálogo autenticado, almacén único y permisos de lectura.
/// Ruta compartida de modelos y recomendador según el hardware.
pub mod recomendador;
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey};
use nb_distribution::{Artifact, Cache, CacheState, CancellationToken, Downloader};
pub use recomendador::{
    Hardware, Nivel, Perfil, Recomendacion, Uso, detectar, perfiles_suite, recomendar,
    ruta_compartida,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Debug, thiserror::Error)]
/// Fallos de confianza, integridad, espacio o exclusión del almacén de modelos.
pub enum Error {
    #[error("MODEL_CATALOG_INVALID")]
    Catalog,
    #[error("MODEL_SIGNATURE_INVALID")]
    Signature,
    #[error("MODEL_IDENTITY_CHANGED")]
    Changed,
    #[error("MODEL_SPACE_INSUFFICIENT")]
    Space,
    #[error("MODEL_BUSY")]
    Busy,
    #[error("MODEL_UNAVAILABLE")]
    Unavailable,
    #[error("MODEL_STORAGE_UNSAFE")]
    Storage,
    #[error("MODEL_DOWNLOAD_FAILED")]
    Download,
}
/// Resultado del gestor compartido, sin inferir compatibilidad del runtime.
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// Metadatos firmados de un artefacto de modelo, con licencia y requisitos declarados.
pub struct Model {
    pub id: String,
    pub version: String,
    pub name: String,
    pub runtime: String,
    pub bytes: u64,
    pub sha256: String,
    pub url: String,
    pub signature: String,
    pub public_key: String,
    pub required_by: Vec<String>,
    pub license: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// Catálogo editorial versionado cuyos IDs conservan identidad de bytes y firma.
pub struct Catalog {
    pub schema: u16,
    pub revision: u64,
    pub models: Vec<Model>,
}
impl Model {
    fn artifact(&self) -> Result<Artifact> {
        if self.name.is_empty()
            || self.name.len() > 100
            || self.runtime.len() > 40
            || self.license.is_empty()
            || self.license.len() > 120
            || self.url.len() > 2048
            || self.required_by.len() > 6
            || self.required_by.iter().any(|a| !known_app(a))
        {
            return Err(Error::Catalog);
        }
        Artifact::shared_model(
            self.id.clone(),
            self.version.clone(),
            self.bytes,
            self.sha256.clone(),
            self.signature.clone(),
            self.public_key.clone(),
        )
        .map_err(|_| Error::Catalog)
    }
}
/// Acota declaraciones a los IDs de la suite sin anunciar capacidades de apps futuras.
pub fn known_app(app: &str) -> bool {
    matches!(
        app,
        "nb.hub"
            | "nb.sound"
            | "nb.books"
            | "nb.selfcare"
            | "nb.capital"
            | "nb.vault"
            | "nb.memory"
    )
}
pub use nb_protocol::infrastructure::{ModelRow as Row, ModelsStatus as Status};
#[derive(Clone)]
struct Job {
    cancel: CancellationToken,
    bytes: u64,
    state: String,
    error: Option<String>,
    verified: Option<(std::time::SystemTime, u64)>,
}
/// Único administrador del catálogo, los workers y los leases del almacén por usuario.
pub struct Manager {
    root: PathBuf,
    catalog: Catalog,
    publisher: Option<String>,
    jobs: Arc<Mutex<BTreeMap<String, Job>>>,
    leases: BTreeMap<String, std::time::Instant>,
    verified: BTreeMap<String, (std::time::SystemTime, u64)>,
    _lock: std::fs::File,
}
fn public_key(text: &str) -> Result<VerifyingKey> {
    let b: [u8; 32] = STANDARD
        .decode(text)
        .map_err(|_| Error::Signature)?
        .try_into()
        .map_err(|_| Error::Signature)?;
    VerifyingKey::from_bytes(&b).map_err(|_| Error::Signature)
}
impl Manager {
    /// Reserva el almacén privado y verifica el catálogo persistido contra su clave fijada.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn open(root: &Path) -> Result<Self> {
        // Cache valida propietario, modo y enlaces; el lock de catálogo comparte esa raíz.
        let _ = Cache::open(root).map_err(|_| Error::Storage)?;
        let lock = private_open(&root.join("catalog.lock"), true)?;
        lock.try_lock().map_err(|_| Error::Busy)?;
        let mut result = Self {
            root: root.to_owned(),
            catalog: Catalog {
                schema: 1,
                revision: 0,
                models: vec![],
            },
            publisher: None,
            jobs: Default::default(),
            leases: Default::default(),
            verified: Default::default(),
            _lock: lock,
        };
        let saved = root.join("catalog.json");
        if saved.exists() {
            let file = private_open(&saved, false)?;
            if file.metadata().map_err(|_| Error::Storage)?.len() > 131072 {
                return Err(Error::Storage);
            }
            use std::io::Read;
            let mut s = Vec::new();
            std::io::Read::take(file, 131073)
                .read_to_end(&mut s)
                .map_err(|_| Error::Storage)?;
            let saved: Saved = serde_json::from_slice(&s).map_err(|_| Error::Catalog)?;
            result.accept(&saved.body, &saved.signature, &saved.publisher, false)?;
        }
        Ok(result)
    }
    /// Autentica el catálogo y rechaza rollback, editor distinto o reutilización de identidad.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn import(
        &mut self,
        body: &str,
        signature: &str,
        publisher: &str,
        consent: bool,
    ) -> Result<()> {
        if self.publisher.is_none() && !consent {
            return Err(Error::Signature);
        }
        self.accept(body, signature, publisher, true)
    }
    fn accept(
        &mut self,
        body: &str,
        signature: &str,
        publisher: &str,
        persist: bool,
    ) -> Result<()> {
        if body.len() > 65536 || signature.len() > 128 || publisher.len() > 64 {
            return Err(Error::Catalog);
        }
        if self.publisher.as_ref().is_some_and(|k| k != publisher) {
            return Err(Error::Changed);
        }
        let sig = Signature::from_slice(&STANDARD.decode(signature).map_err(|_| Error::Signature)?)
            .map_err(|_| Error::Signature)?;
        public_key(publisher)?
            .verify_strict(body.as_bytes(), &sig)
            .map_err(|_| Error::Signature)?;
        let c: Catalog = serde_json::from_str(body).map_err(|_| Error::Catalog)?;
        if c.schema != 1
            || c.revision == 0
            || c.models.len() > 32
            || c.revision < self.catalog.revision
        {
            return Err(Error::Catalog);
        }
        if c.revision == self.catalog.revision
            && serde_json::to_vec(&c).ok() != serde_json::to_vec(&self.catalog).ok()
        {
            return Err(Error::Changed);
        }
        if self
            .catalog
            .models
            .iter()
            .any(|old| !c.models.iter().any(|m| m.id == old.id))
        {
            return Err(Error::Changed);
        }
        let mut ids = std::collections::HashSet::new();
        let mut hashes = std::collections::HashSet::new();
        for m in &c.models {
            m.artifact()?;
            if !ids.insert(&m.id) || !hashes.insert(&m.sha256) {
                return Err(Error::Catalog);
            }
            if self.catalog.models.iter().any(|old| {
                old.id == m.id
                    && (old.sha256 != m.sha256
                        || old.bytes != m.bytes
                        || old.version != m.version
                        || old.public_key != m.public_key
                        || old.signature != m.signature)
            }) {
                return Err(Error::Changed);
            }
        }
        if self
            .jobs
            .lock()
            .map_err(|_| Error::Busy)?
            .values()
            .any(|j| matches!(j.state.as_str(), "downloading" | "verifying"))
        {
            return Err(Error::Busy);
        }
        if persist {
            save(
                &self.root.join("catalog.json"),
                &serde_json::to_vec(&Saved {
                    body: body.into(),
                    signature: signature.into(),
                    publisher: publisher.into(),
                })
                .map_err(|_| Error::Catalog)?,
            )?;
        }
        self.publisher = Some(publisher.into());
        self.catalog = c;
        Ok(())
    }
    /// Lista metadatos y progreso sin volver a hashear gigabytes en cada consulta.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn status(&mut self) -> Result<Status> {
        let cache = Cache::open(&self.root).map_err(|_| Error::Storage)?;
        let jobs = self.jobs.lock().map_err(|_| Error::Busy)?;
        let mut rows = vec![];
        let mut used = 0;
        for m in &self.catalog.models {
            let metadata =
                std::fs::symlink_metadata(self.root.join(format!("{}.package", m.sha256)))
                    .ok()
                    .filter(|meta| meta.is_file());
            let marker = metadata
                .as_ref()
                .and_then(|meta| meta.modified().ok().map(|time| (time, meta.len())));
            let proof = self
                .verified
                .get(&m.id)
                .or_else(|| jobs.get(&m.id).and_then(|j| j.verified.as_ref()));
            let cached = marker.is_some() && proof == marker.as_ref();
            let active_job = jobs
                .get(&m.id)
                .filter(|j| matches!(j.state.as_str(), "downloading" | "verifying"));
            let actual = if cached {
                Ok(CacheState::Ready { bytes: m.bytes })
            } else if marker.is_some() {
                // No se hashean gigabytes al listar. Hace falta verificación explícita.
                Ok(CacheState::Ready {
                    bytes: metadata.as_ref().map_or(0, |meta| meta.len()),
                })
            } else if let Some(j) = active_job {
                Ok(CacheState::Partial { bytes: j.bytes })
            } else {
                cache.status(&m.artifact()?)
            };
            if cached
                && matches!(actual, Ok(CacheState::Ready { .. }))
                && let Some(marker) = marker
            {
                self.verified.insert(m.id.clone(), marker);
            }
            let (mut state, mut bytes) = match actual {
                Ok(CacheState::Ready { bytes }) => (
                    if cached { "ready" } else { "unverified" }.to_string(),
                    bytes,
                ),
                Ok(CacheState::Partial { bytes }) => ("paused".to_string(), bytes),
                Ok(CacheState::Absent) => ("absent".to_string(), 0),
                Ok(CacheState::Corrupt) => ("corrupt".to_string(), 0),
                Err(nb_distribution::Error::Busy) => ("downloading".to_string(), 0),
                Err(_) => return Err(Error::Storage),
            };
            let mut error = None;
            if let Some(j) = jobs.get(&m.id) {
                if matches!(j.state.as_str(), "downloading" | "verifying") {
                    state = j.state.clone();
                    bytes = j.bytes;
                }
                error = j.error.clone();
            }
            used += metadata.as_ref().map_or(bytes, |meta| meta.len());
            rows.push(Row {
                id: m.id.clone(),
                name: m.name.clone(),
                runtime: m.runtime.clone(),
                bytes: m.bytes,
                sha256: m.sha256.clone(),
                required_by: m.required_by.clone(),
                license: m.license.clone(),
                state,
                downloaded: bytes,
                error,
            });
        }
        Ok(Status {
            models: rows,
            used_bytes: used,
            free_bytes: fs2::available_space(&self.root).map_err(|_| Error::Storage)?,
            catalog_revision: self.catalog.revision,
            publisher: self
                .publisher
                .as_ref()
                .map(|k| format!("{:x}", Sha256::digest(k.as_bytes()))),
        })
    }
    /// Inicia un worker de descarga o verificación y comprueba espacio antes de reservar bytes.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn prepare(&mut self, id: &str, development_loopback: bool) -> Result<()> {
        let model = self
            .catalog
            .models
            .iter()
            .find(|m| m.id == id)
            .ok_or(Error::Unavailable)?
            .clone();
        let artifact = model.artifact()?;
        let cache = Cache::open(&self.root).map_err(|_| Error::Storage)?;
        let existing =
            std::fs::symlink_metadata(self.root.join(format!("{}.package", model.sha256)))
                .is_ok_and(|meta| meta.is_file());
        let partial = std::fs::symlink_metadata(self.root.join(format!("{}.part", model.sha256)))
            .map_or(0, |meta| meta.len())
            .min(model.bytes);
        if !existing
            && fs2::available_space(&self.root).map_err(|_| Error::Storage)?
                < model
                    .bytes
                    .saturating_sub(partial)
                    .saturating_add(16 * 1024 * 1024)
        {
            return Err(Error::Space);
        }
        let cancel = CancellationToken::new();
        let jobs = self.jobs.clone();
        {
            let mut map = jobs.lock().map_err(|_| Error::Busy)?;
            if map
                .values()
                .any(|j| matches!(j.state.as_str(), "downloading" | "verifying"))
            {
                return Err(Error::Busy);
            }
            map.insert(
                id.into(),
                Job {
                    cancel: cancel.clone(),
                    bytes: partial,
                    state: if existing { "verifying" } else { "downloading" }.into(),
                    error: None,
                    verified: None,
                },
            );
        }
        let id = id.to_owned();
        let root = self.root.clone();
        let handle = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            handle.block_on(async move {
                let result = match Downloader::new() {
                    Ok(d) => {
                        d.prepare_model(
                            &model.url,
                            &artifact,
                            &cache,
                            &cancel,
                            |p| {
                                if let Ok(mut map) = jobs.lock()
                                    && let Some(j) = map.get_mut(&id)
                                {
                                    j.bytes = p.bytes;
                                }
                            },
                            development_loopback,
                        )
                        .await
                    }
                    Err(e) => Err(e),
                };
                if let Ok(mut map) = jobs.lock()
                    && let Some(j) = map.get_mut(&id)
                {
                    j.state = if result.is_ok() { "ready" } else { "paused" }.into();
                    if result.is_ok() {
                        j.verified = std::fs::symlink_metadata(
                            root.join(format!("{}.package", model.sha256)),
                        )
                        .ok()
                        .and_then(|meta| meta.modified().ok().map(|time| (time, meta.len())));
                        j.bytes = model.bytes;
                    }
                    j.error = match result {
                        Ok(_) | Err(nb_distribution::Error::Paused) => None,
                        Err(e) => Some(e.to_string()),
                    };
                }
            })
        });
        Ok(())
    }
    /// Señaliza cancelación al worker conservando el parcial reanudable.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn pause(&self, id: &str) -> Result<()> {
        if let Some(j) = self.jobs.lock().map_err(|_| Error::Busy)?.get(id) {
            j.cancel.cancel();
        }
        Ok(())
    }
    /// Retira bytes del modelo solo si no hay descarga ni lease vigente.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn remove(&mut self, id: &str) -> Result<()> {
        self.leases
            .retain(|_, until| *until > std::time::Instant::now());
        if self.leases.contains_key(id) {
            return Err(Error::Busy);
        }
        if self
            .jobs
            .lock()
            .map_err(|_| Error::Busy)?
            .get(id)
            .is_some_and(|j| matches!(j.state.as_str(), "downloading" | "verifying"))
        {
            return Err(Error::Busy);
        }
        let m = self
            .catalog
            .models
            .iter()
            .find(|m| m.id == id)
            .ok_or(Error::Unavailable)?;
        Cache::open(&self.root)
            .map_err(|_| Error::Storage)?
            .discard(&m.artifact()?)
            .map_err(|_| Error::Storage)?;
        self.jobs.lock().map_err(|_| Error::Busy)?.remove(id);
        self.verified.remove(id);
        Ok(())
    }
    /// Verifica íntegramente el archivo antes de conceder su ruta bajo lease.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn resolve(&mut self, id: &str) -> Result<String> {
        let m = self
            .catalog
            .models
            .iter()
            .find(|m| m.id == id)
            .ok_or(Error::Unavailable)?;
        let path = Cache::open(&self.root)
            .map_err(|_| Error::Storage)?
            .verified_path(&m.artifact()?)
            .map_err(|_| Error::Unavailable)?;
        self.leases.insert(
            id.into(),
            std::time::Instant::now() + std::time::Duration::from_secs(60),
        );
        Ok(path.to_string_lossy().into_owned())
    }
    /// Devuelve ruta, hash y tamaño confirmados del modelo autorizado.
    ///
    /// # Errors
    ///
    /// Rechaza metadatos no autenticados, integridad inválida, espacio insuficiente o recurso en uso, según la operación.
    pub fn reference(&mut self, id: &str) -> Result<nb_protocol::infrastructure::ModelReference> {
        let path = self.resolve(id)?;
        let model = self
            .catalog
            .models
            .iter()
            .find(|m| m.id == id)
            .ok_or(Error::Unavailable)?;
        if let Ok(metadata) = std::fs::metadata(&path)
            && let Ok(time) = metadata.modified()
        {
            self.verified.insert(id.into(), (time, metadata.len()));
        }
        Ok(nb_protocol::infrastructure::ModelReference {
            model_id: id.into(),
            path,
            bytes: model.bytes,
            sha256: model.sha256.clone(),
            lease_seconds: 60,
        })
    }
    /// Cancela descargas y verificaciones antes de liberar el almacén.
    pub async fn shutdown(&self) {
        if let Ok(map) = self.jobs.lock() {
            for j in map.values() {
                j.cancel.cancel();
            }
        }
        for _ in 0..100 {
            if self.jobs.lock().is_ok_and(|map| {
                map.values()
                    .all(|j| !matches!(j.state.as_str(), "downloading" | "verifying"))
            }) {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }
}
#[derive(Deserialize, Serialize)]
struct Saved {
    body: String,
    signature: String,
    publisher: String,
}
fn private_open(path: &Path, create: bool) -> Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.read(true).write(create).create(create).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600).custom_flags(
            (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32,
        );
    }
    let f = o.open(path).map_err(|_| Error::Storage)?;
    let m = f.metadata().map_err(|_| Error::Storage)?;
    if !m.is_file() {
        return Err(Error::Storage);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if m.nlink() != 1
            || m.uid() != rustix::process::geteuid().as_raw()
            || m.mode() & 0o7077 != 0
        {
            return Err(Error::Storage);
        }
    }
    Ok(f)
}
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let next = path.with_extension("next");
    let mut f = private_open(&next, true)?;
    f.set_len(0).map_err(|_| Error::Storage)?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|_| Error::Storage)?;
    std::fs::rename(next, path).map_err(|_| Error::Storage)?;
    Ok(())
}

#[cfg(test)]
mod tests;
