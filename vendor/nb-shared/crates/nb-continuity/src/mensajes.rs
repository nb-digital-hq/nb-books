//! Mensajes de continuidad que viajan por NB Mesh dentro de `Wire::Data`.
//!
//! El formato es JSON etiquetado por `t`. Cada mensaje pertenece a un único ámbito del
//! catálogo de NB Mesh; el receptor rechaza los que llegan por un ámbito distinto, de modo
//! que conceder «portapapeles» nunca habilita «control remoto».

use crate::{Error, Result};
use nb_protocol::mesh::Scope;
use serde::{Deserialize, Serialize};

/// Versión del vocabulario de continuidad anunciada en [`Mensaje::Hello`].
pub const VERSION: u16 = 1;
const TEXTO_MAX: usize = 32 * 1024;
const CORTO_MAX: usize = 256;

/// Botón del puntero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Boton {
    Izquierdo,
    Derecho,
    Central,
}

/// Teclas especiales que el teclado remoto puede pulsar; el texto libre va por [`Mensaje::Text`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tecla {
    Enter,
    Retroceso,
    Tab,
    Escape,
    Izquierda,
    Derecha,
    Arriba,
    Abajo,
    Inicio,
    Fin,
    RePag,
    AvPag,
    Suprimir,
    Espacio,
    Super,
    F5,
    F11,
    ReproducirPausar,
    Siguiente,
    Anterior,
    SubirVolumen,
    BajarVolumen,
    Silenciar,
}

/// Modificadores que acompañan a una tecla especial.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modificador {
    Ctrl,
    Shift,
    Alt,
    Super,
}

/// Órdenes de reproducción que un dispositivo envía al reproductor del otro.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "a", rename_all = "snake_case")]
pub enum AccionMedios {
    Reproducir,
    Pausar,
    Alternar,
    Siguiente,
    Anterior,
    Detener,
    Buscar {
        ms: u64,
    },
    Volumen {
        porcentaje: u8,
    },
    /// Trae al frente el reproductor (en NB Sound, la orden `abrir` del buzón).
    Abrir,
}

/// Comando remoto publicado por el PC: el teléfono solo ve el ID y el nombre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComandoPublico {
    pub id: String,
    pub nombre: String,
}

