//! Almacenamiento del anuncio en el perfil local de Windows.

use super::{Error, Result};
use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::ErrorKind,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const PUNTO_DE_REANALISIS: u32 = 0x400;
const ABRIR_PUNTO_DE_REANALISIS: u32 = 0x0020_0000;

/// Calcula la raíz local del usuario.
///
/// # Errors
///
/// Devuelve un error si la base falta o es relativa.
pub(super) fn root() -> Result<PathBuf> {
    let base = if cfg!(test) {
        std::env::var_os("TEMP")
    } else {
        std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("TEMP"))
    };
    let base = PathBuf::from(base.ok_or(Error::Storage)?);
    if !base.is_absolute() {
        return Err(Error::Unsafe);
    }
    Ok(base.join("nb-local"))
}

fn validar(info: &Metadata, directorio: bool) -> Result<()> {
    if info.is_symlink()
        || info.file_attributes() & PUNTO_DE_REANALISIS != 0
        || if directorio {
            !info.is_dir()
        } else {
            !info.is_file()
        }
    {
        return Err(Error::Unsafe);
    }
    Ok(())
}

fn metadatos(ruta: &Path) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(ruta) {
        Ok(info) => Ok(Some(info)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Error::Storage),
    }
}

/// Directorio del registro validado antes de consultar sus entradas.
pub(super) struct Directory(PathBuf);

impl Directory {
    /// Abre la raíz del registro.
    ///
    /// # Errors
    ///
    /// Devuelve un error si la ubicación no es segura o no se puede abrir.
    pub(super) fn root(crear: bool) -> Result<Option<Self>> {
        Self::abrir(root()?, crear)
    }

    fn abrir(ruta: PathBuf, crear: bool) -> Result<Option<Self>> {
        if crear {
            match fs::create_dir(&ruta) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(_) => return Err(Error::Storage),
            }
        }
        let Some(info) = metadatos(&ruta)? else {
            return if crear { Err(Error::Storage) } else { Ok(None) };
        };
        validar(&info, true)?;
        Ok(Some(Self(ruta)))
    }

    /// Abre el espacio de una aplicación o un perfil.
    ///
    /// # Errors
    ///
    /// Devuelve un error si la ubicación no es segura o no se puede abrir.
    pub(super) fn child(&self, nombre: &str, crear: bool) -> Result<Option<Self>> {
        Self::abrir(self.0.join(nombre), crear)
    }

    /// Abre un archivo regular del registro.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el archivo no es seguro o no se puede abrir.
    pub(super) fn open_file(
        &self,
        nombre: &str,
        crear: bool,
        exclusivo: bool,
    ) -> Result<Option<File>> {
        let ruta = self.0.join(nombre);
        if let Some(info) = metadatos(&ruta)? {
            validar(&info, false)?;
        }
        match OpenOptions::new()
            .read(true)
            .write(crear)
            .create(crear)
            .create_new(exclusivo)
            .custom_flags(ABRIR_PUNTO_DE_REANALISIS)
            .open(ruta)
        {
            Ok(archivo) => {
                validar(&archivo.metadata().map_err(|_| Error::Storage)?, false)?;
                Ok(Some(archivo))
            }
            Err(error) if !crear && error.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(Error::Storage),
        }
    }

    /// Retira un archivo del registro si existe.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el archivo existe y no se puede retirar.
    pub(super) fn remove(&self, nombre: &str) -> Result<()> {
        match fs::remove_file(self.0.join(nombre)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(Error::Storage),
        }
    }

    /// Sustituye el anuncio por el archivo preparado.
    ///
    /// # Errors
    ///
    /// Devuelve un error si el sistema no puede renombrar el archivo.
    pub(super) fn publish(&self) -> Result<()> {
        fs::rename(self.0.join("instance.next"), self.0.join("instance.json"))
            .map_err(|_| Error::Storage)
    }
}
