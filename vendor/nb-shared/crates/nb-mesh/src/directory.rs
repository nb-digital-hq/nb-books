//! Metadatos públicos de identidad anclados al directorio; ninguna clave privada se escribe aquí.
use crate::{Error, Result};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
#[cfg(not(unix))]
use std::{fs::OpenOptions, path::PathBuf};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

/// Descriptor anclado a un directorio privado para validar accesos y reemplazos de registros.
pub(crate) struct Directory {
    #[cfg(unix)]
    file: File,
    #[cfg(not(unix))]
    root: PathBuf,
}
fn validate(file: &File, directory: bool) -> Result<()> {
    let info = file.metadata().map_err(|_| Error::Storage)?;
    if (directory && !info.is_dir()) || (!directory && !info.is_file()) {
        return Err(Error::UnsafeState);
    }
    #[cfg(unix)]
    if info.uid() != rustix::process::geteuid().as_raw()
        || info.mode() & 0o7077 != 0
        || (!directory && info.nlink() != 1)
    {
        return Err(Error::UnsafeState);
    }
    Ok(())
}
fn filename(name: &str) -> Result<()> {
    if !matches!(name, "mesh.json" | "mesh.json.next" | "mesh.lock") {
        return Err(Error::UnsafeState);
    }
    Ok(())
}
impl Directory {
    /// Abre o crea la raíz privada y rechaza propietario, tipo o permisos inseguros.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn open(root: &Path, create: bool) -> Result<Self> {
        if create {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            builder.mode(0o700);
            builder.create(root).map_err(|_| Error::Storage)?;
        }
        #[cfg(unix)]
        {
            use rustix::fs::{Mode, OFlags};
            let file = File::from(
                rustix::fs::open(
                    root,
                    OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                    Mode::empty(),
                )
                .map_err(|_| Error::UnsafeState)?,
            );
            validate(&file, true)?;
            Ok(Self { file })
        }
        #[cfg(not(unix))]
        {
            if !fs::symlink_metadata(root)
                .map_err(|_| Error::Storage)?
                .is_dir()
            {
                return Err(Error::UnsafeState);
            }
            Ok(Self {
                root: root.to_path_buf(),
            })
        }
    }
    fn open_file(&self, name: &str, create: bool, exclusive: bool) -> Result<File> {
        filename(name)?;
        #[cfg(unix)]
        let file = {
            use rustix::fs::{Mode, OFlags};
            let mut flags = OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
            flags |= if create {
                OFlags::RDWR | OFlags::CREATE
            } else {
                OFlags::RDONLY
            };
            if exclusive {
                flags |= OFlags::EXCL;
            }
            File::from(
                rustix::fs::openat(&self.file, name, flags, Mode::RUSR | Mode::WUSR)
                    .map_err(|_| Error::UnsafeState)?,
            )
        };
        #[cfg(not(unix))]
        let file = {
            let mut options = OpenOptions::new();
            options
                .read(true)
                .write(create)
                .create(create)
                .create_new(exclusive);
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.custom_flags(
                    windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT,
                );
            }
            options
                .open(self.root.join(name))
                .map_err(|_| Error::UnsafeState)?
        };
        validate(&file, false)?;
        Ok(file)
    }
    /// Adquiere exclusión de proceso antes de leer o modificar el registro.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn lock(&self) -> Result<File> {
        let file = self.open_file("mesh.lock", true, false)?;
        file.try_lock().map_err(|error| match error {
            std::fs::TryLockError::WouldBlock => Error::Busy,
            _ => Error::Storage,
        })?;
        Ok(file)
    }
    fn exists(&self, name: &str) -> Result<bool> {
        #[cfg(unix)]
        match rustix::fs::statat(&self.file, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW) {
            Ok(_) => Ok(true),
            Err(rustix::io::Errno::NOENT) => Ok(false),
            Err(_) => Err(Error::Storage),
        }
        #[cfg(not(unix))]
        match fs::symlink_metadata(self.root.join(name)) {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(_) => Err(Error::Storage),
        }
    }
    /// Lee un registro acotado desde el directorio anclado, sin seguir enlaces.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn read(&self) -> Result<Option<Vec<u8>>> {
        if !self.exists("mesh.json")? {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        self.open_file("mesh.json", false, false)?
            .take(65537)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Storage)?;
        if bytes.len() > 65536 {
            return Err(Error::InvalidState);
        }
        Ok(Some(bytes))
    }
    /// Publica un registro mediante staging, sincronización y reemplazo del archivo anterior.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn replace(&self, bytes: &[u8]) -> Result<()> {
        if bytes.len() > 65536 {
            return Err(Error::InvalidState);
        }
        // Un staging antiguo no fue el commit. El llavero no se usa antes de confirmar la referencia.
        if self.exists("mesh.json.next")? {
            #[cfg(unix)]
            rustix::fs::unlinkat(&self.file, "mesh.json.next", rustix::fs::AtFlags::empty())
                .map_err(|_| Error::Storage)?;
            #[cfg(not(unix))]
            fs::remove_file(self.root.join("mesh.json.next")).map_err(|_| Error::Storage)?;
        }
        let mut staging = self.open_file("mesh.json.next", true, true)?;
        staging
            .write_all(bytes)
            .and_then(|_| staging.sync_all())
            .map_err(|_| Error::Storage)?;
        drop(staging);
        #[cfg(unix)]
        {
            rustix::fs::renameat(&self.file, "mesh.json.next", &self.file, "mesh.json")
                .map_err(|_| Error::Storage)?;
            self.file.sync_all().map_err(|_| Error::Storage)?;
        }
        #[cfg(not(unix))]
        fs::rename(
            self.root.join("mesh.json.next"),
            self.root.join("mesh.json"),
        )
        .map_err(|_| Error::Storage)?;
        Ok(())
    }
}
