//! Distribución autenticada y almacenes por usuario, separados de datos y migraciones de las apps.

use crate::{Artifact, Error, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};
#[cfg(not(unix))]
use std::fs::OpenOptions;
use std::{
    fs::{self, File},
    io::{Read, Seek, Write},
    path::Path,
};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
/// Diferencia ausencia, parcial, contenido verificado y corrupción del cache.
pub enum CacheState {
    Absent,
    Partial { bytes: u64 },
    Ready { bytes: u64 },
    Corrupt,
}

/// Cache privado. En Unix toda operación queda anclada al directorio abierto.
pub struct Cache {
    #[cfg(unix)]
    pub(crate) dir: File,
    root: std::path::PathBuf,
}
/// Exclusión de un hash mientras se inspecciona, descarga o publica su contenido.
pub(crate) struct Locked<'a> {
    cache: &'a Cache,
    artifact: &'a Artifact,
    _lock: File,
}
fn validate_file(file: &File) -> Result<()> {
    let meta = file.metadata().map_err(|_| Error::Io)?;
    if !meta.is_file() {
        return Err(Error::UnsafeCache);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.uid() != rustix::process::geteuid().as_raw()
            || meta.mode() & 0o077 != 0
            || meta.nlink() != 1
        {
            return Err(Error::UnsafeCache);
        }
    }
    Ok(())
}
impl Cache {
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open(root: &Path) -> Result<Self> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.create(root).map_err(|_| Error::Io)?;
        #[cfg(unix)]
        {
            use rustix::fs::{Mode, OFlags};
            use std::os::unix::fs::MetadataExt;
            let dir = File::from(
                rustix::fs::open(
                    root,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|_| Error::UnsafeCache)?,
            );
            let meta = dir.metadata().map_err(|_| Error::Io)?;
            if meta.uid() != rustix::process::geteuid().as_raw() || meta.mode() & 0o077 != 0 {
                return Err(Error::UnsafeCache);
            }
            Ok(Self {
                dir,
                root: root.canonicalize().map_err(|_| Error::Io)?,
            })
        }
        #[cfg(not(unix))]
        {
            let metadata = fs::symlink_metadata(root).map_err(|_| Error::Io)?;
            if !metadata.is_dir() {
                return Err(Error::UnsafeCache);
            }
            Ok(Self {
                root: root.canonicalize().map_err(|_| Error::Io)?,
            })
        }
    }
    fn file(&self, name: &str, create: bool, write: bool) -> Result<Option<File>> {
        #[cfg(unix)]
        let file = {
            use rustix::fs::{Mode, OFlags};
            let mut flags = if write { OFlags::RDWR } else { OFlags::RDONLY };
            flags |= OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
            if create {
                flags |= OFlags::CREATE;
            }
            match rustix::fs::openat(&self.dir, name, flags, Mode::RUSR | Mode::WUSR) {
                Ok(fd) => File::from(fd),
                Err(rustix::io::Errno::NOENT) => return Ok(None),
                Err(rustix::io::Errno::LOOP) => return Err(Error::UnsafeCache),
                Err(_) => return Err(Error::Io),
            }
        };
        #[cfg(not(unix))]
        let file = {
            let path = self.root.join(name);
            match fs::symlink_metadata(&path) {
                Ok(meta) if !meta.is_file() => return Err(Error::UnsafeCache),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(Error::Io),
                _ => {}
            }
            match OpenOptions::new()
                .read(true)
                .write(write)
                .create(create)
                .truncate(false)
                .open(path)
            {
                Ok(file) => file,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(_) => return Err(Error::Io),
            }
        };
        validate_file(&file)?;
        Ok(Some(file))
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn lock<'a>(&'a self, artifact: &'a Artifact) -> Result<Locked<'a>> {
        artifact.validate()?;
        let file = self
            .file(&format!("{}.lock", artifact.sha256), true, true)?
            .ok_or(Error::Io)?;
        file.try_lock().map_err(|error| match error {
            std::fs::TryLockError::WouldBlock => Error::Busy,
            _ => Error::Io,
        })?;
        Ok(Locked {
            cache: self,
            artifact,
            _lock: file,
        })
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn status(&self, artifact: &Artifact) -> Result<CacheState> {
        self.lock(artifact)?.status()
    }
    /// La copia se verifica de nuevo sobre el descriptor que consumirá el instalador.
    /// El llamador proporciona un archivo de staging privado y recién creado.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn copy_verified(&self, artifact: &Artifact, destination: &mut File) -> Result<()> {
        let lock = self.lock(artifact)?;
        let source = self
            .file(&lock.ready(), false, false)?
            .ok_or(Error::Integrity)?;
        destination.set_len(0).map_err(|_| Error::Io)?;
        destination.rewind().map_err(|_| Error::Io)?;
        let count = std::io::copy(&mut source.take(artifact.bytes + 1), destination)
            .map_err(|_| Error::Io)?;
        if count != artifact.bytes {
            return Err(Error::Integrity);
        }
        destination.sync_all().map_err(|_| Error::Io)?;
        verify_file(artifact, destination)?;
        destination.rewind().map_err(|_| Error::Io)?;
        Ok(())
    }
    /// Referencia canónica solo después de verificar bytes y firma bajo exclusión.
    /// El consumidor debe abrirla antes de liberar su lease de modelo.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn verified_path(&self, artifact: &Artifact) -> Result<std::path::PathBuf> {
        if !matches!(self.status(artifact)?, CacheState::Ready { .. }) {
            return Err(Error::Integrity);
        }
        Ok(self.root.join(format!("{}.package", artifact.sha256)))
    }
    /// Elimina únicamente el contenido de este hash, nunca instalaciones o datos de apps.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn discard(&self, artifact: &Artifact) -> Result<()> {
        let lock = self.lock(artifact)?;
        for name in [lock.part(), lock.ready()] {
            if self.file(&name, false, false)?.is_some() {
                #[cfg(unix)]
                rustix::fs::unlinkat(&self.dir, name.as_str(), rustix::fs::AtFlags::empty())
                    .map_err(|_| Error::Io)?;
                #[cfg(not(unix))]
                fs::remove_file(self.root.join(name)).map_err(|_| Error::Io)?;
            }
        }
        self.sync()
    }
    fn sync(&self) -> Result<()> {
        #[cfg(unix)]
        self.dir.sync_all().map_err(|_| Error::Io)?;
        Ok(())
    }
}
impl Locked<'_> {
    fn part(&self) -> String {
        format!("{}.part", self.artifact.sha256)
    }
    fn ready(&self) -> String {
        format!("{}.package", self.artifact.sha256)
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn status(&self) -> Result<CacheState> {
        self.status_control(None)
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn status_control(
        &self,
        cancel: Option<&crate::CancellationToken>,
    ) -> Result<CacheState> {
        if let Some(file) = self.cache.file(&self.ready(), false, false)? {
            return match self.verify(file, cancel) {
                Ok(()) => Ok(CacheState::Ready {
                    bytes: self.artifact.bytes,
                }),
                Err(Error::Integrity) => Ok(CacheState::Corrupt),
                Err(e) => Err(e),
            };
        }
        match self.cache.file(&self.part(), false, false)? {
            Some(file) => {
                let bytes = file.metadata().map_err(|_| Error::Io)?.len();
                if bytes > self.artifact.bytes {
                    Ok(CacheState::Corrupt)
                } else {
                    Ok(CacheState::Partial { bytes })
                }
            }
            None => Ok(CacheState::Absent),
        }
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn writer(&self) -> Result<File> {
        self.cache.file(&self.part(), true, true)?.ok_or(Error::Io)
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn checkpoint(&self, file: &File) -> Result<()> {
        file.sync_all().map_err(|_| Error::Io)?;
        self.cache.sync()
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn publish_control(
        &self,
        file: &mut File,
        cancel: Option<&crate::CancellationToken>,
    ) -> Result<()> {
        file.flush()
            .and_then(|()| file.sync_all())
            .map_err(|_| Error::Io)?;
        self.verify(
            self.cache
                .file(&self.part(), false, false)?
                .ok_or(Error::Io)?,
            cancel,
        )?;
        if self.cache.file(&self.ready(), false, false)?.is_some() {
            return Err(Error::Integrity);
        }
        #[cfg(unix)]
        rustix::fs::renameat(&self.cache.dir, self.part(), &self.cache.dir, self.ready())
            .map_err(|_| Error::Io)?;
        #[cfg(not(unix))]
        fs::rename(
            self.cache.root.join(self.part()),
            self.cache.root.join(self.ready()),
        )
        .map_err(|_| Error::Io)?;
        self.cache.sync()
    }
    fn verify(&self, mut file: File, cancel: Option<&crate::CancellationToken>) -> Result<()> {
        verify_file_control(self.artifact, &mut file, cancel)
    }
}

///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub(crate) fn verify_file(artifact: &Artifact, file: &mut File) -> Result<()> {
    verify_file_control(artifact, file, None)
}
fn verify_file_control(
    artifact: &Artifact,
    file: &mut File,
    cancel: Option<&crate::CancellationToken>,
) -> Result<()> {
    artifact.validate()?;
    file.rewind().map_err(|_| Error::Io)?;
    if file.metadata().map_err(|_| Error::Io)?.len() != artifact.bytes {
        return Err(Error::Integrity);
    }
    let (key, signature) = artifact.signing_material()?;
    let mut verifier = key
        .verify_stream(&signature)
        .map_err(|_| Error::Integrity)?;
    let mut sha = Sha256::new();
    let mut count = 0u64;
    let mut buffer = [0u8; 65536];
    loop {
        if cancel.is_some_and(|c| c.is_cancelled()) {
            return Err(Error::Paused);
        }
        let n = file.read(&mut buffer).map_err(|_| Error::Io)?;
        if n == 0 {
            break;
        }
        count += n as u64;
        if count > artifact.bytes {
            return Err(Error::Integrity);
        }
        sha.update(&buffer[..n]);
        verifier.update(&buffer[..n]);
    }
    if count != artifact.bytes || format!("{:x}", sha.finalize()) != artifact.sha256 {
        return Err(Error::Integrity);
    }
    verifier.finalize().map_err(|_| Error::Integrity)
}
