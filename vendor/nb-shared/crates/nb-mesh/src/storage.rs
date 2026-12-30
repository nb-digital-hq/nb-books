//! Identidad y transporte local autorizados; descubrir un nodo no le concede confianza.

use crate::{Error, Result, directory::Directory, random_hex};
use nb_protocol::mesh::{Peer, Scope};
use serde::{Deserialize, Serialize};
use std::{fs::File, net::SocketAddr, path::Path};
use zeroize::Zeroizing;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Metadatos públicos y tombstones; nunca contiene clave privada ni invitación.
pub struct Record {
    schema: u16,
    pub installation: String,
    pub fingerprint: Option<String>,
    pub peers: Vec<Peer>,
}
/// Almacén exclusivo de confianza del nodo y referencia a su custodia nativa.
pub struct Store {
    dir: Directory,
    _lock: File,
    pub record: Record,
}
impl Store {
    /// Abre el registro con controles de propietario, permisos y límites de pares.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn open(root: &Path) -> Result<Self> {
        let dir = Directory::open(root, true)?;
        let lock = dir.lock()?;
        let bytes = dir.read()?;
        let initial = bytes.is_none();
        let record: Record = match bytes {
            Some(bytes) => serde_json::from_slice(&bytes).map_err(|_| Error::InvalidState)?,
            None => Record {
                schema: 1,
                installation: random_hex(16)?,
                fingerprint: None,
                peers: vec![],
            },
        };
        if record.schema != 1
            || record.installation.len() != 32
            || !record
                .installation
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || record
                .fingerprint
                .as_ref()
                .is_some_and(|id| !crate::fingerprint_valid(id))
            || record.peers.len() > 96
        {
            return Err(Error::InvalidState);
        }
        let mut ids = std::collections::BTreeSet::new();
        for peer in &record.peers {
            if !crate::label_valid(&peer.label)
                || !peer
                    .address
                    .parse::<SocketAddr>()
                    .is_ok_and(|a| crate::local_ip(a.ip()) && a.port() > 0)
                || peer.last_activity.is_some_and(|t| t > 253_402_300_799)
                || peer
                    .error
                    .as_ref()
                    .is_some_and(|s| s.len() > 64 || s.chars().any(char::is_control))
                || (peer.revoked && (!peer.scopes.is_empty() || peer.online))
                || !crate::fingerprint_valid(&peer.id)
                || !ids.insert(peer.id.clone())
                || peer.scopes.iter().any(|s| *s != Scope::presence())
            {
                return Err(Error::InvalidState);
            }
        }
        let store = Self {
            dir,
            _lock: lock,
            record,
        };
        if initial {
            store.save()?;
        }
        Ok(store)
    }
    /// Persiste la confianza antes de reconocer cambios de autorización o revocación.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn save(&self) -> Result<()> {
        self.dir
            .replace(&serde_json::to_vec(&self.record).map_err(|_| Error::Storage)?)
    }
    /// Carga la clave anclada o crea una identidad inicial sin fallback inseguro.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn load_key(&mut self, ephemeral: bool) -> Result<Zeroizing<Vec<u8>>> {
        if ephemeral {
            // Identidad expresamente temporal: nunca sustituir una anclada al llavero.
            if self.record.fingerprint.is_some() {
                return Err(Error::InvalidState);
            }
            return Ok(Zeroizing::new(
                rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519)
                    .map_err(|_| Error::Crypto)?
                    .serialize_der(),
            ));
        }
        let entry = keyring::v1::Entry::new(
            "NB Mesh",
            &format!("mesh.identity.v1.{}", self.record.installation),
        )
        .map_err(|_| Error::SecretStore)?;
        match entry.get_secret() {
            Ok(bytes) => {
                let bytes = Zeroizing::new(bytes);
                if bytes.is_empty() || bytes.len() > 4096 {
                    return Err(Error::SecretStore);
                }
                Ok(bytes)
            }
            Err(keyring::v1::Error::NoEntry) if self.record.fingerprint.is_none() => {
                let bytes = Zeroizing::new(
                    rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519)
                        .map_err(|_| Error::Crypto)?
                        .serialize_der(),
                );
                entry.set_secret(&bytes).map_err(|_| Error::SecretStore)?;
                let confirmed = Zeroizing::new(entry.get_secret().map_err(|_| Error::SecretStore)?);
                if *confirmed != *bytes {
                    return Err(Error::SecretStore);
                }
                Ok(bytes)
            }
            _ => Err(Error::SecretStore),
        }
    }
    /// Fija la huella pública para detectar pérdida o sustitución posterior de custodia.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn anchor(&mut self, fingerprint: &str, ephemeral: bool) -> Result<()> {
        if self
            .record
            .fingerprint
            .as_ref()
            .is_some_and(|expected| expected != fingerprint)
        {
            return Err(Error::IdentityChanged);
        }
        if !ephemeral {
            self.record.fingerprint = Some(fingerprint.into());
            self.save()?;
        }
        Ok(())
    }
    /// Actualiza el par validado conservando los límites y la identidad del registro.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn upsert(&mut self, peer: Peer) -> Result<()> {
        let old = self.record.clone();
        if let Some(p) = self.record.peers.iter_mut().find(|p| p.id == peer.id) {
            if p.revoked {
                return Err(Error::Revoked);
            }
            *p = peer;
        } else {
            if self.record.peers.len() >= 96 {
                return Err(Error::Limit);
            }
            self.record.peers.push(peer);
        }
        if let Err(e) = self.save() {
            self.record = old;
            return Err(e);
        }
        Ok(())
    }
}
#[cfg(debug_assertions)]
/// Retira solo la cuenta de llavero referida por el perfil de ensayo bloqueado.
///
/// # Errors
///
/// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
pub fn cleanup_test_identity(root: &Path) -> Result<()> {
    let store = Store::open(root)?;
    let entry = keyring::v1::Entry::new(
        "NB Mesh",
        &format!("mesh.identity.v1.{}", store.record.installation),
    )
    .map_err(|_| Error::SecretStore)?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
        Err(_) => Err(Error::SecretStore),
    }
}
