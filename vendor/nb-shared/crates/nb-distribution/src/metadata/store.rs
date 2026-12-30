//! Índice como commit: una caída no reinicia emisión ni versión aceptadas.
use super::*;
use crate::directory::Directory;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Read, Write},
    path::Path,
};

const MAX_STATE: u64 = 4 * 1024 * 1024;
const MAX_JOURNAL: u64 = 2 * MAX_STATE + 4096;
const MAX_HISTORY: usize = 1024;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Reference {
    sha256: String,
    snapshot: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Index {
    schema: u32,
    version: String,
    issued_at: u64,
    checked_at: u64,
    latest: String,
    artifacts: BTreeMap<String, Reference>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: u32,
    previous: Option<Index>,
    next: Index,
}
#[derive(Clone, Copy)]
enum Phase {
    Journal,
    BodySynced,
    Committed,
}

/// Evidencia editorial privada con historial para detectar rollback y paquetes republicados.
pub struct MetadataStore {
    directory: Directory,
    owner: &'static str,
    verifier: fn(&[u8], &str) -> Result<OwnerCatalog>,
}
fn hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
fn read(directory: &Directory, name: &str, limit: u64) -> Result<Option<Vec<u8>>> {
    if !directory.contains(name)? {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    directory
        .file(name, false, false)?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Io)?;
    if bytes.len() as u64 > limit {
        return Err(Error::Metadata);
    }
    Ok(Some(bytes))
}
fn json<T: serde::de::DeserializeOwned>(
    directory: &Directory,
    name: &str,
    limit: u64,
) -> Result<Option<T>> {
    read(directory, name, limit)?
        .map(|b| serde_json::from_slice(&b).map_err(|_| Error::Metadata))
        .transpose()
}
fn write_json<T: Serialize>(
    directory: &Directory,
    name: &str,
    value: &T,
    limit: u64,
) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| Error::Metadata)?;
    if bytes.len() as u64 > limit {
        return Err(Error::MetadataLimit);
    }
    directory.replace(name, &bytes)
}
fn snapshots(index: &Index) -> BTreeSet<String> {
    index
        .artifacts
        .values()
        .map(|r| r.snapshot.clone())
        .chain(std::iter::once(index.latest.clone()))
        .collect()
}
fn structure(index: &Index) -> Result<()> {
    if index.schema != 1
        || !hex(&index.latest)
        || index.artifacts.is_empty()
        || index.artifacts.len() > 7 * MAX_HISTORY
        || snapshots(index).len() > MAX_HISTORY
        || index
            .artifacts
            .iter()
            .any(|(id, r)| !token(id) || !hex(&r.sha256) || !hex(&r.snapshot))
    {
        return Err(Error::Metadata);
    }
    Ok(())
}
fn identity(a: &Artifact, b: &Artifact) -> Result<bool> {
    // Los campos nuevos también quedan cubiertos; renovar una firma no cambia identidad.
    let mut a = serde_json::to_value(a).map_err(|_| Error::Metadata)?;
    let mut b = serde_json::to_value(b).map_err(|_| Error::Metadata)?;
    a.as_object_mut()
        .ok_or(Error::Metadata)?
        .remove("signature");
    b.as_object_mut()
        .ok_or(Error::Metadata)?
        .remove("signature");
    Ok(a == b)
}
fn merge(catalog: &mut Catalog, artifact: Artifact) -> Result<()> {
    if let Some(existing) = catalog.artifacts.iter_mut().find(|a| a.id == artifact.id) {
        if !identity(existing, &artifact)? {
            return Err(Error::Metadata);
        }
        existing.offered |= artifact.offered;
    } else {
        catalog.artifacts.push(artifact);
    }
    Ok(())
}
impl MetadataStore {
    /// Abre el registro autenticado de propietarios reconocidos.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open(root: &Path) -> Result<Self> {
        Self::open_for(root, "nb.sound")
    }
    /// El almacén de evidencia de una aplicación concreta: cada propietario tiene
    /// su carpeta, su índice y su protección contra rollback por separado.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open_for(root: &Path, app: &str) -> Result<Self> {
        let spec = crate::apps::spec(app).ok_or(Error::Metadata)?;
        let verifier: fn(&[u8], &str) -> Result<OwnerCatalog> = match spec.id {
            "nb.books" => super::verify_books_catalog,
            "nb.selfcare" => super::verify_selfcare_catalog,
            "nb.capital" => super::verify_capital_catalog,
            _ => verify_sound_catalog,
        };
        Ok(Self {
            directory: Directory::open(root)?.child(spec.id, true)?,
            owner: spec.id,
            verifier,
        })
    }
    fn lock(&self) -> Result<File> {
        let file = self.directory.file("metadata.lock", true, false)?;
        file.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => Error::Busy,
            _ => Error::Io,
        })?;
        Ok(file)
    }
    fn snapshot(&self, digest: &str) -> Result<OwnerCatalog> {
        if !hex(digest) {
            return Err(Error::Metadata);
        }
        let bytes = read(
            &self.directory,
            &format!("{digest}.json"),
            MAX_PAYLOAD as u64,
        )?
        .ok_or(Error::Metadata)?;
        if format!("{:x}", Sha256::digest(&bytes)) != digest {
            return Err(Error::Metadata);
        }
        let proof = read(&self.directory, &format!("{digest}.sig"), MAX_PROOF as u64)?
            .ok_or(Error::Metadata)?;
        (self.verifier)(
            &bytes,
            std::str::from_utf8(&proof).map_err(|_| Error::Metadata)?,
        )
    }
    fn validate(&self, index: &Index) -> Result<OwnerCatalog> {
        structure(index)?;
        let current = self.snapshot(&index.latest)?;
        if current.issued_at() != index.issued_at || current.version() != index.version {
            return Err(Error::Metadata);
        }
        for a in &current.catalog.artifacts {
            if index.artifacts.get(&a.id)
                != Some(&Reference {
                    sha256: a.sha256.clone(),
                    snapshot: index.latest.clone(),
                })
            {
                return Err(Error::Metadata);
            }
        }
        Ok(current)
    }
    fn collect(&self, index: Option<&Index>) -> Result<()> {
        let keep = index.map(snapshots).unwrap_or_default();
        for name in self.directory.entries()? {
            if matches!(
                name.as_str(),
                "metadata.lock"
                    | "index.json"
                    | "pending.json"
                    | "index.json.next"
                    | "pending.json.next"
            ) {
                continue;
            }
            let (digest, extension) = name.rsplit_once('.').ok_or(Error::Metadata)?;
            if !hex(digest) || !matches!(extension, "json" | "sig") {
                return Err(Error::Metadata);
            }
            if !keep.contains(digest) {
                self.directory.unlink(&name)?;
            }
        }
        Ok(())
    }
    fn recover(&self) -> Result<Option<Index>> {
        let current: Option<Index> = json(&self.directory, "index.json", MAX_STATE)?;
        if let Some(index) = &current {
            self.validate(index)?;
        }
        let pending: Option<Journal> = json(&self.directory, "pending.json", MAX_JOURNAL)?;
        if let Some(pending) = pending {
            if pending.schema != 1 {
                return Err(Error::Metadata);
            }
            structure(&pending.next)?;
            if let Some(previous) = &pending.previous {
                structure(previous)?;
            }
            if current.as_ref() != Some(&pending.next) && current != pending.previous {
                return Err(Error::Metadata);
            }
            self.collect(current.as_ref())?;
            self.directory.unlink("index.json.next")?;
            self.directory.unlink("pending.json.next")?;
            self.directory.unlink("pending.json")?;
        } else if current.is_none() {
            // Sin índice ni diario solo un bootstrap aún no escrito es recuperable.
            // Perder el índice de un almacén con evidencias no reinicia su máximo.
            if self
                .directory
                .entries()?
                .iter()
                .any(|n| !matches!(n.as_str(), "metadata.lock" | "pending.json.next"))
            {
                return Err(Error::Metadata);
            }
            self.directory.unlink("pending.json.next")?;
        } else {
            self.collect(current.as_ref())?;
            self.directory.unlink("index.json.next")?;
            self.directory.unlink("pending.json.next")?;
        }
        Ok(current)
    }
    fn artifact(&self, index: &Index, reference: &ArtifactReference) -> Result<Artifact> {
        if !token(&reference.id) || !hex(&reference.sha256) {
            return Err(Error::Metadata);
        }
        let location = index
            .artifacts
            .get(&reference.id)
            .filter(|r| r.sha256 == reference.sha256)
            .ok_or(Error::Metadata)?;
        self.snapshot(&location.snapshot)?
            .historical_artifact(&reference.id, &reference.sha256)
            .ok_or(Error::Metadata)
    }
    fn info(index: &Index, catalog: &OwnerCatalog, now: u64) -> MetadataInfo {
        MetadataInfo {
            version: catalog.version().into(),
            issued_at: catalog.issued_at(),
            expires_at: catalog.expires_at(),
            checked_at: index.checked_at,
            fresh: catalog.current_catalog(now).is_ok(),
        }
    }
    ///
    /// # Errors
    ///
    /// Falla si la evidencia no puede leerse, validarse o recuperarse del almacén propio.
    pub fn load(
        &self,
        now: u64,
        required: &[ArtifactReference],
    ) -> Result<(Catalog, Option<MetadataInfo>)> {
        if required.len() > 16 {
            return Err(Error::MetadataLimit);
        }
        let _lock = self.lock()?;
        let state = self.recover()?;
        let mut catalog = Catalog::bundled()?;
        let info = if let Some(index) = state.as_ref() {
            let current = self.validate(index)?;
            let version = Version::parse(current.version()).map_err(|_| Error::Metadata)?;
            // Solo un binario nuevo del Hub puede aportar una base revisada mayor.
            for a in &mut catalog.artifacts {
                a.offered = Version::parse(&a.version).is_ok_and(|v| v > version);
            }
            let offered = current
                .current_catalog(now)
                .unwrap_or_else(|_| current.catalog.clone());
            for a in offered.artifacts {
                merge(&mut catalog, a)?;
            }
            Some(Self::info(index, &current, now))
        } else {
            None
        };
        for reference in required {
            if let Some(a) = catalog.artifacts.iter().find(|a| a.id == reference.id) {
                if a.sha256 != reference.sha256 {
                    return Err(Error::Metadata);
                }
            } else {
                merge(
                    &mut catalog,
                    self.artifact(state.as_ref().ok_or(Error::Metadata)?, reference)?,
                )?;
            }
        }
        catalog.validate()?;
        Ok((catalog, info))
    }
    /// Lookup explícito de una versión ya autenticada; no la convierte en oferta.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn lookup(&self, id: &str) -> Result<Artifact> {
        if !token(id) {
            return Err(Error::Unknown);
        }
        let _lock = self.lock()?;
        let state = self.recover()?;
        if let Some(mut a) = Catalog::bundled()?
            .artifacts
            .into_iter()
            .find(|a| a.id == id)
        {
            a.offered = false;
            return Ok(a);
        }
        let index = state.as_ref().ok_or(Error::Unknown)?;
        let reference = index.artifacts.get(id).ok_or(Error::Unknown)?;
        self.artifact(
            index,
            &ArtifactReference {
                id: id.into(),
                sha256: reference.sha256.clone(),
            },
        )
    }

    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn accept(&self, owner: &OwnerCatalog, now: u64) -> Result<MetadataInfo> {
        self.accept_inner(owner, now, MAX_HISTORY, |_| Ok(()))
    }
    fn accept_inner(
        &self,
        owner: &OwnerCatalog,
        now: u64,
        history_limit: usize,
        mut checkpoint: impl FnMut(Phase) -> Result<()>,
    ) -> Result<MetadataInfo> {
        owner.current_catalog(now)?;
        // Aunque el tipo solo se construye tras verificar, comprobar también su anclaje
        // en esta instancia impide introducir evidencia de otro propietario/verificador.
        let (body, proof) = owner.signed_bytes();
        let owner = (self.verifier)(body, proof)?;
        let _lock = self.lock()?;
        let previous = self.recover()?;
        let bundled = Catalog::bundled()?;
        let floor = bundled
            .artifacts
            .iter()
            .filter(|a| a.app == self.owner)
            .filter_map(|a| Version::parse(&a.version).ok())
            .max()
            // Una aplicación sin versiones incorporadas no tiene suelo propio.
            .unwrap_or(Version::new(0, 0, 0));
        let version = Version::parse(owner.version()).map_err(|_| Error::Metadata)?;
        if version < floor {
            return Err(Error::MetadataRollback);
        }
        if let Some(index) = &previous
            && (owner.issued_at() < index.issued_at
                || version < Version::parse(&index.version).map_err(|_| Error::Metadata)?
                || (owner.issued_at() == index.issued_at && owner.digest() != index.latest))
        {
            return Err(Error::MetadataRollback);
        }
        let mut next = Index {
            schema: 1,
            version: owner.version().into(),
            issued_at: owner.issued_at(),
            checked_at: now,
            latest: owner.digest().into(),
            artifacts: previous
                .as_ref()
                .map(|s| s.artifacts.clone())
                .unwrap_or_default(),
        };
        for a in &owner.catalog.artifacts {
            if let Some(known) = bundled.artifacts.iter().find(|old| old.id == a.id)
                && !identity(known, a)?
            {
                return Err(Error::Metadata);
            }
            if let Some(old) = previous
                .as_ref()
                .filter(|s| s.artifacts.contains_key(&a.id))
            {
                let known = self.artifact(
                    old,
                    &ArtifactReference {
                        id: a.id.clone(),
                        sha256: old.artifacts[&a.id].sha256.clone(),
                    },
                )?;
                if !identity(&known, a)? {
                    return Err(Error::Metadata);
                }
            }
            next.artifacts.insert(
                a.id.clone(),
                Reference {
                    sha256: a.sha256.clone(),
                    snapshot: owner.digest().into(),
                },
            );
        }
        if snapshots(&next).len() > history_limit || next.artifacts.len() > 7 * history_limit {
            return Err(Error::MetadataLimit);
        }
        structure(&next)?;
        write_json(
            &self.directory,
            "pending.json",
            &Journal {
                schema: 1,
                previous: previous.clone(),
                next: next.clone(),
            },
            MAX_JOURNAL,
        )?;
        checkpoint(Phase::Journal)?;
        if self
            .directory
            .contains(&format!("{}.json", owner.digest()))?
        {
            let known = self.snapshot(owner.digest())?;
            if known.digest() != owner.digest() {
                return Err(Error::Metadata);
            }
        } else {
            for (suffix, bytes) in [("json", body), ("sig", proof.as_bytes())] {
                let mut file =
                    self.directory
                        .file(&format!("{}.{suffix}", owner.digest()), true, true)?;
                file.write_all(bytes)
                    .and_then(|_| file.sync_all())
                    .map_err(|_| Error::Io)?;
            }
            self.directory.sync()?;
        }
        checkpoint(Phase::BodySynced)?;
        write_json(&self.directory, "index.json", &next, MAX_STATE)?;
        checkpoint(Phase::Committed)?;
        self.collect(Some(&next))?;
        self.directory.unlink("pending.json")?;
        self.validate(&next)?;
        Ok(Self::info(&next, &owner, now))
    }
}

#[cfg(test)]
mod tests;