/// Vocabulario completo de continuidad (portapapeles, archivos, notificaciones, medios,
/// entrada, buscar dispositivo, batería, comandos, enlaces y dictado).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case", deny_unknown_fields)]
pub enum Mensaje {
    /// Presentación al abrir sesión: qué módulos incluye cada extremo.
    Hello {
        dispositivo: String,
        tipo: String,
        so: String,
        modulos: Vec<String>,
        version: u16,
    },
    Clipboard {
        text: String,
    },
    Link {
        url: String,
    },
    FileOffer {
        id: String,
        name: String,
        size: u64,
        sha256: String,
        /// Carpeta compartida de destino en el teléfono (subida desde el explorador del PC).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dest: Option<String>,
    },
    FileAccept {
        id: String,
    },
    FileChunk {
        id: String,
        index: u32,
        data: String,
    },
    FileDone {
        id: String,
    },
    FileCancel {
        id: String,
        reason: String,
    },
    Notification {
        id: String,
        app: String,
        title: String,
        text: String,
        time: u64,
        /// Etiquetas de las acciones de la notificación (como mucho 8).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        actions: Vec<String>,
        /// Admite respuesta escrita (RemoteInput de Android).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        replyable: bool,
    },
    /// El PC pulsa una acción de la notificación del teléfono (por su etiqueta).
    NotificationAction {
        id: String,
        action: String,
    },
    /// El PC responde con texto a una notificación que lo admite.
    NotificationReply {
        id: String,
        text: String,
    },
    NotificationRemoved {
        id: String,
    },
    NotificationDismiss {
        id: String,
    },
    MediaState {
        player: String,
        title: String,
        artist: String,
        playing: bool,
        position_ms: u64,
        duration_ms: u64,
        volume: Option<u8>,
    },
    MediaControl {
        action: AccionMedios,
    },
    MediaRequest,
    Pointer {
        dx: f64,
        dy: f64,
    },
    Scroll {
        dx: f64,
        dy: f64,
    },
    Button {
        button: Boton,
        pressed: bool,
    },
    Click {
        button: Boton,
        count: u8,
    },
    Key {
        key: Tecla,
        #[serde(default)]
        modifiers: Vec<Modificador>,
    },
    Text {
        text: String,
    },
    Find {
        ring: bool,
    },
    Battery {
        level: u8,
        charging: bool,
    },
    CommandListRequest,
    CommandList {
        commands: Vec<ComandoPublico>,
    },
    CommandRun {
        id: String,
    },
    CommandResult {
        id: String,
        ok: bool,
    },
    Dictation {
        text: String,
        #[serde(rename = "final")]
        terminado: bool,
    },
    /// Dictado para una app de la suite: el PC lo deja como orden `dictado` (`{texto}`) en el
    /// buzón de esa app, solo si la app la anuncia (p. ej. NB Capital abre la entrada rápida).
    AppDictation {
        app: String,
        text: String,
    },
    /// Toque de atención: el otro extremo muestra un aviso con el texto opcional.
    Ping {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// El puntero láser de presentaciones (coordenadas 0–1 de la pantalla del PC).
    Laser {
        x: f64,
        y: f64,
        visible: bool,
    },
    /// Pide la lista de conversaciones SMS.
    SmsThreadsRequest,
    /// Conversaciones SMS del teléfono (como mucho 50, la más reciente primero).
    SmsThreads {
        threads: Vec<HiloSms>,
    },
    /// Pide mensajes de una conversación, anteriores a `before` (ms UNIX) si se indica.
    SmsMessagesRequest {
        thread: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        before: Option<u64>,
        limit: u16,
    },
    /// Página de mensajes de una conversación (del más antiguo al más reciente).
    SmsMessages {
        thread: String,
        messages: Vec<MensajeSms>,
        more: bool,
    },
    /// SMS nuevo recibido o enviado en el teléfono.
    SmsReceived {
        thread: String,
        message: MensajeSms,
    },
    /// El PC pide enviar un SMS desde el teléfono.
    SmsSend {
        id: String,
        address: String,
        body: String,
    },
    /// Resultado del envío (`code` estable: `SMS_PERMISSION`, `SMS_FAILED`…).
    SmsResult {
        id: String,
        ok: bool,
        #[serde(default)]
        code: String,
    },
    /// Estado de la llamada del teléfono.
    CallState {
        state: EstadoLlamada,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        number: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// Pide contactos por páginas.
    ContactsRequest {
        offset: u32,
    },
    /// Página de contactos (como mucho 200).
    Contacts {
        offset: u32,
        total: u32,
        contacts: Vec<Contacto>,
    },
    /// Lista una carpeta compartida del teléfono (`""` = raíces).
    FsList {
        path: String,
        #[serde(default)]
        offset: u32,
    },
    /// Contenido de una carpeta (como mucho 200 entradas por página).
    FsListing {
        path: String,
        offset: u32,
        total: u32,
        entries: Vec<EntradaFs>,
    },
    /// Pide un archivo: el teléfono lo envía con `file_offer` por `continuity.files`.
    FsGet {
        path: String,
    },
    /// Borra un archivo o carpeta vacía (el PC ya pidió confirmación).
    FsDelete {
        path: String,
    },
    /// Resultado de una operación de archivos (`op`: `get`, `delete`, `put`, `list`).
    FsResult {
        op: String,
        path: String,
        ok: bool,
        #[serde(default)]
        code: String,
    },
    /// Pide el estado de volumen y bloqueo del PC.
    SystemRequest,
    /// Volumen del PC (`None` si el sistema no deja leerlo) y si puede bloquearse.
    SystemState {
        #[serde(default)]
        volume: Option<u8>,
        #[serde(default)]
        muted: Option<bool>,
        lock: bool,
    },
    /// Cambia el volumen del PC: valor absoluto, paso relativo o silencio.
    SystemVolume {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        volume: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        step: Option<i8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mute: Option<bool>,
    },
    /// Bloquea la sesión del PC.
    SystemLock,
    /// Conectividad del teléfono: red, tecnología móvil y señal 0–4.
    Connectivity {
        network: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tech: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        signal: Option<u8>,
    },
    /// El teléfono pide los saldos de NB Capital (ámbito `nb.capital/balances.read`).
    BalancesRequest,
    /// Respuesta del PC: la instantánea que NB Capital publicó en el buzón, ya sin cifras si
    /// la app las oculta. Nunca números de cuenta ni movimientos.
    Balances {
        /// Datos del tablero de NB Capital (`moneda`, `saldoTotal`, `cuentas`, `presupuestoMes`,
        /// `montosOcultos`) o `null` si NB Capital no publica.
        datos: serde_json::Value,
        /// Segundos UNIX de la instantánea (0 si no hay).
        actualizado: u64,
    },
    /// El teléfono pide la Agenda de Vida (ámbito `nb.hub/agenda.sync`).
    AgendaRequest,
    /// Respuesta del PC: los próximos eventos que publican las apps, ya ordenados
    /// (`nb_suite::agenda::Evento`), como mucho [`AGENDA_EVENTOS_MAX`].
    Agenda {
        eventos: serde_json::Value,
    },
}

/// Conversación SMS.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiloSms {
    pub id: String,
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub snippet: String,
    pub date: u64,
    pub unread: u32,
}

/// Mensaje SMS (fecha en ms UNIX).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MensajeSms {
    pub id: String,
    pub address: String,
    pub body: String,
    pub date: u64,
    pub outgoing: bool,
}

