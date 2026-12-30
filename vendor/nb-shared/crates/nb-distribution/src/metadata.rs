//! ADR-011: una firma del propietario no concede autoridad sobre otras apps.
use crate::{Artifact, Catalog, Error, Result, catalog::Unavailable};
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
/// Identidad aceptada que permite continuar aunque cambie la oferta remota.
pub struct ArtifactReference {
    pub id: String,
    pub sha256: String,
}
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
/// Resumen público de la evidencia editorial conservada localmente.
pub struct MetadataInfo {
    pub version: String,
    pub issued_at: u64,
    pub expires_at: u64,
    pub checked_at: u64,
    pub fresh: bool,
}

#[cfg(test)]
const OWNER: &str = "nb.sound";
#[cfg(test)]
const REPOSITORY: &str = "nb-digital-hq/nb-sound";

/// Límite de cuerpo aplicado antes de interpretar un catálogo remoto.
pub(crate) const MAX_PAYLOAD: usize = 65536;
/// Límite del texto de firma que acompaña al catálogo editorial.
pub(crate) const MAX_PROOF: usize = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireCatalog {
    schema: u32,
    owner: String,
    repository: String,
    version: String,
    issued_at: u64,
    expires_at: u64,
    artifacts: Vec<Artifact>,
}

/// Evidencia autenticada. La caducidad controla ofertas, no la integridad histórica.
#[derive(Clone, Debug)]
pub struct OwnerCatalog {
    version: String,
    issued_at: u64,
    expires_at: u64,
    digest: String,
    catalog: Catalog,
    payload: Vec<u8>,
    proof: String,
}

///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub fn verify_sound_catalog(payload: &[u8], proof: &str) -> Result<OwnerCatalog> {
    verify_owner_catalog("nb.sound", payload, proof)
}

///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub fn verify_books_catalog(payload: &[u8], proof: &str) -> Result<OwnerCatalog> {
    verify_owner_catalog("nb.books", payload, proof)
}

///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub fn verify_selfcare_catalog(payload: &[u8], proof: &str) -> Result<OwnerCatalog> {
    verify_owner_catalog("nb.selfcare", payload, proof)
}

///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub fn verify_capital_catalog(payload: &[u8], proof: &str) -> Result<OwnerCatalog> {
    verify_owner_catalog("nb.capital", payload, proof)
}

/// Verifica el catálogo firmado de una aplicación conocida con **su** clave.
/// La firma de un propietario no autentica el catálogo de otro (ADR-011).
///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub fn verify_owner_catalog(app: &str, payload: &[u8], proof: &str) -> Result<OwnerCatalog> {
    let spec = crate::apps::spec(app).ok_or(Error::Metadata)?;
    let anchor = match spec.anchor {
        Some(anchor) => anchor.trim().to_owned(),
        None => Catalog::bundled()?
            .artifacts
            .iter()
            .find(|a| a.app == spec.id)
            .ok_or(Error::Metadata)?
            .public_key
            .clone(),
    };
    verify_with(spec, payload, proof, &anchor)
}

fn text(encoded: &str) -> Result<String> {
    String::from_utf8(STANDARD.decode(encoded).map_err(|_| Error::Metadata)?)
        .map_err(|_| Error::Metadata)
}

#[cfg(test)]
fn verify_for_anchor(payload: &[u8], proof: &str, anchor: &str) -> Result<OwnerCatalog> {
    verify_with(&crate::apps::SOUND, payload, proof, anchor)
}

