//! Operaciones relativas a descriptores privados; no se siguen enlaces del árbol.
use crate::{Cache, Error, Result};
#[cfg(target_os = "linux")]
use rustix::fs::FileType;
use rustix::fs::{AtFlags, Dir, Mode, OFlags};
use std::{fs::File, io::Write, os::unix::fs::MetadataExt, path::Path};

/// Descriptor anclado que mantiene las operaciones dentro del almacén privado.
pub(crate) struct Directory(pub File);

fn safe_name(name: &str) -> Result<()> {
    if name.is_empty()
        || name.len() > 200
        || matches!(name, "." | "..")
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" .-_@".contains(&b))
    {
        return Err(Error::UnsafeArchive);
    }
    Ok(())
}

fn validate(file: &File, directory: bool) -> Result<()> {
    let m = file.metadata().map_err(|_| Error::Io)?;
    if m.uid() != rustix::process::geteuid().as_raw()
        || m.mode() & 0o7077 != 0
        || (directory && !m.is_dir())
        || (!directory && (!m.is_file() || m.nlink() != 1))
    {
        return Err(Error::UnsafeCache);
    }
    Ok(())
}

impl Directory {
    /// Abre la raíz con controles de propietario, tipo, permisos y enlaces.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open(root: &Path) -> Result<Self> {
        Ok(Self(Cache::open(root)?.dir))
    }

    /// Abre un subdirectorio validado sin escapar de la raíz autorizada.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn child(&self, name: &str, create: bool) -> Result<Self> {
        safe_name(name)?;
        if create {
            match rustix::fs::mkdirat(&self.0, name, Mode::RUSR | Mode::WUSR | Mode::XUSR) {
                Ok(()) => self.sync()?,
                Err(rustix::io::Errno::EXIST) => {}
                Err(_) => return Err(Error::Io),
            }
        }
        let file = File::from(
            rustix::fs::openat(
                &self.0,
                name,
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Error::UnsafeCache)?,
        );
        validate(&file, true)?;
        Ok(Self(file))
    }

    /// Abre un archivo regular relativo al descriptor y rechaza enlaces inseguros.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn file(&self, name: &str, create: bool, exclusive: bool) -> Result<File> {
        safe_name(name)?;
        let mut flags = OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
        flags |= if create {
            OFlags::RDWR | OFlags::CREATE
        } else {
            OFlags::RDONLY
        };
        if exclusive {
            flags |= OFlags::EXCL;
        }
        let file = File::from(
            rustix::fs::openat(&self.0, name, flags, Mode::RUSR | Mode::WUSR)
                .map_err(|_| Error::UnsafeCache)?,
        );
        validate(&file, false)?;
        Ok(file)
    }

    /// Comprueba existencia relativa sin confiar en una ruta externa al almacén.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn contains(&self, name: &str) -> Result<bool> {
        safe_name(name)?;
        match rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(_) => Ok(true),
            Err(rustix::io::Errno::NOENT) => Ok(false),
            Err(_) => Err(Error::Io),
        }
    }

    /// Sincroniza metadatos del directorio antes de reconocer un commit durable.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn sync(&self) -> Result<()> {
        self.0.sync_all().map_err(|_| Error::Io)
    }

    /// Publica un nombre dentro del almacén manteniendo el anclaje por descriptor.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn rename(&self, from: &str, to: &str) -> Result<()> {
        safe_name(from)?;
        safe_name(to)?;
        rustix::fs::renameat(&self.0, from, &self.0, to).map_err(|_| Error::Io)?;
        self.sync()
    }

    /// Retira una entrada validada sin seguir enlaces ni borrar datos ajenos.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn unlink(&self, name: &str) -> Result<()> {
        safe_name(name)?;
        match rustix::fs::unlinkat(&self.0, name, AtFlags::empty()) {
            Ok(()) => self.sync(),
            Err(rustix::io::Errno::NOENT) => Ok(()),
            Err(_) => Err(Error::Io),
        }
    }

    /// Sustituye un registro mediante staging privado y sincronización.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn replace(&self, name: &str, bytes: &[u8]) -> Result<()> {
        let staging = format!("{name}.next");
        self.unlink(&staging)?;
        let mut file = self.file(&staging, true, true)?;
        file.write_all(bytes).map_err(|_| Error::Io)?;
        file.sync_all().map_err(|_| Error::Io)?;
        self.rename(&staging, name)
    }

    /// Enumera entradas acotadas para inspección y recuperación del almacén.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn entries(&self) -> Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in Dir::read_from(&self.0).map_err(|_| Error::Io)? {
            let entry = entry.map_err(|_| Error::Io)?;
            let name = entry
                .file_name()
                .to_str()
                .map_err(|_| Error::UnsafeArchive)?;
            if matches!(name, "." | "..") {
                continue;
            }
            safe_name(name)?;
            if names.len() >= 4096 {
                return Err(Error::UnsafeArchive);
            }
            names.push(name.to_owned());
        }
        Ok(names)
    }

    #[cfg(target_os = "linux")]
    /// Elimina solo un árbol administrado validado bajo su raíz privada.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn remove_tree(&self, name: &str) -> Result<()> {
        self.remove_tree_inner(name, &mut 8192, 0)
    }

    #[cfg(target_os = "linux")]
    fn remove_tree_inner(&self, name: &str, budget: &mut usize, depth: usize) -> Result<()> {
        safe_name(name)?;
        if *budget == 0 || depth > 32 {
            return Err(Error::UnsafeArchive);
        }
        *budget -= 1;
        let stat = match rustix::fs::statat(&self.0, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => stat,
            Err(rustix::io::Errno::NOENT) => return Ok(()),
            Err(_) => return Err(Error::Io),
        };
        if FileType::from_raw_mode(stat.st_mode) == FileType::Directory {
            let child = self.child(name, false)?;
            for entry in child.entries()? {
                child.remove_tree_inner(&entry, budget, depth + 1)?;
            }
            rustix::fs::unlinkat(&self.0, name, AtFlags::REMOVEDIR).map_err(|_| Error::Io)?;
            self.sync()
        } else {
            self.unlink(name)
        }
    }

    #[cfg(target_os = "linux")]
    /// Resumen barato del árbol: nombre, tipo, tamaño, inodo y tiempos (con
    /// nanosegundos) de cada entrada. Cualquier escritura, sustitución o archivo
    /// nuevo lo cambia sin leer el contenido.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn tree_fingerprint(&self) -> Result<u64> {
        use std::hash::Hasher;
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.fingerprint_inner(&mut hasher, &mut 8192, 0)?;
        Ok(hasher.finish())
    }

    #[cfg(target_os = "linux")]
    fn fingerprint_inner(
        &self,
        hasher: &mut std::collections::hash_map::DefaultHasher,
        budget: &mut usize,
        depth: usize,
    ) -> Result<()> {
        use std::hash::Hash;
        if depth > 32 {
            return Err(Error::UnsafeArchive);
        }
        let mut names = self.entries()?;
        names.sort_unstable();
        for name in names {
            if *budget == 0 {
                return Err(Error::UnsafeArchive);
            }
            *budget -= 1;
            let stat = rustix::fs::statat(&self.0, &name, AtFlags::SYMLINK_NOFOLLOW)
                .map_err(|_| Error::Io)?;
            (
                &name,
                stat.st_mode,
                stat.st_size,
                stat.st_ino,
                stat.st_mtime,
                stat.st_mtime_nsec,
                stat.st_ctime,
                stat.st_ctime_nsec,
            )
                .hash(hasher);
            if FileType::from_raw_mode(stat.st_mode) == FileType::Directory {
                self.child(&name, false)?
                    .fingerprint_inner(hasher, budget, depth + 1)?;
            }
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    /// Sincroniza archivos y directorios antes de confirmar una instalación durable.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn sync_tree(&self) -> Result<()> {
        for name in self.entries()? {
            let stat = rustix::fs::statat(&self.0, &name, AtFlags::SYMLINK_NOFOLLOW)
                .map_err(|_| Error::Io)?;
            if FileType::from_raw_mode(stat.st_mode) == FileType::Directory {
                self.child(&name, false)?.sync_tree()?;
            }
        }
        self.sync()
    }
}
