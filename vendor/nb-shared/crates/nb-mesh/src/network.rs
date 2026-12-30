//! Identidad y transporte local autorizados; descubrir un nodo no le concede confianza.

use crate::{Error, Inner, Invitation, Result, label_valid, local_ip, now};
use nb_protocol::mesh::{Peer, Scope};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use subtle::ConstantTimeEq;
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::mpsc,
    task::JoinSet,
    time::{sleep, timeout},
};
use tokio_rustls::{TlsAcceptor, TlsConnector, TlsStream};
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", deny_unknown_fields)]
enum Wire {
    Join {
        version: u8,
        id: String,
        code: String,
        label: String,
        port: u16,
    },
    Resume {
        version: u8,
        port: u16,
    },
    Challenge {
        id: String,
        label: String,
    },
    Decision {
        scopes: Option<Vec<Scope>>,
    },
    Authorized {
        scopes: Vec<Scope>,
    },
    Ready,
    Ping {
        sequence: u64,
    },
    Pong {
        sequence: u64,
    },
    /// Mensaje de aplicación; solo se acepta tras `Ready` y con un ámbito concedido.
    Data {
        scope: Scope,
        body: serde_json::Value,
    },
    Error {
        code: String,
    },
}
/// Límite de un frame: cabe un cuerpo de aplicación de 48 KiB con su sobre.
const MAX_FRAME: usize = 64 * 1024;
/// Mensajes que el escritorio encola hacia una sesión abierta.
pub enum Outgoing {
    Data {
        scope: Scope,
        body: serde_json::Value,
    },
}
async fn send<S: AsyncWrite + Unpin>(stream: &mut S, message: &Wire) -> Result<()> {
    let bytes =
        zeroize::Zeroizing::new(serde_json::to_vec(message).map_err(|_| Error::InvalidInput)?);
    if bytes.len() > MAX_FRAME {
        return Err(Error::Limit);
    }
    timeout(Duration::from_secs(5), async {
        stream.write_u32(bytes.len() as u32).await?;
        stream.write_all(&bytes).await?;
        stream.flush().await
    })
    .await
    .map_err(|_| Error::Network)?
    .map_err(|_| Error::Network)
}
async fn receive<S: AsyncRead + Unpin>(stream: &mut S) -> Result<Wire> {
    timeout(Duration::from_secs(15), async {
        let size = stream.read_u32().await.map_err(|_| Error::Network)? as usize;
        if !(2..=MAX_FRAME).contains(&size) {
            return Err(Error::Limit);
        }
        let mut bytes = zeroize::Zeroizing::new(vec![0; size]);
        stream
            .read_exact(&mut bytes)
            .await
            .map_err(|_| Error::Network)?;
        let message: Wire = serde_json::from_slice(&bytes).map_err(|_| Error::InvalidInput)?;
        if let Wire::Error { code } = message {
            return Err(match code.as_str() {
                "MESH_REVOKED" => Error::Revoked,
                "MESH_INVITATION_EXPIRED" => Error::Expired,
                "MESH_INVITATION_INVALID" => Error::InvitationInvalid,
                "MESH_REJECTED" => Error::Rejected,
                "MESH_UNTRUSTED" => Error::Untrusted,
                "MESH_ALREADY_CONNECTED" => Error::AlreadyConnected,
                "MESH_SCOPE_UNAVAILABLE" => Error::ScopeUnavailable,
                _ => Error::Network,
            });
        }
        Ok(message)
    })
    .await
    .map_err(|_| Error::Network)?
}
fn remote_id(stream: &TlsStream<TcpStream>) -> Result<String> {
    if stream.get_ref().1.alpn_protocol() != Some(b"nb-mesh/1") {
        return Err(Error::Untrusted);
    }
    let cert = stream
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|c| c.first())
        .ok_or(Error::Untrusted)?;
    crate::crypto::certificate_id(cert).map_err(|_| Error::Untrusted)
}
fn code(stream: &TlsStream<TcpStream>, id: &str) -> Result<String> {
    let material = match stream {
        TlsStream::Client(s) => s.get_ref().1.export_keying_material(
            [0_u8; 32],
            b"EXPORTER-NB-Mesh-pairing-v1",
            Some(id.as_bytes()),
        ),
        TlsStream::Server(s) => s.get_ref().1.export_keying_material(
            [0_u8; 32],
            b"EXPORTER-NB-Mesh-pairing-v1",
            Some(id.as_bytes()),
        ),
    }
    .map_err(|_| Error::Crypto)?;
    Ok(format!(
        "{:06}",
        u32::from_be_bytes(material[..4].try_into().map_err(|_| Error::Crypto)?) % 1_000_000
    ))
}
fn scope_valid(scopes: &[Scope]) -> bool {
    Scope::list_valid(scopes)
}
fn intersection(a: &[Scope], b: &[Scope]) -> Vec<Scope> {
    a.iter().filter(|s| b.contains(s)).cloned().collect()
}
async fn connect(
    inner: &Inner,
    address: SocketAddr,
    expected: String,
) -> Result<TlsStream<TcpStream>> {
    if !local_ip(address.ip()) || address.port() == 0 {
        return Err(Error::InvalidInput);
    }
    let tcp = timeout(Duration::from_secs(5), TcpStream::connect(address))
        .await
        .map_err(|_| Error::Network)?
        .map_err(|_| Error::Network)?;
    tcp.set_nodelay(true).map_err(|_| Error::Network)?;
    let connector = TlsConnector::from(inner.identity.client(expected)?);
    let stream = timeout(
        Duration::from_secs(5),
        connector.connect(
            rustls::pki_types::ServerName::try_from("nb-mesh.local").map_err(|_| Error::Crypto)?,
            tcp,
        ),
    )
    .await
    .map_err(|_| Error::Network)?
    .map_err(|error| {
        match error
            .get_ref()
            .and_then(|source| source.downcast_ref::<rustls::Error>())
        {
            Some(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            )) => Error::IdentityChanged,
            Some(rustls::Error::InvalidCertificate(_)) => Error::Untrusted,
            _ => Error::Network,
        }
    })?;
    Ok(stream.into())
}
/// Atiende TLS local con límites de conexiones, intentos y tamaños de mensaje.
pub async fn listen(inner: Arc<Inner>, listener: TcpListener) {
    let Ok(config) = inner.identity.server() else {
        inner.notice(Error::Crypto.to_string());
        return;
    };
    let acceptor = TlsAcceptor::from(config);
    let mut tasks = JoinSet::new();
    let mut stop = inner.stop.subscribe();
    let mut rate = std::collections::BTreeMap::<std::net::IpAddr, (std::time::Instant, u16)>::new();
    let mut total = (std::time::Instant::now(), 0_u16);
    loop {
        tokio::select! {
            _=stop.changed()=>break,
            Some(_)=tasks.join_next(),if !tasks.is_empty()=>{},
            result=listener.accept()=>{
                let Ok((tcp,remote))=result else {break;};
                if !local_ip(remote.ip()){continue;}
                let now=std::time::Instant::now();
                rate.retain(|_,(at,_)|now.duration_since(*at)<Duration::from_secs(60));
                if now.duration_since(total.0)>=Duration::from_secs(60){total=(now,0);}
                if total.1>=64 || (rate.len()>=64&&!rate.contains_key(&remote.ip())){continue;}
                let entry=rate.entry(remote.ip()).or_insert((now,0));
                if entry.1>=20{continue;}entry.1+=1;total.1+=1;
                let Ok(permit)=inner.slots.clone().try_acquire_owned() else {continue;};
                let acceptor=acceptor.clone();let inner=inner.clone();
                tasks.spawn(async move{
                    let _permit=permit;
                    if let Ok(Ok(stream))=timeout(Duration::from_secs(5),acceptor.accept(tcp)).await{
                        let mut stream:TlsStream<TcpStream>=stream.into();
                        if let Err(error)=incoming(&inner,&mut stream,remote).await {let _=send(&mut stream,&Wire::Error{code:error.to_string()}).await;}
                    }
                });
            }
        }
    }
    tasks.abort_all();
    while tasks.join_next().await.is_some() {}
}
async fn incoming(
    inner: &Arc<Inner>,
    stream: &mut TlsStream<TcpStream>,
    remote: SocketAddr,
) -> Result<()> {
    let mut pairing = None;
    let peer_id = remote_id(stream)?;
    if peer_id == inner.identity.fingerprint {
        return Err(Error::Untrusted);
    }
    match receive(stream).await? {
        Wire::Join {
            version: 1,
            id,
            code: secret,
            label,
            port,
        } => {
            if !label_valid(&label) || port == 0 {
                return Err(Error::InvalidInput);
            }
            let expires = inner.with(|data| {
                if data
                    .store
                    .record
                    .peers
                    .iter()
                    .any(|p| p.id == peer_id && p.revoked)
                {
                    return Err(Error::Revoked);
                }
                if data
                    .store
                    .record
                    .peers
                    .iter()
                    .any(|p| p.id == peer_id && !p.revoked)
                {
                    return Err(Error::AlreadyConnected);
                }
                let invitation = data.invitation.as_mut().ok_or(Error::InvitationInvalid)?;
                if invitation.deadline <= std::time::Instant::now()
                    || invitation.expires_at <= now()
                {
                    data.invitation = None;
                    return Err(Error::Expired);
                }
                invitation.attempts += 1;
                let digest: [u8; 32] = Sha256::digest(secret.as_bytes()).into();
                if invitation.id != id || !bool::from(invitation.digest.ct_eq(&digest)) {
                    if invitation.attempts >= 5 {
                        data.invitation = None;
                    }
                    return Err(Error::InvitationInvalid);
                }
                let expires = invitation.expires_at;
                data.invitation = None;
                Ok(expires)
            })?;
            let pairing_id = crate::random_hex(16)?;
            inner.add_pending(
                pairing_id.clone(),
                peer_id.clone(),
                label.clone(),
                code(stream, &pairing_id)?,
                expires,
            )?;
            let result = pair_server(
                inner,
                stream,
                &pairing_id,
                &peer_id,
                label,
                SocketAddr::new(remote.ip(), port),
            )
            .await;
            if let Err(error) = &result {
                inner.remove_pending(&pairing_id);
                inner.notice(error.to_string());
            }
            result?;
            pairing = Some(pairing_id);
        }
        Wire::Resume { version: 1, port } if port > 0 => {
            let peer = inner.trusted(&peer_id)?;
            if peer.online {
                return Err(Error::AlreadyConnected);
            }
            inner.with(|data| {
                let peer = data
                    .store
                    .record
                    .peers
                    .iter_mut()
                    .find(|p| p.id == peer_id)
                    .ok_or(Error::Untrusted)?;
                peer.address = SocketAddr::new(remote.ip(), port).to_string();
                Ok(())
            })?;
            send(stream, &Wire::Ready).await?;
        }
        _ => return Err(Error::Untrusted),
    }
    let result = session(inner, stream, &peer_id, false, pairing.as_deref()).await;
    if let Some(id) = pairing {
        inner.remove_pending(&id);
    }
    result
}
async fn pair_server(
    inner: &Arc<Inner>,
    stream: &mut TlsStream<TcpStream>,
    id: &str,
    peer: &str,
    label: String,
    address: SocketAddr,
) -> Result<()> {
    send(
        stream,
        &Wire::Challenge {
            id: id.into(),
            label: inner.label.clone(),
        },
    )
    .await?;
    loop {
        let local = inner.pending_decision(id)?;
        send(
            stream,
            &Wire::Decision {
                scopes: local.clone(),
            },
        )
        .await?;
        let Wire::Decision { scopes: remote } = receive(stream).await? else {
            return Err(Error::InvalidInput);
        };
        if remote.as_ref().is_some_and(|s| !scope_valid(s)) {
            return Err(Error::ScopeUnavailable);
        }
        if let (Some(local), Some(remote)) = (local, remote) {
            let scopes = intersection(&local, &remote);
            inner.pending_decision(id)?.ok_or(Error::Rejected)?;
            inner.authorize(id, peer, label, address, scopes.clone())?;
            send(stream, &Wire::Authorized { scopes }).await?;
            if !matches!(receive(stream).await?, Wire::Ready) {
                return Err(Error::InvalidInput);
            }
            send(stream, &Wire::Ready).await?;
            return Ok(());
        }
        sleep(Duration::from_millis(250)).await;
    }
}
/// Consume una invitación temporal y exige aprobación bilateral de identidad y ámbitos.
///
/// # Errors
///
/// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
pub async fn join(inner: Arc<Inner>, invite: Invitation) -> Result<()> {
    let _permit = inner
        .slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| Error::Limit)?;
    let address: SocketAddr = invite.address.parse().map_err(|_| Error::InvalidInput)?;
    let mut stream = connect(&inner, address, invite.fingerprint.clone()).await?;
    let peer = remote_id(&stream)?;
    send(
        &mut stream,
        &Wire::Join {
            version: 1,
            id: invite.id,
            code: invite.code,
            label: inner.label.clone(),
            port: inner.address.port(),
        },
    )
    .await?;
    let Wire::Challenge { id, label } = receive(&mut stream).await? else {
        return Err(Error::InvalidInput);
    };
    if id.len() != 32 || !label_valid(&label) {
        return Err(Error::InvalidInput);
    }
    inner.add_pending(
        id.clone(),
        peer.clone(),
        label.clone(),
        code(&stream, &id)?,
        invite.expires_at,
    )?;
    let result = pair_client(&inner, &mut stream, &id, &peer, label, address).await;
    if result.is_err() {
        inner.remove_pending(&id);
    }
    result?;
    let result = session(&inner, &mut stream, &peer, true, Some(&id)).await;
    inner.remove_pending(&id);
    result
}
async fn pair_client(
    inner: &Arc<Inner>,
    stream: &mut TlsStream<TcpStream>,
    id: &str,
    peer: &str,
    label: String,
    address: SocketAddr,
) -> Result<()> {
    loop {
        let Wire::Decision { scopes: remote } = receive(stream).await? else {
            return Err(Error::InvalidInput);
        };
        if remote.as_ref().is_some_and(|s| !scope_valid(s)) {
            return Err(Error::ScopeUnavailable);
        }
        let local = inner.pending_decision(id)?;
        send(
            stream,
            &Wire::Decision {
                scopes: local.clone(),
            },
        )
        .await?;
        if let (Some(local), Some(remote)) = (local, remote) {
            let Wire::Authorized { scopes } = receive(stream).await? else {
                return Err(Error::InvalidInput);
            };
            if scopes != intersection(&local, &remote) {
                return Err(Error::ScopeUnavailable);
            }
            inner.pending_decision(id)?.ok_or(Error::Rejected)?;
            inner.authorize(id, peer, label, address, scopes)?;
            send(stream, &Wire::Ready).await?;
            if !matches!(receive(stream).await?, Wire::Ready) {
                return Err(Error::InvalidInput);
            }
            return Ok(());
        }
    }
}
/// Reabre una sesión únicamente contra la identidad fijada y no revocada.
///
/// # Errors
///
/// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
pub async fn reconnect(inner: Arc<Inner>, peer: Peer) -> Result<()> {
    let _permit = inner
        .slots
        .clone()
        .try_acquire_owned()
        .map_err(|_| Error::Limit)?;
    let address = peer.address.parse().map_err(|_| Error::InvalidInput)?;
    let mut stream = connect(&inner, address, peer.id.clone()).await?;
    send(
        &mut stream,
        &Wire::Resume {
            version: 1,
            port: inner.address.port(),
        },
    )
    .await?;
    if !matches!(receive(&mut stream).await?, Wire::Ready) {
        return Err(Error::Untrusted);
    }
    inner.with(|data| {
        let p = data
            .store
            .record
            .peers
            .iter_mut()
            .find(|p| p.id == peer.id && !p.revoked)
            .ok_or(Error::Revoked)?;
        p.address = address.to_string();
        data.store.save()
    })?;
    session(&inner, &mut stream, &peer.id, true, None).await
}
async fn session(
    inner: &Arc<Inner>,
    stream: &mut TlsStream<TcpStream>,
    id: &str,
    initiator: bool,
    pairing_id: Option<&str>,
) -> Result<()> {
    let mut revoked = inner.online(id, pairing_id)?;
    let mut stop = inner.stop.subscribe();
    let result = tokio::select! {
        _=revoked.changed()=>Err(Error::Revoked),
        _=stop.changed()=>Err(Error::NotActive),
        result=heartbeat(inner,stream,id,initiator)=>result,
    };
    inner.offline(id, result.as_ref().err().map(ToString::to_string));
    result
}
async fn heartbeat(
    inner: &Inner,
    stream: &mut TlsStream<TcpStream>,
    id: &str,
    initiator: bool,
) -> Result<()> {
    let (tx, mut rx) = mpsc::channel::<Outgoing>(256);
    inner.register_outbox(id, tx)?;
    let (mut reader, mut writer) = tokio::io::split(stream);
    let (control_tx, mut control_rx) = mpsc::channel::<Wire>(8);
    // Un único escritor serializa latidos y datos sobre el mismo canal TLS.
    let write = async {
        loop {
            let message = tokio::select! {
                biased;
                Some(m) = control_rx.recv() => m,
                Some(Outgoing::Data { scope, body }) = rx.recv() => Wire::Data { scope, body },
                else => return Err::<(), Error>(Error::NotActive),
            };
            send(&mut writer, &message).await?;
        }
    };
    let read = async {
        let mut sequence = 0_u64;
        let mut last_pong = std::time::Instant::now();
        let mut tick = tokio::time::interval(Duration::from_secs(5));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            inner.trusted(id)?;
            tokio::select! {
                _ = tick.tick(), if initiator => {
                    // Una caída se nota en unos 10 s: latido cada 5 s y 10 s sin respuesta.
                    if last_pong.elapsed() > Duration::from_secs(11) {
                        return Err(Error::Network);
                    }
                    sequence = sequence.checked_add(1).ok_or(Error::Limit)?;
                    control_tx.send(Wire::Ping { sequence }).await.map_err(|_| Error::Network)?;
                }
                message = timeout(Duration::from_secs(12), receive(&mut reader)) => {
                    match message.map_err(|_| Error::Network)?? {
                        Wire::Ping { sequence: n } if !initiator => {
                            if n != sequence + 1 {
                                return Err(Error::Untrusted);
                            }
                            sequence = n;
                            inner.activity(id)?;
                            control_tx.send(Wire::Pong { sequence }).await.map_err(|_| Error::Network)?;
                        }
                        Wire::Pong { sequence: n } if initiator => {
                            if n != sequence {
                                return Err(Error::Untrusted);
                            }
                            last_pong = std::time::Instant::now();
                            inner.activity(id)?;
                        }
                        Wire::Data { scope, body } => {
                            // Un ámbito no concedido se descarta sin cortar la sesión.
                            if let Err(error) = inner.deliver(id, scope, body)
                                && matches!(error, Error::Revoked | Error::Untrusted)
                            {
                                return Err(error);
                            }
                        }
                        _ => return Err(Error::Untrusted),
                    }
                }
            }
        }
    };
    tokio::select! {
        result = write => result,
        result = read => result,
    }
}
