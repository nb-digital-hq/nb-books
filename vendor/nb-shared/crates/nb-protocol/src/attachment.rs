//! Operaciones administrativas privadas de adhesión; no contienen credenciales persistentes.
use crate::capability::{Epoch, ResourceKey};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
/// Ruta transmitida por un canal autorizado cuya depuración no revela su contenido.
pub struct PrivatePath(PathBuf);
impl PrivatePath {
    /// Envuelve una ruta sin hacerla pública mediante Debug ni conceder acceso al archivo.
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }
    /// Permite usar la ruta dentro de la operación administrativa autorizada.
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}
impl fmt::Debug for PrivatePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrivatePath(<redacted>)")
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Parámetros de un vínculo local que deberá verificar identidad, proceso y consentimiento.
pub struct AttachmentSpec {
    pub key: ResourceKey,
    pub invitation: Epoch,
    pub pid: NonZeroU32,
    pub executable: PrivatePath,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Fallos de verificación o activación del vínculo local.
pub enum AttachmentFailure {
    NoConsent,
    IdentityUnavailable,
    OwnerUnavailable,
    OwnerMismatch,
    Unsupported,
    Internal,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
/// Motivo de denegación explícita por el propietario.
pub enum AttachmentDenial {
    Rejected,
    Busy,
    Unavailable,
    Expired,
    Revoked,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "state",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
/// Estado observable de un intento de adhesión, distinto de la autorización efectiva.
pub enum AttachmentState {
    Pending,
    Connected { key: ResourceKey },
    Denied { reason: AttachmentDenial },
    Failed { code: AttachmentFailure },
    Disconnected,
    Cancelled,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Informe acotado de adhesión sin secretos ni contenido de la app.
pub struct AttachmentReport {
    pub id: Epoch,
    pub result: AttachmentState,
}
