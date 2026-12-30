//! Dominio de confianza y transporte Mesh. No importa nb-identity ni nb-distribution.
mod crypto;
mod directory;
mod discovery;
mod network;
mod storage;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use crypto::Identity;
use nb_protocol::mesh::{
    Inbound, MAX_BODY_BYTES, MeshCommand, MeshReply, MeshStatus, Peer, Pending, Scope,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use storage::Store;
use tokio::{
    net::TcpListener,
    sync::{Semaphore, mpsc, watch},
    task::JoinHandle,
};
/// Puerto TCP fijo del nodo NB Mesh en el escritorio.
///
/// Un puerto conocido permite autorizarlo una vez en el cortafuegos del equipo,
/// como el 47820 de NB SelfCare. Si está ocupado, el nodo usa uno libre.
pub const PREFERRED_PORT: u16 = 47830;

#[derive(Debug, thiserror::Error)]
/// Fallos de identidad, invitación, permisos, persistencia o transporte Mesh.
pub enum Error {
    #[error("MESH_STORAGE_FAILED")]
    Storage,
    #[error("MESH_STATE_INVALID")]
    InvalidState,
    #[error("MESH_STATE_UNSAFE")]
    UnsafeState,
    #[error("MESH_BUSY")]
    Busy,
    #[error("MESH_KEYSTORE_UNAVAILABLE")]
    SecretStore,
    #[error("MESH_IDENTITY_CHANGED")]
    IdentityChanged,
    #[error("MESH_CRYPTO_FAILED")]
    Crypto,
    #[error("MESH_INVALID_INPUT")]
    InvalidInput,
    #[error("MESH_NOT_ACTIVE")]
    NotActive,
    #[error("MESH_NETWORK_FAILED")]
    Network,
    #[error("MESH_LIMIT")]
    Limit,
    #[error("MESH_INVITATION_INVALID")]
    InvitationInvalid,
    #[error("MESH_INVITATION_EXPIRED")]
    Expired,
    #[error("MESH_REJECTED")]
    Rejected,
    #[error("MESH_UNTRUSTED")]
    Untrusted,
    #[error("MESH_REVOKED")]
    Revoked,
    #[error("MESH_ALREADY_CONNECTED")]
    AlreadyConnected,
    #[error("MESH_SCOPE_UNAVAILABLE")]
    ScopeUnavailable,
}
/// Resultado del dominio Mesh sin secretos ni datos de aplicaciones propietarias.
pub type Result<T> = std::result::Result<T, Error>;
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn random_hex(n: usize) -> Result<String> {
    let mut bytes = zeroize::Zeroizing::new(vec![0; n]);
    getrandom::fill(&mut bytes).map_err(|_| Error::Crypto)?;
    Ok(hex(&bytes))
}
/// Comprueba la representación hexadecimal de una huella de clave pública.
pub fn fingerprint_valid(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|t| t.as_secs())
        .unwrap_or(0)
}
fn label_valid(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 80 && !s.chars().any(char::is_control)
}
fn local_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
    }
}
fn ipv4_ruta_predeterminada() -> Option<IpAddr> {
    let socket = std::net::UdpSocket::bind((std::net::Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // connect() en UDP elige la ruta en el kernel. No se envían datagramas.
    socket
        .connect((std::net::Ipv4Addr::new(192, 0, 2, 1), 9))
        .ok()?;
    Some(socket.local_addr().ok()?.ip())
}

fn priorizar_interfaz(ips: &mut [IpAddr], preferida: Option<IpAddr>) {
    ips.sort_by_key(|ip| (Some(*ip) != preferida, ip.is_loopback(), *ip));
}

/// Enumera IPv4 locales y prioriza la interfaz que el sistema usa por defecto.
/// El panel pregunta cada segundo: la lista se reutiliza durante 10 s en lugar de
/// abrir un socket y recorrer las interfaces en cada consulta.
pub fn interfaces() -> Vec<String> {
    static CACHE: std::sync::Mutex<Option<(Instant, Vec<String>)>> = std::sync::Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((cuando, lista)) = cache.as_ref()
        && cuando.elapsed() < Duration::from_secs(10)
    {
        return lista.clone();
    }
    let lista = enumerar_interfaces();
    *cache = Some((Instant::now(), lista.clone()));
    lista
}
fn enumerar_interfaces() -> Vec<String> {
    let mut ips = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .map(|i| i.ip())
        .filter(|ip| local_ip(*ip) && ip.is_ipv4())
        .collect::<Vec<_>>();
    ips.retain(|ip| !ip.is_loopback());
    priorizar_interfaz(&mut ips, ipv4_ruta_predeterminada());
    ips.dedup();
    ips.truncate(15);
    ips.push(IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));
    ips.into_iter().map(|ip| ip.to_string()).collect()
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Invitation {
    version: u8,
    id: String,
    code: String,
    fingerprint: String,
    address: String,
    expires_at: u64,
}
impl Invitation {
    fn encode(&self) -> Result<String> {
        Ok(format!(
            "nbmesh:v1:{}",
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(self).map_err(|_| Error::InvalidInput)?)
        ))
    }
    fn decode(uri: &str) -> Result<Self> {
        if uri.len() > 2048 {
            return Err(Error::InvalidInput);
        }
        let raw = URL_SAFE_NO_PAD
            .decode(uri.strip_prefix("nbmesh:v1:").ok_or(Error::InvalidInput)?)
            .map_err(|_| Error::InvalidInput)?;
        let invite: Self = serde_json::from_slice(&raw).map_err(|_| Error::InvalidInput)?;
        let addr: SocketAddr = invite.address.parse().map_err(|_| Error::InvalidInput)?;
        if invite.version != 1
            || invite.id.len() != 32
            || invite.code.len() != 32
            || !fingerprint_valid(&invite.fingerprint)
            || !local_ip(addr.ip())
            || addr.port() == 0
        {
            return Err(Error::InvalidInput);
        }
        if invite.expires_at <= now() || invite.expires_at > now() + 120 {
            return Err(Error::Expired);
        }
        Ok(invite)
    }
}
struct ActiveInvitation {
    id: String,
    digest: [u8; 32],
    deadline: Instant,
    expires_at: u64,
    attempts: u8,
}
struct Pairing {
    public: Pending,
    deadline: Instant,
    decision: Option<Vec<Scope>>,
    rejected: bool,
    committed: bool,
    previous: Option<Peer>,
}
struct Data {
    store: Store,
    invitation: Option<ActiveInvitation>,
    pending: BTreeMap<String, Pairing>,
    sessions: BTreeMap<String, watch::Sender<bool>>,
    outbox: BTreeMap<String, mpsc::Sender<network::Outgoing>>,
    inbox: VecDeque<Inbound>,
    revision: u64,
    notice: Option<String>,
}
/// Mensajes recibidos que se conservan hasta que el escritorio los retira.
const INBOX_LIMIT: usize = 1024;
struct Inner {
    identity: Arc<Identity>,
    address: SocketAddr,
    label: String,
    ephemeral: bool,
    data: Mutex<Data>,
    stop: watch::Sender<bool>,
    slots: Arc<Semaphore>,
}
impl Inner {
    fn with<T>(&self, f: impl FnOnce(&mut Data) -> Result<T>) -> Result<T> {
        {
            let mut data = self.data.lock().map_err(|_| Error::Storage)?;
            f(&mut data)
        }
    }
    fn notice(&self, code: String) {
        let _ = self.with(|data| {
            data.notice = Some(code);
            data.revision += 1;
            Ok(())
        });
    }
    fn pending_decision(&self, id: &str) -> Result<Option<Vec<Scope>>> {
        self.with(|d| {
            let p = d.pending.get(id).ok_or(Error::Expired)?;
            if p.deadline <= Instant::now() || p.public.expires_at <= now() {
                return Err(Error::Expired);
            }
            if p.rejected {
                return Err(Error::Rejected);
            }
            Ok(p.decision.clone())
        })
    }
    fn add_pending(
        &self,
        id: String,
        peer_id: String,
        label: String,
        code: String,
        expires: u64,
    ) -> Result<()> {
        self.with(|d| {
            if d.pending.len() >= 8 {
                return Err(Error::Limit);
            }
            if d.store
                .record
                .peers
                .iter()
                .any(|p| p.id == peer_id && p.revoked)
            {
                return Err(Error::Revoked);
            }
            let previous = d
                .store
                .record
                .peers
                .iter()
                .find(|p| p.id == peer_id)
                .cloned();
            d.pending.insert(
                id.clone(),
                Pairing {
                    public: Pending {
                        id,
                        peer_id,
                        label,
                        code,
                        expires_at: expires,
                        approved: false,
                    },
                    deadline: Instant::now()
                        + Duration::from_secs(expires.saturating_sub(now()).min(120)),
                    decision: None,
                    rejected: false,
                    committed: false,
                    previous,
                },
            );
            d.revision += 1;
            d.notice = None;
            Ok(())
        })
    }
    fn remove_pending(&self, id: &str) {
        let _ = self.with(|d| {
            d.pending.remove(id);
            d.revision += 1;
            Ok(())
        });
    }
    fn trusted(&self, id: &str) -> Result<Peer> {
        self.with(|d| {
            let p = d
                .store
                .record
                .peers
                .iter()
                .find(|p| p.id == id)
                .ok_or(Error::Untrusted)?;
            if p.revoked {
                return Err(Error::Revoked);
            }
            Ok(p.clone())
        })
    }
    fn authorize(
        &self,
        pairing_id: &str,
        id: &str,
        label: String,
        address: SocketAddr,
        scopes: Vec<Scope>,
    ) -> Result<()> {
        self.with(|d| {
            let pending = d.pending.get(pairing_id).ok_or(Error::Expired)?;
            let approved = pending.decision.as_ref().ok_or(Error::Rejected)?;
            if pending.rejected
                || pending.public.peer_id != id
                || pending.deadline <= Instant::now()
                || pending.public.expires_at <= now()
                || scopes.iter().any(|s| !approved.contains(s))
            {
                return Err(Error::Rejected);
            }
            d.store.upsert(Peer {
                id: id.into(),
                label,
                address: address.to_string(),
                scopes,
                revoked: false,
                online: false,
                last_activity: None,
                error: None,
            })?;
            if let Some(p) = d.pending.get_mut(pairing_id) {
                p.committed = true;
            }
            d.revision += 1;
            Ok(())
        })
    }
    fn online(&self, id: &str, pairing_id: Option<&str>) -> Result<watch::Receiver<bool>> {
        self.with(|d| {
            if let Some(pairing_id) = pairing_id {
                let pending = d.pending.get(pairing_id).ok_or(Error::Expired)?;
                if pending.rejected
                    || pending.public.peer_id != id
                    || !pending.committed
                    || pending.decision.is_none()
                    || pending.deadline <= Instant::now()
                    || pending.public.expires_at <= now()
                {
                    return Err(Error::Rejected);
                }
            }
            let peer = d
                .store
                .record
                .peers
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or(Error::Untrusted)?;
            if peer.revoked {
                return Err(Error::Revoked);
            }
            if peer.online {
                return Err(Error::AlreadyConnected);
            }
            if let Some(pairing_id) = pairing_id {
                d.pending.remove(pairing_id);
            }
            let (tx, rx) = watch::channel(false);
            d.sessions.insert(id.into(), tx);
            peer.online = true;
            peer.last_activity = Some(now());
            peer.error = None;
            d.revision += 1;
            d.notice = None;
            Ok(rx)
        })
    }
    fn activity(&self, id: &str) -> Result<()> {
        self.with(|d| {
            let peer = d
                .store
                .record
                .peers
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or(Error::Untrusted)?;
            if peer.revoked {
                return Err(Error::Revoked);
            }
            if peer
                .last_activity
                .is_some_and(|t| now().saturating_sub(t) > 30)
            {
                return Err(Error::Network);
            }
            peer.last_activity = Some(now());
            Ok(())
        })
    }
    fn deliver(&self, id: &str, scope: Scope, body: serde_json::Value) -> Result<()> {
        self.with(|d| {
            let peer = d
                .store
                .record
                .peers
                .iter()
                .find(|p| p.id == id)
                .ok_or(Error::Untrusted)?;
            if peer.revoked {
                return Err(Error::Revoked);
            }
            if !scope.known() || !peer.scopes.contains(&scope) {
                return Err(Error::ScopeUnavailable);
            }
            if d.inbox.len() >= INBOX_LIMIT {
                d.inbox.pop_front();
            }
            d.inbox.push_back(Inbound {
                peer_id: id.into(),
                scope,
                body,
                received_at: now(),
            });
            Ok(())
        })
    }
    fn register_outbox(&self, id: &str, tx: mpsc::Sender<network::Outgoing>) -> Result<()> {
        self.with(|d| {
            d.outbox.insert(id.into(), tx);
            Ok(())
        })
    }
    fn offline(&self, id: &str, error: Option<String>) {
        let _ = self.with(|d| {
            d.sessions.remove(id);
            d.outbox.remove(id);
            if let Some(p) = d.store.record.peers.iter_mut().find(|p| p.id == id) {
                p.online = false;
                p.error = error;
                d.revision += 1;
            }
            Ok(())
        });
    }
}
/// Bucle de reconexión: cada pocos segundos, los pares de confianza que no están
/// en línea y que el descubrimiento local vuelve a anunciar (quizá en otro puerto,
/// porque el teléfono abre uno efímero al volver) se intentan recuperar. Un par ya
/// conectado no es un error y no deja aviso.
async fn reconectar_solo(
    inner: Arc<Inner>,
    fuente: Arc<
        std::sync::Mutex<std::collections::BTreeMap<String, nb_protocol::mesh::Discovered>>,
    >,
) {
    let mut stop = inner.stop.subscribe();
    loop {
        tokio::select! {
            _ = stop.changed() => return,
            () = tokio::time::sleep(Duration::from_secs(8)) => {}
        }
        let Ok(caidos) = inner.with(|d| {
            Ok(d.store
                .record
                .peers
                .iter()
                .filter(|p| !p.online && !p.revoked)
                .cloned()
                .collect::<Vec<_>>())
        }) else {
            continue;
        };
        let anunciados: Vec<_> = fuente
            .lock()
            .map(|m| m.values().cloned().collect())
            .unwrap_or_default();
        for mut peer in caidos {
            let Some(visto) = anunciados.iter().find(|a| a.id == peer.id) else {
                continue;
            };
            peer.address.clone_from(&visto.address);
            let inner = inner.clone();
            tokio::spawn(async move {
                let _ = network::reconnect(inner, peer).await;
            });
        }
    }
}
/// Nodo residente con identidad propia, confianza persistente y sesiones TLS activas.
pub struct Node {
    inner: Arc<Inner>,
    tasks: Vec<JoinHandle<()>>,
    discovery: Option<discovery::Discovery>,
}
impl Drop for Node {
    fn drop(&mut self) {
        self.inner.stop.send_replace(true);
        for task in &self.tasks {
            task.abort();
        }
    }
}
impl Node {
    async fn start(
        root: &Path,
        ip: String,
        port: u16,
        label: String,
        discover: bool,
        ephemeral: bool,
        memory_identity: Option<Arc<Identity>>,
    ) -> Result<Self> {
        if !label_valid(&label) || !interfaces().contains(&ip) {
            return Err(Error::InvalidInput);
        }
        let root = root.to_owned();
        let (mut store, identity) = tokio::task::spawn_blocking(move || {
            let mut store = Store::open(&root)?;
            let identity = if ephemeral {
                if let Some(identity) = memory_identity {
                    identity
                } else {
                    Arc::new(Identity::new(store.load_key(true)?)?)
                }
            } else {
                Arc::new(Identity::new(store.load_key(false)?)?)
            };
            store.anchor(&identity.fingerprint, ephemeral)?;
            Ok::<_, Error>((store, identity))
        })
        .await
        .map_err(|_| Error::Storage)??;
        for peer in &mut store.record.peers {
            peer.online = false;
            peer.error = None;
        }
        let ip: std::net::IpAddr = ip.parse().map_err(|_| Error::InvalidInput)?;
        let listener = match TcpListener::bind(SocketAddr::new(ip, port)).await {
            Ok(listener) => listener,
            // El puerto fijo es el que se documenta para el cortafuegos; si otro
            // programa lo ocupa, el nodo arranca igual en uno libre.
            Err(error)
                if port == PREFERRED_PORT && error.kind() == std::io::ErrorKind::AddrInUse =>
            {
                TcpListener::bind(SocketAddr::new(ip, 0))
                    .await
                    .map_err(|_| Error::Network)?
            }
            Err(_) => return Err(Error::Network),
        };
        let address = listener.local_addr().map_err(|_| Error::Network)?;
        let (stop, _) = watch::channel(false);
        let inner = Arc::new(Inner {
            identity,
            address,
            label,
            ephemeral,
            data: Mutex::new(Data {
                store,
                invitation: None,
                pending: BTreeMap::new(),
                sessions: BTreeMap::new(),
                outbox: BTreeMap::new(),
                inbox: VecDeque::new(),
                revision: 0,
                notice: None,
            }),
            stop,
            slots: Arc::new(Semaphore::new(16)),
        });
        let discovery = if discover {
            discovery::Discovery::start(&inner.identity.fingerprint, &inner.label, address).ok()
        } else {
            None
        };
        let worker = inner.clone();
        let task = tokio::spawn(async move {
            network::listen(worker, listener).await;
        });
        let mut tasks = vec![task];
        if let Some(fuente) = discovery.as_ref().map(discovery::Discovery::fuente) {
            tasks.push(tokio::spawn(reconectar_solo(inner.clone(), fuente)));
        }
        Ok(Self {
            inner,
            tasks,
            discovery,
        })
    }
    async fn stop(mut self) {
        self.inner.stop.send_replace(true);
        let listener = if self.tasks.is_empty() {
            None
        } else {
            Some(self.tasks.remove(0))
        };
        for task in &self.tasks {
            task.abort();
        }
        for task in self.tasks.drain(..) {
            let _ = task.await;
        }
        if let Some(mut task) = listener
            && tokio::time::timeout(Duration::from_secs(2), &mut task)
                .await
                .is_err()
        {
            task.abort();
            let _ = task.await;
        }
        if let Some(discovery) = self.discovery.take() {
            discovery.stop().await;
        }
        let _ = self.inner.with(|d| {
            for peer in &mut d.store.record.peers {
                peer.online = false;
            }
            d.store.save()
        });
    }
    fn status(&self) -> Result<MeshStatus> {
        let mut status = self.inner.with(|d| {
            d.pending
                .retain(|_, p| p.deadline > Instant::now() && p.public.expires_at > now());
            if d.invitation
                .as_ref()
                .is_some_and(|i| i.deadline <= Instant::now() || i.expires_at <= now())
            {
                d.invitation = None;
            }
            Ok(MeshStatus {
                active: true,
                identity: Some(self.inner.identity.fingerprint.clone()),
                ephemeral: self.inner.ephemeral,
                listen_address: Some(self.inner.address.to_string()),
                interfaces: interfaces(),
                discovery_active: false,
                discovered: vec![],
                peers: d.store.record.peers.clone(),
                pending: d
                    .pending
                    .values()
                    .filter(|p| !p.rejected)
                    .map(|p| p.public.clone())
                    .collect(),
                invitation_expires_at: d.invitation.as_ref().map(|i| i.expires_at),
                revision: d.revision,
                notice: d.notice.clone(),
            })
        })?;
        if let Some(discovery) = &self.discovery {
            status.discovery_active = discovery.active();
            status.discovered = discovery.peers();
        }
        Ok(status)
    }
    fn invitation(&self, ttl: u16) -> Result<MeshReply> {
        if !(1..=120).contains(&ttl) {
            return Err(Error::InvalidInput);
        }
        let invite = Invitation {
            version: 1,
            id: random_hex(16)?,
            code: random_hex(16)?,
            fingerprint: self.inner.identity.fingerprint.clone(),
            address: self.inner.address.to_string(),
            expires_at: now() + u64::from(ttl),
        };
        self.inner.with(|d| {
            d.invitation = Some(ActiveInvitation {
                id: invite.id.clone(),
                digest: Sha256::digest(invite.code.as_bytes()).into(),
                deadline: Instant::now() + Duration::from_secs(u64::from(ttl)),
                expires_at: invite.expires_at,
                attempts: 0,
            });
            Ok(())
        })?;
        let uri = invite.encode()?;
        let qr = qrcode::QrCode::new(uri.as_bytes()).map_err(|_| Error::InvalidInput)?;
        let width = qr.width();
        let mut path = String::new();
        for y in 0..width {
            for x in 0..width {
                if qr[(x, y)] == qrcode::Color::Dark {
                    path.push_str(&format!("M{} {}h1v1h-1z", x + 4, y + 4));
                }
            }
        }
        let qr_svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {0} {0}\" shape-rendering=\"crispEdges\"><rect width=\"100%\" height=\"100%\" fill=\"#fff\"/><path fill=\"#000\" d=\"{path}\"/></svg>",
            width + 8
        );
        Ok(MeshReply::Invitation {
            id: invite.id,
            uri,
            qr_svg,
            expires_at: invite.expires_at,
        })
    }
    fn confirm(&self, id: &str, code: &str, accept: bool, scopes: Vec<Scope>) -> Result<()> {
        if !Scope::list_valid(&scopes) {
            return Err(Error::ScopeUnavailable);
        }
        self.inner.with(|d| {
            let p = d.pending.get_mut(id).ok_or(Error::Expired)?;
            if p.deadline <= Instant::now() || p.public.expires_at <= now() {
                return Err(Error::Expired);
            }
            if p.rejected {
                return Err(Error::Rejected);
            }
            if !accept {
                if p.committed {
                    let peer_id = p.public.peer_id.clone();
                    let old = d.store.record.clone();
                    if !d
                        .store
                        .record
                        .peers
                        .iter()
                        .any(|peer| peer.id == peer_id && peer.revoked)
                    {
                        d.store.record.peers.retain(|peer| peer.id != peer_id);
                        if let Some(previous) = p.previous.clone() {
                            d.store.record.peers.push(previous);
                        }
                        if let Err(error) = d.store.save() {
                            d.store.record = old;
                            return Err(error);
                        }
                    }
                }
                p.rejected = true;
                p.decision = None;
                p.public.approved = false;
                d.revision += 1;
                return Ok(());
            }
            if p.decision.is_some() {
                return Err(Error::Rejected);
            }
            if accept && code != p.public.code {
                p.rejected = true;
                return Err(Error::Rejected);
            }
            p.rejected = !accept;
            p.public.approved = accept;
            p.decision = accept.then_some(scopes);
            d.revision += 1;
            Ok(())
        })
    }
    fn join(&mut self, uri: &str) -> Result<()> {
        let invitation = Invitation::decode(uri)?;
        if invitation.fingerprint == self.inner.identity.fingerprint {
            return Err(Error::InvalidInput);
        }
        if self
            .inner
            .trusted(&invitation.fingerprint)
            .is_ok_and(|p| p.online)
        {
            return Err(Error::AlreadyConnected);
        }
        self.tasks.retain(|task| !task.is_finished());
        if self.tasks.len() >= 17 {
            return Err(Error::Limit);
        }
        let inner = self.inner.clone();
        self.tasks.push(tokio::spawn(async move {
            if let Err(error) = network::join(inner.clone(), invitation).await {
                inner.notice(error.to_string());
            }
        }));
        Ok(())
    }
    fn reconnect(&mut self, id: &str, address: Option<String>) -> Result<()> {
        let mut peer = self.inner.trusted(id)?;
        if let Some(address) = address.filter(|s| !s.is_empty()) {
            let parsed: SocketAddr = address.parse().map_err(|_| Error::InvalidInput)?;
            if !local_ip(parsed.ip()) || parsed.port() == 0 {
                return Err(Error::InvalidInput);
            }
            peer.address = address;
        } else if let Some(found) = self
            .discovery
            .as_ref()
            .and_then(|d| d.peers().into_iter().find(|p| p.id == id))
        {
            peer.address = found.address;
        }
        if peer.online {
            // Otro intento (o el bucle automático) ya lo conectó: no es un fallo.
            return Ok(());
        }
        self.tasks.retain(|task| !task.is_finished());
        if self.tasks.len() >= 17 {
            return Err(Error::Limit);
        }
        let inner = self.inner.clone();
        self.tasks.push(tokio::spawn(async move {
            if let Err(error) = network::reconnect(inner.clone(), peer.clone()).await {
                if matches!(error, Error::AlreadyConnected) {
                    return;
                }
                let _ = inner.with(|d| {
                    if let Some(p) = d
                        .store
                        .record
                        .peers
                        .iter_mut()
                        .find(|p| p.id == peer.id && !p.online)
                    {
                        p.error = Some(error.to_string());
                    }
                    Ok(())
                });
                inner.notice(error.to_string());
            }
        }));
        Ok(())
    }
    fn send(&self, id: &str, scope: Scope, body: serde_json::Value) -> Result<()> {
        if !scope.known() {
            return Err(Error::ScopeUnavailable);
        }
        let size = serde_json::to_vec(&body)
            .map_err(|_| Error::InvalidInput)?
            .len();
        if size > MAX_BODY_BYTES {
            return Err(Error::Limit);
        }
        let tx = self.inner.with(|d| {
            let peer = d
                .store
                .record
                .peers
                .iter()
                .find(|p| p.id == id)
                .ok_or(Error::Untrusted)?;
            if peer.revoked {
                return Err(Error::Revoked);
            }
            if !peer.scopes.contains(&scope) {
                return Err(Error::ScopeUnavailable);
            }
            d.outbox.get(id).cloned().ok_or(Error::NotActive)
        })?;
        tx.try_send(network::Outgoing::Data { scope, body })
            .map_err(|_| Error::Busy)
    }
    fn receive(&self, scopes: Option<&[Scope]>, max: u16) -> Result<Vec<Inbound>> {
        self.inner.with(|d| {
            let mut out = Vec::new();
            let mut rest = VecDeque::with_capacity(d.inbox.len());
            while let Some(m) = d.inbox.pop_front() {
                if out.len() < usize::from(max.min(256))
                    && scopes.is_none_or(|s| s.contains(&m.scope))
                {
                    out.push(m);
                } else {
                    rest.push_back(m);
                }
            }
            d.inbox = rest;
            Ok(out)
        })
    }
    fn restrict(&self, id: &str, scopes: Vec<Scope>) -> Result<()> {
        if !Scope::list_valid(&scopes) {
            return Err(Error::ScopeUnavailable);
        }
        self.inner.with(|d| {
            let old = d.store.record.clone();
            let peer = d
                .store
                .record
                .peers
                .iter_mut()
                .find(|p| p.id == id && !p.revoked)
                .ok_or(Error::Untrusted)?;
            // Solo se puede reducir: ampliar exige un emparejamiento nuevo con consentimiento.
            if scopes.iter().any(|s| !peer.scopes.contains(s)) {
                return Err(Error::ScopeUnavailable);
            }
            peer.scopes = scopes;
            if let Err(error) = d.store.save() {
                d.store.record = old;
                return Err(error);
            }
            d.revision += 1;
            Ok(())
        })
    }
    fn revoke(&self, id: &str) -> Result<()> {
        self.inner.with(|d| {
            let old = d.store.record.clone();
            let peer = d
                .store
                .record
                .peers
                .iter_mut()
                .find(|p| p.id == id)
                .ok_or(Error::Untrusted)?;
            peer.revoked = true;
            peer.online = false;
            peer.scopes.clear();
            if let Err(error) = d.store.save() {
                d.store.record = old;
                return Err(error);
            }
            if let Some(tx) = d.sessions.remove(id) {
                tx.send_replace(true);
            }
            d.outbox.remove(id);
            d.inbox.retain(|m| m.peer_id != id);
            for p in d.pending.values_mut().filter(|p| p.public.peer_id == id) {
                p.rejected = true;
            }
            d.revision += 1;
            Ok(())
        })
    }
}
#[derive(Default)]
/// Coordina activación explícita y ciclo de vida del nodo independiente del webview.
pub struct Manager {
    root: Option<PathBuf>,
    node: Option<Node>,
    memory_identity: Option<Arc<Identity>>,
}
impl Manager {
    /// Fija el perfil privado de Mesh sin iniciar la escucha de red.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn configure(&mut self, root: PathBuf) -> Result<()> {
        if self.node.is_some() {
            return Err(Error::Busy);
        }
        if self.root.as_ref() != Some(&root) {
            self.memory_identity = None;
        }
        self.root = Some(root);
        Ok(())
    }
    /// Produce una instantánea real de descubrimiento, permisos y sesiones.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn status(&self) -> Result<MeshStatus> {
        if let Some(node) = &self.node {
            return node.status();
        }
        let (identity, peers) = if let Some(root) = self.root.as_ref().filter(|p| p.exists()) {
            let mut store = Store::open(root)?;
            for p in &mut store.record.peers {
                p.online = false;
            }
            (store.record.fingerprint, store.record.peers)
        } else {
            (None, vec![])
        };
        Ok(MeshStatus {
            active: false,
            identity: identity
                .or_else(|| self.memory_identity.as_ref().map(|i| i.fingerprint.clone())),
            ephemeral: self.memory_identity.is_some(),
            listen_address: None,
            interfaces: interfaces(),
            discovery_active: false,
            discovered: vec![],
            peers,
            pending: vec![],
            invitation_expires_at: None,
            revision: 0,
            notice: None,
        })
    }
    /// Detiene escucha y tareas, cierra sesiones y conserva la confianza pública.
    pub async fn stop(&mut self) {
        if let Some(node) = self.node.take() {
            node.stop().await;
        }
    }
    /// Ejecuta control Mesh y devuelve errores estables sin filtrar claves ni invitaciones.
    pub async fn command(&mut self, command: MeshCommand) -> MeshReply {
        match self.execute(command).await {
            Ok(reply) => reply,
            Err(error) => MeshReply::Error {
                code: error.to_string(),
            },
        }
    }
    async fn execute(&mut self, command: MeshCommand) -> Result<MeshReply> {
        match command {
            MeshCommand::Status => return Ok(MeshReply::Status(self.status()?)),
            MeshCommand::Start {
                listen_ip,
                port,
                label,
                discovery,
                ephemeral,
            } => {
                if self.node.is_some() {
                    return Err(Error::Busy);
                }
                let root = self.root.as_ref().ok_or(Error::InvalidState)?;
                self.node = Some(
                    Node::start(
                        root,
                        listen_ip,
                        port,
                        label,
                        discovery,
                        ephemeral,
                        self.memory_identity.clone(),
                    )
                    .await?,
                );
                self.memory_identity = if ephemeral {
                    self.node.as_ref().map(|n| n.inner.identity.clone())
                } else {
                    None
                };
                return Ok(MeshReply::Status(self.status()?));
            }
            MeshCommand::Stop => {
                self.stop().await;
                return Ok(MeshReply::Ack);
            }
            _ => {}
        }
        let node = self.node.as_mut().ok_or(Error::NotActive)?;
        node.inner.with(|d| {
            if d.notice.take().is_some() {
                d.revision += 1;
            }
            Ok(())
        })?;
        match command {
            MeshCommand::CreateInvitation { ttl_seconds } => return node.invitation(ttl_seconds),
            MeshCommand::CancelInvitation => node.inner.with(|d| {
                d.invitation = None;
                Ok(())
            })?,
            MeshCommand::Join { uri } => node.join(&uri)?,
            MeshCommand::Confirm {
                pair_id,
                code,
                accept,
                scopes,
            } => {
                if let Err(error) = node.confirm(&pair_id, &code, accept, scopes) {
                    if matches!(error, Error::Storage | Error::UnsafeState) {
                        self.stop().await;
                    }
                    return Err(error);
                }
            }
            MeshCommand::Reconnect { peer_id, address } => node.reconnect(&peer_id, address)?,
            MeshCommand::Send {
                peer_id,
                scope,
                body,
            } => node.send(&peer_id, scope, body)?,
            MeshCommand::Receive { scopes, max } => {
                return Ok(MeshReply::Inbox {
                    messages: node.receive(scopes.as_deref(), max)?,
                });
            }
            MeshCommand::Restrict { peer_id, scopes } => node.restrict(&peer_id, scopes)?,
            MeshCommand::Revoke { peer_id } => {
                if let Err(error) = node.revoke(&peer_id) {
                    if matches!(error, Error::Storage | Error::UnsafeState) {
                        self.stop().await;
                    }
                    return Err(error);
                }
            }
            _ => unreachable!("handled before node access"),
        }
        Ok(MeshReply::Ack)
    }
    /// Envía un mensaje de aplicación a un par en línea con el ámbito concedido.
    ///
    /// # Errors
    ///
    /// Falla si el nodo no está activo, el par no está en línea o no tiene el ámbito, o el cuerpo excede el límite.
    pub fn send(&self, peer_id: &str, scope: Scope, body: serde_json::Value) -> Result<()> {
        self.node
            .as_ref()
            .ok_or(Error::NotActive)?
            .send(peer_id, scope, body)
    }
    /// Retira mensajes recibidos, opcionalmente filtrados por ámbito.
    ///
    /// # Errors
    ///
    /// Falla si el nodo no está activo.
    pub fn receive(&self, scopes: Option<&[Scope]>, max: u16) -> Result<Vec<Inbound>> {
        self.node
            .as_ref()
            .ok_or(Error::NotActive)?
            .receive(scopes, max)
    }
    /// Entrega presencia solo para una identidad vinculada y autorizada.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn presence(&self, id: &str) -> Result<Peer> {
        let p = self
            .status()?
            .peers
            .into_iter()
            .find(|p| p.id == id)
            .ok_or(Error::Untrusted)?;
        if p.revoked {
            return Err(Error::Revoked);
        }
        if !p.scopes.contains(&Scope::presence()) {
            return Err(Error::ScopeUnavailable);
        }
        Ok(p)
    }
}
#[cfg(debug_assertions)]
pub use storage::cleanup_test_identity;

#[cfg(test)]
mod tests;
