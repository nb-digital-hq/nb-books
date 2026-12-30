//! Intención de descarga propia; la identidad se resuelve contra metadatos autenticados.
use crate::{Artifact, ArtifactReference, Error, Result, directory::Directory};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    schema: u32,
    artifact_id: String,
    sha256: String,
}
/// Referencia durable al artefacto aceptado, independiente de la oferta que llegue después.
pub struct PreparationStore {
    directory: Directory,
    app: &'static crate::apps::AppSpec,
}
impl PreparationStore {
    /// Abre el registro privado de la preparación seleccionada por el usuario.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open(root: &Path) -> Result<Self> {
        Self::open_for(root, "nb.sound")
    }
    /// La preparación pendiente de una aplicación; cada una guarda la suya.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open_for(root: &Path, app: &str) -> Result<Self> {
        Ok(Self {
            directory: Directory::open(root)?,
            app: crate::apps::spec(app).ok_or(Error::UnsupportedInstallation)?,
        })
    }
    fn lock_name(&self) -> String {
        self.app.preparation.replace(".json", ".lock")
    }
    fn lock(&self) -> Result<File> {
        let file = self.directory.file(&self.lock_name(), true, false)?;
        file.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => Error::Busy,
            _ => Error::Io,
        })?;
        Ok(file)
    }
    fn read(&self) -> Result<Option<Selection>> {
        if !self.directory.contains(self.app.preparation)? {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        self.directory
            .file(self.app.preparation, false, false)?
            .take(2049)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Io)?;
        if bytes.len() > 2048 {
            return Err(Error::Preparation);
        }
        let selection: Selection =
            serde_json::from_slice(&bytes).map_err(|_| Error::Preparation)?;
        if selection.schema != 1
            || selection.artifact_id.is_empty()
            || selection.artifact_id.len() > 160
            || !selection
                .artifact_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            || selection.sha256.len() != 64
            || !selection
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::Preparation);
        }
        Ok(Some(selection))
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn reference(&self) -> Result<Option<ArtifactReference>> {
        let _lock = self.lock()?;
        Ok(self.read()?.map(|s| ArtifactReference {
            id: s.artifact_id,
            sha256: s.sha256,
        }))
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn remember(&self, artifact: &Artifact) -> Result<()> {
        artifact.validate()?;
        if !artifact.supports_managed_installation() || artifact.app != self.app.id {
            return Err(Error::UnsupportedInstallation);
        }
        let _lock = self.lock()?;
        let record = Selection {
            schema: 1,
            artifact_id: artifact.id.clone(),
            sha256: artifact.sha256.clone(),
        };
        self.directory.replace(
            self.app.preparation,
            &serde_json::to_vec(&record).map_err(|_| Error::Preparation)?,
        )
    }
    /// Descarta únicamente la intención recuperable, nunca el catálogo ni los binarios.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn reset(&self) -> Result<()> {
        let _lock = self.lock()?;
        self.directory
            .unlink(&format!("{}.next", self.app.preparation))?;
        self.directory.unlink(self.app.preparation)
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn clear_if(&self, artifact: &Artifact) -> Result<()> {
        artifact.validate()?;
        let _lock = self.lock()?;
        if self
            .read()?
            .is_some_and(|s| s.artifact_id == artifact.id && s.sha256 == artifact.sha256)
        {
            self.directory.unlink(self.app.preparation)?;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        catalog::ManagedLayout,
        tests::{fixture, private_temp},
    };
    fn candidate(data: &[u8]) -> Artifact {
        let mut a = fixture(data);
        a.managed_layout = Some(ManagedLayout::SoundLinuxV1);
        a
    }
    #[test]
    fn la_intencion_sobrevive_al_reinicio_y_otra_operacion_no_la_borra() {
        let temp = private_temp();
        let a = candidate(b"one");
        let mut b = candidate(b"two");
        b.id = "second".into();
        PreparationStore::open(temp.path())
            .unwrap()
            .remember(&a)
            .unwrap();
        let store = PreparationStore::open(temp.path()).unwrap();
        assert_eq!(store.reference().unwrap().unwrap().sha256, a.sha256);
        store.clear_if(&b).unwrap();
        assert!(store.reference().unwrap().is_some());
        store.remember(&b).unwrap();
        store.clear_if(&a).unwrap();
        assert_eq!(store.reference().unwrap().unwrap().id, b.id);
        store.clear_if(&b).unwrap();
        assert!(store.reference().unwrap().is_none());
    }
    #[test]
    fn un_registro_alterado_no_se_interpreta_como_una_descarga_aprobada() {
        let temp = private_temp();
        let store = PreparationStore::open(temp.path()).unwrap();
        store
            .directory
            .replace(
                "sound.preparation.json",
                br#"{"schema":1,"artifact_id":"../outside","sha256":"000"}"#,
            )
            .unwrap();
        assert!(store.reference().is_err());
    }
    #[test]
    fn un_artefacto_sin_revision_o_contrato_no_genera_una_intencion() {
        let temp = private_temp();
        let store = PreparationStore::open(temp.path()).unwrap();
        let mut a = candidate(b"one");
        a.reviewed = false;
        assert!(store.remember(&a).is_err());
        a.reviewed = true;
        a.managed_layout = None;
        assert!(store.remember(&a).is_err());
        assert!(store.reference().unwrap().is_none());
    }
}