/// Contacto del teléfono (solo nombre y números).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contacto {
    pub id: String,
    pub name: String,
    pub phones: Vec<String>,
}

/// Entrada de una carpeta compartida del teléfono.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntradaFs {
    pub name: String,
    pub dir: bool,
    pub size: u64,
    pub modified: u64,
}

/// Estado de una llamada del teléfono.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoLlamada {
    /// Sonando (entrante).
    Ringing,
    /// En curso (contestada o saliente).
    Offhook,
    /// Colgada.
    Idle,
}

/// Número de teléfono razonable: dígitos, `+`, espacios, guiones, paréntesis, `#` y `*`.
pub fn numero_valido(s: &str) -> bool {
    !s.trim().is_empty()
        && s.len() <= 64
        && s.chars()
            .all(|c| c.is_ascii_digit() || " +-().#*".contains(c))
}

/// Ruta relativa de una carpeta compartida: sin `..`, sin `\`, sin controles.
pub fn ruta_valida(s: &str) -> bool {
    s.len() <= 1024
        && !s.chars().any(char::is_control)
        && !s.contains('\\')
        && s.split('/').all(|p| p != ".." && p != ".")
}

/// Apps que aceptan dictado remoto por el buzón.
pub const APPS_DICTADO: [&str; 4] = ["nb.capital", "nb.books", "nb.selfcare", "nb.sound"];
/// Tamaño máximo de `Balances.datos` serializado.
pub const SALDOS_MAX: usize = 16 * 1024;
/// Eventos que lleva como mucho una respuesta `Agenda`.
pub const AGENDA_EVENTOS_MAX: usize = 50;
/// Tamaño máximo de `Agenda.eventos` serializado: 50 eventos con título y descripción al límite.
pub const AGENDA_MAX: usize = 64 * 1024;

fn hub(capacidad: &str) -> Scope {
    Scope::new("nb.hub", capacidad)
}

