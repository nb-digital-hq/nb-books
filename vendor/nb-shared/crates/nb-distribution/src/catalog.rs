//! Distribución autenticada y almacenes por usuario, separados de datos y migraciones de las apps.

use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Índice fijado en el binario, no un manifiesto remoto autenticado.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub schema: u32,
    pub artifacts: Vec<Artifact>,
    pub unavailable: Vec<Unavailable>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// Ausencia declarada de publicación, distinta de una instalación fallida.
pub struct Unavailable {
    pub app: String,
    pub reason: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// Identidad inmutable del paquete: bytes, hash, firma, plataforma y contrato de instalación.
pub struct Artifact {
    pub(crate) id: String,
    pub(crate) app: String,
    pub(crate) version: String,
    pub(crate) repository: String,
    pub(crate) tag: String,
    pub(crate) filename: String,
    pub(crate) platform: String,
    pub(crate) architecture: String,
    pub(crate) format: String,
    pub(crate) bytes: u64,
    pub(crate) sha256: String,
    pub(crate) signature: String,
    pub(crate) public_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) managed_layout: Option<ManagedLayout>,
    #[serde(skip)]
    pub(crate) reviewed: bool,
    #[serde(skip)]
    pub(crate) offered: bool,
    #[serde(skip)]
    pub(crate) shared_model: bool,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Disposiciones administradas cuyo contrato ha sido revisado por propietario.
pub enum ManagedLayout {
    SoundLinuxV1,
    BooksLinuxV1,
    #[serde(rename = "selfcare_linux_v1")]
    SelfCareLinuxV1,
    CapitalLinuxV1,
}

fn component(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && !value.starts_with('.')
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
impl Catalog {
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn bundled() -> Result<Self> {
        let mut catalog: Self =
            serde_json::from_str(include_str!("../catalog.json")).map_err(|_| Error::Catalog)?;
        // Solo esta entrada incorpora metadatos revisados del binario.
        for artifact in &mut catalog.artifacts {
            artifact.reviewed = true;
            artifact.offered = true;
        }
        catalog.validate()?;
        Ok(catalog)
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn artifact(&self, id: &str) -> Result<&Artifact> {
        self.artifacts
            .iter()
            .find(|a| a.id == id)
            .ok_or(Error::Unknown)
    }
    /// Elige la mayor versión compatible que realmente ofrece instalación administrada.
    pub fn managed_artifact(
        &self,
        app: &str,
        platform: &str,
        architecture: &str,
    ) -> Option<&Artifact> {
        self.artifacts
            .iter()
            .filter(|a| {
                a.app == app
                    && a.offered
                    && a.platform == platform
                    && a.architecture == architecture
                    && a.supports_managed_installation()
                    && a.validate().is_ok()
            })
            .max_by(|a, b| {
                a.compare_version(&b.version)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn validate(&self) -> Result<()> {
        let mut ids = std::collections::HashSet::new();
        let mut hashes = std::collections::HashSet::new();
        if self.schema != 1 || self.artifacts.is_empty() || self.artifacts.len() > 128 {
            return Err(Error::Catalog);
        }
        // Una aplicación conocida puede declararse sin publicación todavía; nada
        // más se admite como "no disponible".
        if self.unavailable.len() > crate::apps::TODAS.len()
            || self
                .unavailable
                .iter()
                .any(|u| crate::apps::spec(&u.app).is_none() || u.reason != "no-published-release")
        {
            return Err(Error::Catalog);
        }
        for a in &self.artifacts {
            a.validate()?;
            if !ids.insert(&a.id) || !hashes.insert(&a.sha256) {
                return Err(Error::Catalog);
            }
        }
        Ok(())
    }
}
impl Artifact {
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn validate(&self) -> Result<()> {
        let safe = self.reviewed
            && component(&self.id)
            && component(&self.filename)
            && component(&self.version)
            && semver::Version::parse(&self.version).is_ok()
            && self.tag == format!("v{}", self.version)
            && (self.shared_model
                || crate::apps::spec(&self.app).is_some_and(|s| s.repository == self.repository))
            && matches!(self.platform.as_str(), "linux" | "windows" | "macos")
            && matches!(self.architecture.as_str(), "x86_64" | "aarch64")
            && matches!(
                self.format.as_str(),
                "model"
                    | "tar-gz"
                    | "appimage"
                    | "deb"
                    | "rpm"
                    | "nsis"
                    | "msi"
                    | "dmg"
                    | "app-tar-gz"
            )
            && self.bytes > 0
            && (self.managed_layout.is_none()
                || (self.platform == "linux"
                    && self.architecture == "x86_64"
                    && self.format == "tar-gz"
                    && crate::apps::spec(&self.app)
                        .is_some_and(|s| Some(s.layout) == self.managed_layout)))
            && self.bytes <= 64 * 1024 * 1024 * 1024
            && self.sha256.len() == 64
            && self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !safe
            || (!self.shared_model
                && (self.format == "model" || self.bytes > 2 * 1024 * 1024 * 1024))
        {
            return Err(Error::Catalog);
        }
        self.signing_material()?;
        Ok(())
    }
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub(crate) fn signing_material(&self) -> Result<(PublicKey, Signature)> {
        fn text(encoded: &str) -> Result<String> {
            if encoded.len() > 8192 {
                return Err(Error::Catalog);
            }
            String::from_utf8(STANDARD.decode(encoded).map_err(|_| Error::Catalog)?)
                .map_err(|_| Error::Catalog)
        }
        let key = PublicKey::decode(&text(&self.public_key)?).map_err(|_| Error::Catalog)?;
        let signature = Signature::decode(&text(&self.signature)?).map_err(|_| Error::Catalog)?;
        // Solo firmas prehash; admite verificación incremental con memoria acotada.
        key.verify_stream(&signature).map_err(|_| Error::Catalog)?;
        Ok((key, signature))
    }
    /// Construye la dirección de publicación a partir de metadatos revisados.
    pub fn url(&self) -> String {
        format!(
            "https://github.com/{}/releases/download/{}/{}",
            self.repository, self.tag, self.filename
        )
    }
    /// Identidad estable que no puede republicarse con otros bytes.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Aplicación propietaria de la firma y del contrato de instalación.
    pub fn app(&self) -> &str {
        &self.app
    }
    /// Versión declarada y validada del artefacto, sin inferir que esté instalado.
    pub fn version(&self) -> &str {
        &self.version
    }
    /// Sistema operativo al que corresponde este paquete verificado.
    pub fn platform(&self) -> &str {
        &self.platform
    }
    /// Arquitectura de destino declarada por el artefacto.
    pub fn architecture(&self) -> &str {
        &self.architecture
    }
    /// Formato de distribución usado para decidir el instalador compatible.
    pub fn format(&self) -> &str {
        &self.format
    }
    /// Tamaño exacto exigido antes de publicar los bytes descargados.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
    /// Digest esperado que fija la identidad del contenido publicado.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
    /// Indica si existe una disposición administrada declarada, no solo una descarga.
    pub fn supports_managed_installation(&self) -> bool {
        self.managed_layout.is_some()
    }
    /// Compara versiones semánticas y devuelve ausencia si no puede interpretarlas.
    pub fn compare_version(&self, version: &str) -> Option<std::cmp::Ordering> {
        Some(
            semver::Version::parse(&self.version)
                .ok()?
                .cmp(&semver::Version::parse(version).ok()?),
        )
    }
}

/// Substrato de bytes compartido. El llamador debe autenticar el catálogo y su clave
/// antes de construir esta referencia; no registra ni ofrece una aplicación instalable.
impl Artifact {
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn shared_model(
        id: String,
        version: String,
        bytes: u64,
        sha256: String,
        signature: String,
        public_key: String,
    ) -> Result<Self> {
        let artifact = Self {
            id,
            app: "nb.models".into(),
            tag: format!("v{version}"),
            version,
            repository: String::new(),
            filename: "model.bin".into(),
            platform: std::env::consts::OS.into(),
            architecture: std::env::consts::ARCH.into(),
            format: "model".into(),
            bytes,
            sha256,
            signature,
            public_key,
            managed_layout: None,
            reviewed: true,
            offered: false,
            shared_model: true,
        };
        artifact.validate()?;
        Ok(artifact)
    }
}