fn verify_with(
    spec: &crate::apps::AppSpec,
    payload: &[u8],
    proof: &str,
    anchor: &str,
) -> Result<OwnerCatalog> {
    if payload.is_empty() || payload.len() > MAX_PAYLOAD || proof.len() > MAX_PROOF {
        return Err(Error::Metadata);
    }
    let key = PublicKey::decode(&text(anchor)?).map_err(|_| Error::Metadata)?;
    let signature = Signature::decode(&text(proof.trim())?).map_err(|_| Error::Metadata)?;
    key.verify(payload, &signature, false)
        .map_err(|_| Error::Metadata)?;
    // Parsear solo después de autenticar los bytes, sin normalizarlos antes de la firma.
    let wire: WireCatalog = serde_json::from_slice(payload).map_err(|_| Error::Metadata)?;
    let version = Version::parse(&wire.version).map_err(|_| Error::Metadata)?;
    if wire.schema != 1
        || wire.owner != spec.id
        || wire.repository != spec.repository
        || !version.pre.is_empty()
        || !version.build.is_empty()
        || wire
            .expires_at
            .checked_sub(wire.issued_at)
            .is_none_or(|ttl| ttl == 0 || ttl > 30 * 86400)
        || wire.artifacts.len() != spec.formats.len()
    {
        return Err(Error::Metadata);
    }
    let mut artifacts = wire.artifacts;
    let (major, minor, patch) = spec.managed_since;
    for f in spec.formats {
        let (id, platform, architecture, format, filename) = (
            f.id,
            f.platform,
            f.architecture,
            f.format,
            (f.filename)(&wire.version),
        );
        let a = artifacts
            .iter_mut()
            .find(|a| a.id == format!("{id}-v{}", wire.version))
            .ok_or(Error::Metadata)?;
        if a.app != spec.id
            || a.repository != spec.repository
            || a.public_key != anchor
            || a.version != wire.version
            || a.tag != format!("v{}", wire.version)
            || a.filename != filename
            || a.platform != platform
            || a.architecture != architecture
            || a.format != format
            || (a.managed_layout.is_some()
                && (format != "tar-gz"
                    || version < Version::new(major, minor, patch)
                    || a.managed_layout != Some(spec.layout)))
        {
            return Err(Error::Metadata);
        }
        a.reviewed = true;
        a.offered = false;
    }
    let catalog = Catalog {
        schema: 1,
        artifacts,
        unavailable: Vec::<Unavailable>::new(),
    };
    catalog.validate().map_err(|_| Error::Metadata)?;
    Ok(OwnerCatalog {
        version: wire.version,
        issued_at: wire.issued_at,
        expires_at: wire.expires_at,
        digest: format!("{:x}", Sha256::digest(payload)),
        catalog,
        payload: payload.to_vec(),
        proof: proof.trim().to_owned(),
    })
}

impl OwnerCatalog {
    /// Revisión editorial monotónica usada para rechazar rollback del catálogo.
    pub fn version(&self) -> &str {
        &self.version
    }
    /// Instante declarado de emisión de la evidencia firmada.
    pub fn issued_at(&self) -> u64 {
        self.issued_at
    }
    /// Caducidad declarada que limita la oferta, sin borrar evidencia histórica.
    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
    /// Digest del cuerpo firmado que permite detectar mutación de una revisión.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Conserva los bytes exactos autenticados, sin volver a serializar el catálogo.
    pub fn signed_bytes(&self) -> (&[u8], &str) {
        (&self.payload, &self.proof)
    }

    ///
    /// # Errors
    ///
    /// Devuelve el error de caducidad si el instante indicado queda fuera de vigencia.
    pub fn current_catalog(&self, now: u64) -> Result<Catalog> {
        if self.issued_at > now.saturating_add(300) {
            return Err(Error::Metadata);
        }
        if now >= self.expires_at {
            return Err(Error::MetadataExpired);
        }
        let mut catalog = self.catalog.clone();
        for a in &mut catalog.artifacts {
            a.offered = true;
        }
        Ok(catalog)
    }
    /// Obtiene únicamente una versión vinculada a evidencia firmada del propietario.
    /// No convierte esa versión en oferta ni en confirmación de instalación.
    pub fn historical_artifact(&self, id: &str, sha256: &str) -> Option<Artifact> {
        self.catalog
            .artifacts
            .iter()
            .find(|a| a.id == id && a.sha256 == sha256)
            .cloned()
    }
}

#[cfg(test)]
mod tests;

#[cfg(target_os = "linux")]
mod store;
#[cfg(target_os = "linux")]
pub use store::MetadataStore;
