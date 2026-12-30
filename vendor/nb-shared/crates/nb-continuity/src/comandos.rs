//! Comandos remotos definidos por la persona en el PC.
//!
//! Cada comando es un programa con argumentos fijos, nunca una línea de shell: el teléfono
//! solo puede pedir «ejecuta el comando con este ID», no inyectar texto. La lista se guarda
//! en un JSON propio de NB Hub y solo su nombre visible viaja al teléfono.

use crate::{ComandoPublico, Error, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Comando completo, con programa y argumentos; nunca sale del PC.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comando {
    pub id: String,
    pub nombre: String,
    pub programa: String,
    #[serde(default)]
    pub argumentos: Vec<String>,
}

/// Registro persistente de comandos.
pub struct Registro {
    ruta: PathBuf,
    comandos: Vec<Comando>,
}

fn valido(c: &Comando) -> bool {
    let sin_control = |s: &str| !s.chars().any(char::is_control);
    !c.nombre.trim().is_empty()
        && c.nombre.len() <= 80
        && sin_control(&c.nombre)
        && !c.programa.trim().is_empty()
        && c.programa.len() <= 1024
        && sin_control(&c.programa)
        && c.argumentos.len() <= 32
        && c.argumentos
            .iter()
            .all(|a| a.len() <= 1024 && sin_control(a))
}

impl Registro {
    /// Abre (o crea vacío) el registro en `ruta`.
    ///
    /// # Errors
    ///
    /// [`Error::Archivo`] si existe pero no se puede leer o interpretar.
    pub fn abrir(ruta: &Path) -> Result<Self> {
        let comandos = match std::fs::read(ruta) {
            Ok(b) => serde_json::from_slice::<Vec<Comando>>(&b).map_err(|_| Error::Archivo)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
            Err(_) => return Err(Error::Archivo),
        };
        Ok(Self {
            ruta: ruta.to_owned(),
            comandos: comandos.into_iter().filter(valido).collect(),
        })
    }

    /// Lista completa (para la pantalla de ajustes del PC).
    pub fn todos(&self) -> &[Comando] {
        &self.comandos
    }

    /// Solo ID y nombre, lo que se publica al teléfono.
    pub fn publicos(&self) -> Vec<ComandoPublico> {
        self.comandos
            .iter()
            .map(|c| ComandoPublico {
                id: c.id.clone(),
                nombre: c.nombre.clone(),
            })
            .collect()
    }

    /// Añade o reemplaza un comando y lo guarda.
    ///
    /// # Errors
    ///
    /// [`Error::Invalido`] si no es válido o hay demasiados; [`Error::Archivo`] al guardar.
    pub fn guardar(&mut self, mut c: Comando) -> Result<Comando> {
        if c.id.is_empty() {
            c.id = crate::archivos::nuevo_id()?;
        }
        if !valido(&c) || !c.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(Error::Invalido);
        }
        let antes = self.comandos.clone();
        self.comandos.retain(|x| x.id != c.id);
        if self.comandos.len() >= 64 {
            self.comandos = antes;
            return Err(Error::Limite);
        }
        self.comandos.push(c.clone());
        if let Err(e) = self.persistir() {
            self.comandos = antes;
            return Err(e);
        }
        Ok(c)
    }

    /// Quita un comando por ID.
    ///
    /// # Errors
    ///
    /// [`Error::Archivo`] al guardar.
    pub fn quitar(&mut self, id: &str) -> Result<()> {
        let antes = self.comandos.clone();
        self.comandos.retain(|c| c.id != id);
        if let Err(e) = self.persistir() {
            self.comandos = antes;
            return Err(e);
        }
        Ok(())
    }

    fn persistir(&self) -> Result<()> {
        if let Some(dir) = self.ruta.parent() {
            std::fs::create_dir_all(dir).map_err(|_| Error::Archivo)?;
        }
        let tmp = self.ruta.with_extension("tmp");
        let bytes = serde_json::to_vec_pretty(&self.comandos).map_err(|_| Error::Archivo)?;
        std::fs::write(&tmp, bytes).map_err(|_| Error::Archivo)?;
        std::fs::rename(&tmp, &self.ruta).map_err(|_| Error::Archivo)
    }

    /// Lanza el comando sin shell y sin esperar a que termine.
    ///
    /// # Errors
    ///
    /// [`Error::NoEncontrado`] si el ID no existe; [`Error::Sistema`] si no se puede lanzar.
    pub fn ejecutar(&self, id: &str) -> Result<()> {
        let c = self
            .comandos
            .iter()
            .find(|c| c.id == id)
            .ok_or(Error::NoEncontrado)?;
        std::process::Command::new(&c.programa)
            .args(&c.argumentos)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|_| Error::Sistema)
    }
}
