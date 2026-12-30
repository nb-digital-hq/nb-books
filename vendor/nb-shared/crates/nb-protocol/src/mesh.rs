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
    /// Envía un mensaje de aplicación a un par en línea con el ámbito ya concedido.
    Send {
        peer_id: String,
        scope: Scope,
        body: serde_json::Value,
    },
    /// Retira hasta `max` mensajes recibidos; nunca bloquea el canal de control.
    Receive {
        #[serde(default)]
        scopes: Option<Vec<Scope>>,
        max: u16,
    },
    /// Sustituye los ámbitos de un par ya vinculado por un subconjunto de los concedidos.
    Restrict {
        peer_id: String,
        scopes: Vec<Scope>,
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
/// Catálogo cerrado de ámbitos que NB Mesh admite en la versión 1.1.
///
/// Cada par concede solo un subconjunto; un ámbito fuera de esta lista se rechaza al emparejar
/// y al recibir datos. Las apps que no incluyen un módulo simplemente no lo solicitan.
pub const SCOPE_CATALOG: &[(&str, &str)] = &[
    ("nb.hub", "mesh.presence"),
    ("nb.hub", "continuity.clipboard"),
    ("nb.hub", "continuity.files"),
    ("nb.hub", "continuity.notifications"),
    ("nb.hub", "continuity.media"),
    ("nb.hub", "continuity.input"),
    ("nb.hub", "continuity.find"),
    ("nb.hub", "continuity.battery"),
    ("nb.hub", "continuity.commands"),
    ("nb.hub", "continuity.links"),
    ("nb.hub", "continuity.dictation"),
    ("nb.hub", "backup.relay"),
    ("nb.hub", "models.share"),
    ("nb.hub", "spotlight.search"),
    ("nb.hub", "agenda.sync"),
    ("nb.hub", "continuity.sms"),
    ("nb.hub", "continuity.calls"),
    ("nb.hub", "continuity.contacts"),
    ("nb.hub", "continuity.filesystem"),
    ("nb.hub", "continuity.system"),
    ("nb.hub", "continuity.connectivity"),
    ("nb.sound", "playback.remote"),
    ("nb.sound", "library.sync"),
    ("nb.books", "reading.sync"),
    ("nb.selfcare", "goals.sync"),
    ("nb.capital", "balances.read"),
];
/// Tamaño máximo del cuerpo JSON de un mensaje de aplicación por NB Mesh.
pub const MAX_BODY_BYTES: usize = 48 * 1024;
impl Scope {
    /// Ámbito mínimo: presencia de NB Hub, sin datos de otras apps.
    pub fn presence() -> Self {
        Self::new("nb.hub", "mesh.presence")
    }
    /// Construye un ámbito sin validarlo; usar [`Scope::known`] antes de concederlo.
    pub fn new(app: &str, capability: &str) -> Self {
        Self {
            app: app.into(),
            capability: capability.into(),
        }
    }
    /// Indica si el ámbito pertenece al catálogo cerrado de la versión.
    pub fn known(&self) -> bool {
        SCOPE_CATALOG
            .iter()
            .any(|(a, c)| *a == self.app && *c == self.capability)
    }
    /// Todos los ámbitos del catálogo, en orden estable.
    pub fn catalog() -> Vec<Self> {
        SCOPE_CATALOG.iter().map(|(a, c)| Self::new(a, c)).collect()
    }
    /// Valida una lista ofrecida o concedida: sin duplicados y solo del catálogo.
    pub fn list_valid(scopes: &[Self]) -> bool {
        scopes.len() <= SCOPE_CATALOG.len()
            && scopes.iter().all(Self::known)
            && scopes
                .iter()
                .enumerate()
                .all(|(i, s)| !scopes[..i].contains(s))
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
/// Mensaje de aplicación recibido de un par autenticado con el ámbito concedido.
pub struct Inbound {
    pub peer_id: String,
    pub scope: Scope,
    pub body: serde_json::Value,
    pub received_at: u64,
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
    Inbox {
        messages: Vec<Inbound>,
    },
    Error {
        code: String,
    },
}
impl std::fmt::Debug for MeshReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MeshReply([REDACTED])")
    }
}