fn corto(s: &str) -> bool {
    s.len() <= CORTO_MAX && !s.chars().any(char::is_control)
}

fn id_valido(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn sms_valido(m: &MensajeSms) -> bool {
    corto(&m.id) && m.address.len() <= 256 && m.body.len() <= 8192
}

fn finito(v: f64, limite: f64) -> bool {
    v.is_finite() && v.abs() <= limite
}

impl Mensaje {
    /// Ámbito de NB Mesh por el que debe viajar este mensaje.
    pub fn ambito(&self) -> Scope {
        match self {
            Self::Hello { .. } => Scope::presence(),
            Self::Clipboard { .. } => hub("continuity.clipboard"),
            Self::Link { .. } => hub("continuity.links"),
            Self::FileOffer { .. }
            | Self::FileAccept { .. }
            | Self::FileChunk { .. }
            | Self::FileDone { .. }
            | Self::FileCancel { .. } => hub("continuity.files"),
            Self::Notification { .. }
            | Self::NotificationRemoved { .. }
            | Self::NotificationDismiss { .. } => hub("continuity.notifications"),
            Self::MediaState { .. } | Self::MediaControl { .. } | Self::MediaRequest => {
                hub("continuity.media")
            }
            Self::Pointer { .. }
            | Self::Scroll { .. }
            | Self::Button { .. }
            | Self::Click { .. }
            | Self::Key { .. }
            | Self::Text { .. } => hub("continuity.input"),
            Self::Find { .. } => hub("continuity.find"),
            Self::Battery { .. } => hub("continuity.battery"),
            Self::CommandListRequest
            | Self::CommandList { .. }
            | Self::CommandRun { .. }
            | Self::CommandResult { .. } => hub("continuity.commands"),
            Self::Dictation { .. } | Self::AppDictation { .. } => hub("continuity.dictation"),
            Self::Ping { .. } => Scope::presence(),
            Self::Laser { .. } => hub("continuity.input"),
            Self::NotificationAction { .. } | Self::NotificationReply { .. } => {
                hub("continuity.notifications")
            }
            Self::SmsThreadsRequest
            | Self::SmsThreads { .. }
            | Self::SmsMessagesRequest { .. }
            | Self::SmsMessages { .. }
            | Self::SmsReceived { .. }
            | Self::SmsSend { .. }
            | Self::SmsResult { .. } => hub("continuity.sms"),
            Self::CallState { .. } => hub("continuity.calls"),
            Self::ContactsRequest { .. } | Self::Contacts { .. } => hub("continuity.contacts"),
            Self::FsList { .. }
            | Self::FsListing { .. }
            | Self::FsGet { .. }
            | Self::FsDelete { .. }
            | Self::FsResult { .. } => hub("continuity.filesystem"),
            Self::SystemRequest
            | Self::SystemState { .. }
            | Self::SystemVolume { .. }
            | Self::SystemLock => hub("continuity.system"),
            Self::Connectivity { .. } => hub("continuity.connectivity"),
            Self::BalancesRequest | Self::Balances { .. } => {
                Scope::new("nb.capital", "balances.read")
            }
            Self::AgendaRequest | Self::Agenda { .. } => hub("agenda.sync"),
        }
    }

    /// Comprueba límites de tamaño, formato y rango antes de actuar o de enviar.
    ///
    /// # Errors
    ///
    /// [`Error::Invalido`] si algún campo excede sus límites o no tiene el formato esperado.
    pub fn validar(&self) -> Result<()> {
        let ok = match self {
            Self::Hello {
                dispositivo,
                tipo,
                so,
                modulos,
                ..
            } => {
                corto(dispositivo)
                    && corto(tipo)
                    && corto(so)
                    && modulos.len() <= 32
                    && modulos.iter().all(|m| corto(m))
            }
            Self::Clipboard { text } | Self::Text { text } | Self::Dictation { text, .. } => {
                text.len() <= TEXTO_MAX
            }
            Self::Link { url } => url_valida(url),
            Self::FileOffer {
                id,
                name,
                size,
                sha256,
                dest,
            } => {
                dest.as_deref().is_none_or(ruta_valida)
                    && id_valido(id)
                    && !name.is_empty()
                    && corto(name)
                    && *size <= crate::archivos::TAMANO_MAXIMO
                    && sha256.len() == 64
                    && sha256.bytes().all(|b| b.is_ascii_hexdigit())
            }
            Self::FileAccept { id } | Self::FileDone { id } => id_valido(id),
            Self::FileCancel { id, reason } => id_valido(id) && corto(reason),
            Self::FileChunk { id, data, .. } => {
                id_valido(id) && data.len() <= crate::archivos::BLOQUE * 4 / 3 + 4
            }
            Self::Notification {
                id,
                app,
                title,
                text,
                actions,
                ..
            } => {
                corto(id)
                    && corto(app)
                    && title.len() <= 1024
                    && text.len() <= 4096
                    && actions.len() <= 8
                    && actions.iter().all(|a| !a.is_empty() && corto(a))
            }
            Self::NotificationAction { id, action } => {
                corto(id) && !action.is_empty() && corto(action)
            }
            Self::NotificationReply { id, text } => {
                corto(id) && !text.trim().is_empty() && text.len() <= 4096
            }
            Self::Ping { text } => text.as_deref().is_none_or(corto),
            Self::Laser { x, y, .. } => (0.0..=1.0).contains(x) && (0.0..=1.0).contains(y),
            Self::SmsThreads { threads } => {
                threads.len() <= 50
                    && threads.iter().all(|h| {
                        corto(&h.id)
                            && h.address.len() <= 256
                            && h.name.as_deref().is_none_or(corto)
                            && h.snippet.len() <= 512
                    })
            }
            Self::SmsMessagesRequest { thread, limit, .. } => {
                corto(thread) && (1..=100).contains(limit)
            }
            Self::SmsMessages {
                thread, messages, ..
            } => corto(thread) && messages.len() <= 100 && messages.iter().all(sms_valido),
            Self::SmsReceived { thread, message } => corto(thread) && sms_valido(message),
            Self::SmsSend { id, address, body } => {
                id_valido(id)
                    && numero_valido(address)
                    && !body.trim().is_empty()
                    && body.len() <= 4096
            }
            Self::SmsResult { id, code, .. } => id_valido(id) && corto(code),
            Self::CallState { number, name, .. } => {
                number.as_deref().is_none_or(|n| n.len() <= 64 && corto(n))
                    && name.as_deref().is_none_or(corto)
            }
            Self::Contacts { contacts, .. } => {
                contacts.len() <= 200
                    && contacts.iter().all(|k| {
                        corto(&k.id)
                            && corto(&k.name)
                            && k.phones.len() <= 8
                            && k.phones.iter().all(|p| p.len() <= 64 && corto(p))
                    })
            }
            Self::FsList { path, .. } | Self::FsGet { path } | Self::FsDelete { path } => {
                ruta_valida(path)
            }
            Self::FsListing { path, entries, .. } => {
                ruta_valida(path)
                    && entries.len() <= 200
                    && entries.iter().all(|e| {
                        !e.name.is_empty()
                            && e.name.len() <= 255
                            && !e.name.contains('/')
                            && corto(&e.name)
                    })
            }
            Self::FsResult { op, path, code, .. } => corto(op) && ruta_valida(path) && corto(code),
            Self::SystemState { volume, .. } => volume.is_none_or(|v| v <= 100),
            Self::SystemVolume { volume, step, mute } => {
                volume.is_none_or(|v| v <= 100)
                    && step.is_none_or(|s| (-100..=100).contains(&s))
                    && (volume.is_some() || step.is_some() || mute.is_some())
            }
            Self::Connectivity {
                network,
                tech,
                signal,
            } => {
                matches!(network.as_str(), "wifi" | "mobile" | "ethernet" | "none")
                    && tech.as_deref().is_none_or(|t| t.len() <= 16 && corto(t))
                    && signal.is_none_or(|s| s <= 4)
            }
            Self::SmsThreadsRequest
            | Self::ContactsRequest { .. }
            | Self::SystemRequest
            | Self::SystemLock => true,
            Self::NotificationRemoved { id } | Self::NotificationDismiss { id } => corto(id),
            Self::MediaState {
                player,
                title,
                artist,
                volume,
                ..
            } => {
                corto(player)
                    && title.len() <= 512
                    && artist.len() <= 512
                    && volume.is_none_or(|v| v <= 100)
            }
            Self::MediaControl { action } => match action {
                AccionMedios::Volumen { porcentaje } => *porcentaje <= 100,
                _ => true,
            },
            Self::Pointer { dx, dy } => finito(*dx, 4000.0) && finito(*dy, 4000.0),
            Self::Scroll { dx, dy } => finito(*dx, 200.0) && finito(*dy, 200.0),
            Self::Click { count, .. } => (1..=3).contains(count),
            Self::Key { modifiers, .. } => modifiers.len() <= 4,
            Self::Battery { level, .. } => *level <= 100,
            Self::CommandList { commands } => {
                commands.len() <= 64
                    && commands
                        .iter()
                        .all(|c| id_valido(&c.id) && corto(&c.nombre))
            }
            Self::CommandRun { id } | Self::CommandResult { id, .. } => id_valido(id),
            Self::AppDictation { app, text } => {
                APPS_DICTADO.contains(&app.as_str())
                    && !text.trim().is_empty()
                    && text.len() <= 4096
            }
            Self::Balances { datos, .. } => {
                (datos.is_null() || datos.is_object())
                    && serde_json::to_vec(datos).is_ok_and(|b| b.len() <= SALDOS_MAX)
            }
            Self::Agenda { eventos } => {
                eventos.as_array().is_some_and(|l| {
                    l.len() <= AGENDA_EVENTOS_MAX && l.iter().all(|e| e.is_object())
                }) && serde_json::to_vec(eventos).is_ok_and(|b| b.len() <= AGENDA_MAX)
            }
            Self::AgendaRequest
            | Self::BalancesRequest
            | Self::MediaRequest
            | Self::Button { .. }
            | Self::Find { .. }
            | Self::CommandListRequest => true,
        };
        if ok { Ok(()) } else { Err(Error::Invalido) }
    }

    /// Interpreta un cuerpo recibido y exige que haya llegado por su ámbito.
    ///
    /// # Errors
    ///
    /// [`Error::Invalido`] si el JSON no es un mensaje válido; [`Error::Ambito`] si el ámbito
    /// no corresponde al tipo de mensaje.
    pub fn desde(ambito: &Scope, cuerpo: &serde_json::Value) -> Result<Self> {
        let m: Self = serde_json::from_value(cuerpo.clone()).map_err(|_| Error::Invalido)?;
        if &m.ambito() != ambito {
            return Err(Error::Ambito);
        }
        m.validar()?;
        Ok(m)
    }

    /// Serializa el mensaje validado como cuerpo de `Wire::Data`.
    ///
    /// # Errors
    ///
    /// [`Error::Invalido`] si no supera [`Mensaje::validar`].
    pub fn cuerpo(&self) -> Result<serde_json::Value> {
        self.validar()?;
        serde_json::to_value(self).map_err(|_| Error::Invalido)
    }
}

/// Solo se abren enlaces web: `http`/`https`, sin espacios ni caracteres de control.
pub fn url_valida(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    url.len() <= 2048
        && (lower.starts_with("https://") || lower.starts_with("http://"))
        && url.len() > lower.find("://").unwrap_or(0) + 3
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}
