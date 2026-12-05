//! DTO del plano de control Mesh. No transporta claves privadas ni autoridad editorial.
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
/// Control privado del nodo Mesh; descubrir no autoriza un dispositivo.
pub enum MeshCommand {
    Status,
    Start {
        listen_ip: String,
        port: u16,
        label: String,
        discovery: bool,
        #[serde(default)]
        ephemeral: bool,
    },
    Stop,
    CreateInvitation {
        ttl_seconds: u16,
    },
    CancelInvitation,
    Join {
        uri: String,
    },
    Confirm {
        pair_id: String,
        code: String,
        accept: bool,
        scopes: Vec<Scope>,
    },
    Reconnect {
        peer_id: String,
        #[serde(default)]
        address: Option<String>,
    },
    Revoke {
        peer_id: String,
    },
}
impl std::fmt::Debug for MeshCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MeshCommand([REDACTED])")
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Permiso Mesh limitado a una aplicación y una capacidad concretas.
pub struct Scope {
    pub app: String,
    pub capability: String,
}
impl Scope {
    /// Ámbito mínimo implementado: presencia de NB Hub, sin datos de otras apps.
    pub fn presence() -> Self {
        Self {
            app: "nb.hub".into(),
            capability: "mesh.presence".into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// Identidad fijada, permisos y actividad confirmada de un dispositivo conocido.
pub struct Peer {
    pub id: String,
    pub label: String,
    pub address: String,
    pub scopes: Vec<Scope>,
    pub revoked: bool,
    pub online: bool,
    pub last_activity: Option<u64>,
    pub error: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// Intento temporal que todavía exige comparación del código y consentimiento bilateral.
pub struct Pending {
    pub id: String,
    pub peer_id: String,
    pub label: String,
    pub code: String,
    pub expires_at: u64,
    pub approved: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// Indicio mDNS sin autenticación; nunca equivale a dispositivo conectado.
pub struct Discovered {
    pub id: String,
    pub label: String,
    pub address: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// Instantánea pública del nodo, sus intentos y sus pares, sin claves privadas.
pub struct MeshStatus {
    pub active: bool,
    pub identity: Option<String>,
    pub ephemeral: bool,
    pub listen_address: Option<String>,
    pub interfaces: Vec<String>,
    pub discovery_active: bool,
    pub discovered: Vec<Discovered>,
    pub peers: Vec<Peer>,
    pub pending: Vec<Pending>,
    pub invitation_expires_at: Option<u64>,
    pub revision: u64,
    pub notice: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
/// Respuestas de control Mesh; la invitación solo aparece al solicitarla explícitamente.
pub enum MeshReply {
    Status(MeshStatus),
    Invitation {
        id: String,
        uri: String,
        qr_svg: String,
        expires_at: u64,
    },
    Ack,
    Error {
        code: String,
    },
}
impl std::fmt::Debug for MeshReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MeshReply([REDACTED])")
    }
}
