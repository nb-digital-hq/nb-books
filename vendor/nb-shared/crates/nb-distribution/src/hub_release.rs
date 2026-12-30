//! La clave editorial de Sound no tiene autoridad sobre la distribución del hub.
use crate::{Error, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};

const ANCHOR: &str = include_str!("../../../distribution/hub.pub");

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
/// Manifiesto del Hub con producto y repositorio propios, verificado contra su anclaje vigente.
pub struct HubRelease {
    schema: u32,
    product: String,
    repository: String,
    version: String,
    tag: String,
    commit: String,
    artifacts: Vec<ReleaseArtifact>,
    #[serde(skip)]
    anchor: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReleaseArtifact {
    platform: String,
    architecture: String,
    format: String,
    filename: String,
    bytes: u64,
    sha256: String,
    signature: String,
}
fn decoded(value: &str) -> Result<String> {
    if value.len() > 4096 {
        return Err(Error::HubRelease);
    }
    String::from_utf8(
        STANDARD
            .decode(value.trim())
            .map_err(|_| Error::HubRelease)?,
    )
    .map_err(|_| Error::HubRelease)
}
fn material(anchor: &str, proof: &str) -> Result<(PublicKey, Signature)> {
    let key = PublicKey::decode(&decoded(anchor)?).map_err(|_| Error::HubRelease)?;
    let signature = Signature::decode(&decoded(proof)?).map_err(|_| Error::HubRelease)?;
    key.verify_stream(&signature)
        .map_err(|_| Error::HubRelease)?;
    Ok((key, signature))
}
fn hex(value: &str, count: usize) -> bool {
    value.len() == count
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
/// Autentica versión, commit y conjunto de artefactos contra el ancla de Hub.
///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
pub fn verify_hub_release(payload: &[u8], proof: &str) -> Result<HubRelease> {
    verify_for_anchor(payload, proof, ANCHOR)
}
fn verify_for_anchor(payload: &[u8], proof: &str, anchor: &str) -> Result<HubRelease> {
    if payload.is_empty() || payload.len() > 65536 {
        return Err(Error::HubRelease);
    }
    let (key, signature) = material(anchor, proof)?;
    key.verify(payload, &signature, false)
        .map_err(|_| Error::HubRelease)?;
    let mut release: HubRelease = serde_json::from_slice(payload).map_err(|_| Error::HubRelease)?;
    let version = semver::Version::parse(&release.version).map_err(|_| Error::HubRelease)?;
    if release.schema != 1
        || release.product != "nb.hub"
        || release.repository != "nb-digital-hq/nb-hub"
        || !version.pre.is_empty()
        || !version.build.is_empty()
        || release.tag != format!("v{}", release.version)
        || !hex(&release.commit, 40)
        || release.artifacts.len() != 8
    {
        return Err(Error::HubRelease);
    }
    let v = &release.version;
    let expected = [
        (
            "linux",
            "x86_64",
            "tar-gz",
            format!("NB.Hub_{v}_amd64.tar.gz"),
        ),
        ("linux", "x86_64", "deb", format!("NB.Hub_{v}_amd64.deb")),
        ("linux", "x86_64", "rpm", format!("NB.Hub-{v}-1.x86_64.rpm")),
        (
            "linux",
            "x86_64",
            "appimage",
            format!("NB.Hub_{v}_amd64.AppImage"),
        ),
        (
            "windows",
            "x86_64",
            "nsis",
            format!("NB.Hub_{v}_x64-setup.exe"),
        ),
        (
            "windows",
            "x86_64",
            "msi",
            format!("NB.Hub_{v}_x64_en-US.msi"),
        ),
        (
            "macos",
            "aarch64",
            "app-tar-gz",
            format!("NB.Hub_{v}_aarch64.app.tar.gz"),
        ),
        ("macos", "aarch64", "dmg", format!("NB.Hub_{v}_aarch64.dmg")),
    ];
    let mut hashes = std::collections::HashSet::new();
    for (platform, architecture, format, filename) in expected {
        let a = release
            .artifacts
            .iter()
            .find(|a| a.filename == filename)
            .ok_or(Error::HubRelease)?;
        if a.platform != platform
            || a.architecture != architecture
            || a.format != format
            || a.bytes == 0
            || a.bytes > 1024 * 1024 * 1024
            || !hex(&a.sha256, 64)
            || !hashes.insert(&a.sha256)
        {
            return Err(Error::HubRelease);
        }
        material(anchor, &a.signature)?;
    }
    release.anchor = anchor.trim().into();
    Ok(release)
}
impl HubRelease {
    /// Versión del candidato autenticado; no implica que se haya instalado.
    pub fn version(&self) -> &str {
        &self.version
    }
    /// Commit de origen autenticado por la firma editorial del manifiesto.
    pub fn commit(&self) -> &str {
        &self.commit
    }
    /// Solo lectura: no extrae, ejecuta ni instala archivos y no consulta la red.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn verify_files(&self, directory: &Path, selected: Option<&str>) -> Result<usize> {
        if self.anchor.is_empty() {
            return Err(Error::HubRelease);
        }
        let mut count = 0;
        for a in self
            .artifacts
            .iter()
            .filter(|a| selected.is_none_or(|name| a.filename == name))
        {
            let path = directory.join(&a.filename);
            if !std::fs::symlink_metadata(&path)
                .map_err(|_| Error::Io)?
                .is_file()
            {
                return Err(Error::HubRelease);
            }
            #[cfg(unix)]
            let mut file = File::from(
                rustix::fs::open(
                    &path,
                    rustix::fs::OFlags::RDONLY
                        | rustix::fs::OFlags::NOFOLLOW
                        | rustix::fs::OFlags::NONBLOCK
                        | rustix::fs::OFlags::CLOEXEC,
                    rustix::fs::Mode::empty(),
                )
                .map_err(|_| Error::Io)?,
            );
            #[cfg(not(unix))]
            let mut file = File::open(&path).map_err(|_| Error::Io)?;
            let info = file.metadata().map_err(|_| Error::Io)?;
            if !info.is_file() || info.len() != a.bytes {
                return Err(Error::Integrity);
            }
            let (key, signature) = material(&self.anchor, &a.signature)?;
            let mut verifier = key
                .verify_stream(&signature)
                .map_err(|_| Error::Integrity)?;
            let mut hash = Sha256::new();
            let mut total = 0;
            let mut buffer = [0u8; 65536];
            loop {
                let n = file.read(&mut buffer).map_err(|_| Error::Io)?;
                if n == 0 {
                    break;
                }
                total += n as u64;
                if total > a.bytes {
                    return Err(Error::Integrity);
                }
                hash.update(&buffer[..n]);
                verifier.update(&buffer[..n]);
            }
            if total != a.bytes || format!("{:x}", hash.finalize()) != a.sha256 {
                return Err(Error::Integrity);
            }
            verifier.finalize().map_err(|_| Error::Integrity)?;
            count += 1;
        }
        if count == 0 {
            return Err(Error::HubRelease);
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests;
