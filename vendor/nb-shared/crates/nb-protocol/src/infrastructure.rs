//! Contratos v1 de recursos compartidos. Secretos redaccionados; administración solo por canal privado.
use crate::attachment::PrivatePath;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;
#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
/// Texto sensible con borrado de memoria y Debug redaccionado.
pub struct Secret(pub Zeroizing<String>);
impl PartialEq for Secret {
    fn eq(&self, other: &Self) -> bool {
        // Comparación sin cortocircuito por contenido (solo la longitud es pública).
        let (a, b) = (self.0.as_bytes(), other.0.as_bytes());
        a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
    }
}
impl Eq for Secret {}
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret([REDACTED])")
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
/// Operaciones administrativas de recursos compartidos; las apps consumidoras no reciben este canal.
pub enum Command {
    Status,
    ModelsImport {
        body: String,
        signature: String,
        publisher: String,
        consent: bool,
    },
    ModelsPrepare {
        id: String,
        #[serde(default)]
        development_loopback: bool,
    },
    ModelsPause {
        id: String,
    },
    ModelsRemove {
        id: String,
    },
    BackupGenerate {
        words: u8,
    },
    BackupImport {
        phrase: Secret,
    },
    BackupReveal,
    BackupConfirm {
        phrase: Secret,
        store: bool,
    },
    BackupLoad,
    BackupForget,
    BackupLock,
    BackupCreate {
        source: PrivatePath,
        destination: PrivatePath,
        app: String,
    },
    BackupVerify {
        source: PrivatePath,
    },
    BackupRestore {
        source: PrivatePath,
        destination: PrivatePath,
    },
    PortsToken {
        token: Secret,
        persist: bool,
    },
    PortsForget,
    PortsLoad,
    Estimate {
        input: EstimateInput,
    },
    Enqueue {
        input: EstimateInput,
        estimate_id: String,
        consent: bool,
    },
    Dequeue {
        id: String,
    },
    Execute {
        id: String,
    },
}
impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("InfrastructureCommand([REDACTED])")
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
/// Resultados de recursos compartidos; una frase solo se devuelve a la operación explícita de revelado.
pub enum Reply {
    State {
        models: ModelsStatus,
        backup: KeyStatus,
        ports: PortsStatus,
    },
    BackupStarted {
        id: String,
    },
    Seed {
        phrase: Secret,
        words: usize,
    },
    Key {
        state: KeyStatus,
    },
    Backup {
        manifest: BackupManifest,
    },
    Estimate {
        estimate: Estimate,
    },
    Ack,
    Error {
        code: String,
    },
}
impl std::fmt::Debug for Reply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("InfrastructureReply([REDACTED])")
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
/// Estado y progreso de un artefacto; verificar bytes no certifica inferencia.
pub struct ModelRow {
    pub id: String,
    pub name: String,
    pub runtime: String,
    pub bytes: u64,
    pub sha256: String,
    pub required_by: Vec<String>,
    pub license: String,
    pub state: String,
    pub downloaded: u64,
    pub error: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
/// Inventario compartido y espacio real del volumen, sin inventar modelos publicados.
pub struct ModelsStatus {
    pub models: Vec<ModelRow>,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub catalog_revision: u64,
    pub publisher: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
/// Separa llave desbloqueada, confirmación pendiente y custodia persistente.
pub struct KeyStatus {
    pub job: Option<BackupJob>,
    pub ready: bool,
    pub pending_confirmation: bool,
    pub persisted: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Tipo de exportación que declara el propietario; el hub no interpreta SQLite.
pub enum ExportKind {
    UserExport,
    SqliteSnapshot,
    SqliteDelta,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
/// Manifiesto cifrado v1 con app, base de delta, tamaño y hash del contenido.
pub struct BackupManifest {
    pub schema: u16,
    pub app: String,
    pub export_version: u16,
    pub kind: ExportKind,
    pub base_sha256: Option<String>,
    pub bytes: u64,
    pub sha256: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Puerto opcional elegido; no implica que exista un conector remoto operativo.
pub enum Service {
    Cloud,
    Turbo,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
/// Parámetros locales de una estimación previa por aplicación.
pub struct EstimateInput {
    pub app: String,
    pub service: Service,
    pub bytes: u64,
    pub local_free_bytes: u64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
/// Estimación determinista sin saldo, precio ni disponibilidad remota supuestos.
pub struct Estimate {
    pub schema: u16,
    pub id: String,
    pub app: String,
    pub service: Service,
    pub bytes: u64,
    pub fixed_gb_tier: Option<u64>,
    pub offload_recommended: bool,
    pub remote_configured: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
/// Solicitud pendiente local; no es una subida ni un trabajo aceptado por un servidor.
pub struct Queued {
    pub id: String,
    pub estimate: Estimate,
    pub state: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
/// Estado local de token y cola; la versión 1.0 no incluye conectores remotos.
pub struct PortsStatus {
    pub remote_configured: bool,
    pub token_present: bool,
    pub token_persisted: bool,
    pub jobs: Vec<Queued>,
}

/// Puerto de respaldo propietario v1. No se anuncia disponible sin un adaptador real.
/// Los bloques viajan por IPC autenticado, nunca mediante rutas privadas de la app.
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum BackupOwnerRequest {
    Export {
        kind: ExportKind,
        base_sha256: Option<String>,
    },
    ReadExport {
        ticket: String,
        offset: u64,
        max_bytes: u16,
    },
    BeginRestore {
        manifest: BackupManifest,
        expected_revision: String,
    },
    WriteRestore {
        ticket: String,
        offset: u64,
        bytes_base64: String,
    },
    CommitRestore {
        ticket: String,
    },
    Cancel {
        ticket: String,
    },
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
/// Respuesta del futuro adaptador propietario; los bloques no se incluyen en Debug.
pub enum BackupOwnerReply {
    ExportReady {
        ticket: String,
        manifest: BackupManifest,
        expires_at: u64,
    },
    Block {
        offset: u64,
        bytes_base64: String,
        eof: bool,
    },
    RestoreReady {
        ticket: String,
    },
    RestoreCommitted {
        revision: String,
    },
    Cancelled,
    Unavailable,
    Conflict {
        revision: String,
    },
    Error {
        code: String,
    },
}
impl std::fmt::Debug for BackupOwnerReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BackupOwnerReply([REDACTED])")
    }
}

impl std::fmt::Debug for BackupOwnerRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BackupOwnerRequest([REDACTED])")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
/// Estado de sesión de un trabajo local cancelable y su resultado autenticado.
pub struct BackupJob {
    pub id: String,
    pub state: String,
    pub manifest: Option<BackupManifest>,
    pub error: Option<String>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Referencia concedida tras verificar bytes, con hash, tamaño y lease temporal.
pub struct ModelReference {
    pub model_id: String,
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    pub lease_seconds: u16,
}

/// Declaración versionada distribuida por la app propietaria, no inferida de sus archivos.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ModelRequirement {
    pub model_id: String,
    pub version: String,
    pub runtime: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
/// Requisitos declarados por la app; no se infieren de sus archivos privados.
pub struct ApplicationModelRequirements {
    pub schema: u16,
    pub app: String,
    pub models: Vec<ModelRequirement>,
}

/// Trabajo remoto futuro: no declara una operación disponible ni una conexión activa.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EphemeralTask {
    pub schema: u16,
    pub app: String,
    pub operation: String,
    pub request_id: String,
    pub expires_at: u64,
    pub max_output_bytes: u64,
}

impl std::fmt::Debug for ModelReference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ModelReference([REDACTED])")
    }
}
