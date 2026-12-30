//! Contrato local de desarrollo. No autentica aplicaciones instaladas ni implementa Mesh.

/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo attachment.
pub mod attachment;
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo capability.
pub mod capability;
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo client.
pub mod client;
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo frame.
pub mod frame;
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo host.
pub mod host;
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo infrastructure.
pub mod infrastructure;
#[cfg(all(feature = "local", any(unix, windows)))]
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo local.
pub mod local;
/// Tipos, framing y transportes del contrato local; no implementa reglas de aplicaciones propietarias. Módulo mesh.
pub mod mesh;

use capability::{ChangeResult, ResourceError, ResourceKey, Revision, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Versión del framing y negociación local; los dominios anuncian sus propios esquemas.
pub const PROTOCOL_VERSION: u16 = 1;
/// Límite de 64 KiB aplicado antes de deserializar una petición o respuesta.
pub const MAX_FRAME_BYTES: usize = 64 * 1024;
/// Máximo entero exacto en JavaScript para conservar correlación entre consumidores.
pub const MAX_REQUEST_ID: u64 = 9_007_199_254_740_991;

/// Los identificadores permanecen representables exactamente en clientes JavaScript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub id: u64,
    #[serde(flatten)]
    pub operation: Operation,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "method", content = "params", rename_all = "snake_case")]
/// Consultas y comandos de una sesión negociada; no concede autorización por sí mismo.
pub enum Operation {
    Hello {
        protocol_version: u16,
    },
    Ping,
    ListCapabilities,
    ResolveModel {
        model_id: String,
    },
    EstimateInfrastructure {
        input: infrastructure::EstimateInput,
    },
    MeshPresence {
        peer_id: String,
    },
    /// Envía datos de la app por NB Mesh a un par; solo ámbitos del catálogo de la propia app.
    MeshSend {
        peer_id: String,
        scope: mesh::Scope,
        body: Value,
    },
    /// Retira los mensajes recibidos por los ámbitos de `app` (hasta `max`).
    MeshReceive {
        app: String,
        max: u16,
    },
    /// Clave de copias `.nbbackup` derivada de la Llave Soberana para `app`.
    BackupAppKey {
        app: String,
    },
    ReadResource {
        key: ResourceKey,
    },
    ChangeResource {
        key: ResourceKey,
        expected: Revision,
        command: Value,
    },
    ObserveResource {
        key: ResourceKey,
        after: Revision,
        wait_ms: u16,
    },
    Shutdown,
}

impl std::fmt::Debug for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Operation([REDACTED])")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
/// Respuesta correlacionada con un único identificador de petición.
pub struct Response {
    pub id: u64,
    #[serde(flatten)]
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", content = "data", rename_all = "snake_case")]
/// Distingue un resultado de dominio de un rechazo del protocolo.
pub enum Outcome {
    Ok(ResultData),
    Error(ErrorCode),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
/// Resultados tipados; una capacidad ausente no se transforma en éxito supuesto.
pub enum ResultData {
    Hello {
        protocol_version: u16,
    },
    Pong,
    Capabilities {
        capabilities: Vec<Capability>,
    },
    ShuttingDown,
    ResourceSnapshot(Snapshot<Value>),
    ResourceChange(ChangeResult<Value>),
    ResourceNoChange,
    MeshPresence(mesh::Peer),
    MeshUnavailable,
    /// El nodo aceptó el mensaje en la cola de la sesión.
    MeshSent,
    /// Mensajes de la app retirados de la bandeja.
    MeshInbox {
        messages: Vec<mesh::Inbound>,
    },
    /// Código estable `MESH_*` de un envío o recepción rechazados.
    MeshFailure {
        code: String,
    },
    /// Clave de copias de la app, en hexadecimal (64 caracteres).
    BackupAppKey {
        app: String,
        key: infrastructure::Secret,
    },
    /// La Llave Soberana no está cargada en NB Hub (bloqueada o sin configurar).
    BackupKeyUnavailable,
    ModelReference(infrastructure::ModelReference),
    InfrastructureEstimate(infrastructure::Estimate),
    InfrastructureUnavailable,
    ResourceFailure {
        code: ResourceError,
    },
}

/// Identidad declarativa de una capacidad; no constituye credencial ni autorización.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub app_id: String,
    pub capability_id: String,
    pub version: u16,
    pub resource: ResourceKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
/// Códigos estables de negociación, orden y autorización sin contenido privado.
pub enum ErrorCode {
    HandshakeRequired,
    AlreadyNegotiated,
    IncompatibleVersion,
    InvalidRequestId,
    RequestIdOutOfOrder,
    Unauthorized,
    PermissionDenied,
}

/// Estado de una única sesión privada. No contiene estado de dominio de las apps.
#[derive(Default)]
pub struct Session {
    negotiated: bool,
    last_id: u64,
}

/// Respuesta y decisión de cierre que produce la máquina de estados de sesión.
pub struct Transition {
    pub response: Response,
    pub close: bool,
}

impl Session {
    /// Comprueba negociación y monotonía antes de despachar una operación de la sesión.
    pub fn handle(&mut self, request: Request) -> Transition {
        let id = request.id;
        if id == 0 || id > MAX_REQUEST_ID {
            return Self::error(id, ErrorCode::InvalidRequestId, true);
        }
        if id <= self.last_id {
            return Self::error(id, ErrorCode::RequestIdOutOfOrder, true);
        }
        self.last_id = id;

        if !self.negotiated {
            return match request.operation {
                Operation::Hello { protocol_version } if protocol_version == PROTOCOL_VERSION => {
                    self.negotiated = true;
                    Self::ok(id, ResultData::Hello { protocol_version }, false)
                }
                Operation::Hello { .. } => Self::error(id, ErrorCode::IncompatibleVersion, true),
                _ => Self::error(id, ErrorCode::HandshakeRequired, true),
            };
        }

        match request.operation {
            Operation::Hello { .. } => Self::error(id, ErrorCode::AlreadyNegotiated, true),
            Operation::Ping => Self::ok(id, ResultData::Pong, false),
            // No se anuncian proveedores ni capacidades que todavía no existen.
            Operation::ListCapabilities => Self::ok(
                id,
                ResultData::Capabilities {
                    capabilities: vec![],
                },
                false,
            ),
            Operation::ResolveModel { .. } | Operation::EstimateInfrastructure { .. } => {
                Self::ok(id, ResultData::InfrastructureUnavailable, false)
            }
            Operation::MeshPresence { .. }
            | Operation::MeshSend { .. }
            | Operation::MeshReceive { .. } => Self::ok(id, ResultData::MeshUnavailable, false),
            Operation::BackupAppKey { .. } => Self::ok(id, ResultData::BackupKeyUnavailable, false),
            Operation::ReadResource { .. }
            | Operation::ChangeResource { .. }
            | Operation::ObserveResource { .. } => Self::ok(
                id,
                ResultData::ResourceFailure {
                    code: ResourceError::Unavailable,
                },
                false,
            ),
            Operation::Shutdown => Self::ok(id, ResultData::ShuttingDown, true),
        }
    }

    fn ok(id: u64, data: ResultData, close: bool) -> Transition {
        Transition {
            response: Response {
                id,
                outcome: Outcome::Ok(data),
            },
            close,
        }
    }

    fn error(id: u64, code: ErrorCode, close: bool) -> Transition {
        Transition {
            response: Response {
                id,
                outcome: Outcome::Error(code),
            },
            close,
        }
    }
}
