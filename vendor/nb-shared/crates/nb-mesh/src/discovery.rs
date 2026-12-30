//! mDNS solo aporta pistas no autenticadas; nunca cambia claves ni concede permisos.
use crate::{Error, Result, fingerprint_valid, local_ip};
use mdns_sd::{DaemonEvent, ServiceDaemon, ServiceEvent, ServiceInfo};
use nb_protocol::mesh::Discovered;
use std::{
    collections::BTreeMap,
    net::SocketAddr,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::task::JoinHandle;
const SERVICE: &str = "_nb-mesh._tcp.local.";
/// Descubrimiento mDNS acotado; sus anuncios son indicios sin confianza.
pub struct Discovery {
    daemon: ServiceDaemon,
    task: JoinHandle<()>,
    active: Arc<AtomicBool>,
    /// Anuncios vistos, por nombre completo del servicio.
    peers: Arc<Mutex<BTreeMap<String, Discovered>>>,
}
impl Discovery {
    /// Publica y observa el servicio local sin incluir secretos de invitación.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn start(id: &str, label: &str, address: SocketAddr) -> Result<Self> {
        let daemon = ServiceDaemon::new().map_err(|_| Error::Network)?;
        let setup = (|| -> Result<_> {
            let info = ServiceInfo::new(
                SERVICE,
                &format!("NB-Mesh-{}", &id[..16]),
                &format!("nbmesh-{}.local.", &id[..16]),
                address.ip(),
                address.port(),
                [("identity", id), ("label", label), ("version", "1")].as_slice(),
            )
            .map_err(|_| Error::Network)?;
            daemon.register(info).map_err(|_| Error::Network)?;
            Ok((
                daemon.browse(SERVICE).map_err(|_| Error::Network)?,
                daemon.monitor().map_err(|_| Error::Network)?,
            ))
        })();
        let (receiver, monitor) = match setup {
            Ok(channels) => channels,
            Err(e) => {
                let _ = daemon.shutdown();
                return Err(e);
            }
        };
        let own = id.to_owned();
        let active = Arc::new(AtomicBool::new(false));
        let peers = Arc::new(Mutex::new(BTreeMap::new()));
        let live = active.clone();
        let items = peers.clone();
        let task = tokio::spawn(async move {
            loop {
                tokio::select! {
                 event=receiver.recv_async()=>match event{
                  Ok(ServiceEvent::SearchStarted(_))=>{live.store(true,Ordering::Release);},
                  Ok(ServiceEvent::SearchStopped(_))=>{live.store(false,Ordering::Release);},
                  Ok(ServiceEvent::ServiceResolved(info))=>{
                   let Some(id)=info.get_property_val_str("identity").filter(|id|fingerprint_valid(id)&&*id!=own) else{continue;};
                   if info.get_property_val_str("version")!=Some("1")||info.get_port()==0{continue;}
                   let Some(ip)=info.get_addresses_v4().into_iter().find(|ip|local_ip((*ip).into())) else{continue;};
                   let label=info.get_property_val_str("label").unwrap_or("NB");if !crate::label_valid(label){continue;}
                   if let Ok(mut peers)=items.lock() && (peers.len()<128||peers.contains_key(info.get_fullname())) {
                    peers.insert(info.get_fullname().into(),Discovered{id:id.into(),label:label.into(),address:SocketAddr::new(ip.into(),info.get_port()).to_string()});
                   }
                  },
                  Ok(ServiceEvent::ServiceRemoved(_,name))=>{if let Ok(mut peers)=items.lock(){peers.remove(&name);}},
                  Err(_)=>break,
                  _=>{},
                 },
                 event=monitor.recv_async()=>match event{Ok(DaemonEvent::Error(_))=>{live.store(false,Ordering::Release);},Err(_)=>break,_=>{}},
                }
            }
            live.store(false, Ordering::Release);
        });
        Ok(Self {
            daemon,
            task,
            active,
            peers,
        })
    }
    /// Comprueba el estado efectivo del descubrimiento y sus errores de daemon.
    pub fn active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }
    /// Vista compartida de lo anunciado, para el bucle de reconexión.
    pub(crate) fn fuente(&self) -> Arc<Mutex<BTreeMap<String, Discovered>>> {
        self.peers.clone()
    }
    /// Devuelve candidatos únicos y acotados sin presentarlos como autenticados.
    pub fn peers(&self) -> Vec<Discovered> {
        self.peers
            .lock()
            .map(|p| {
                p.values()
                    .map(|v| (v.id.clone(), v.clone()))
                    .collect::<BTreeMap<_, _>>()
                    .into_values()
                    .take(24)
                    .collect()
            })
            .unwrap_or_default()
    }
    /// Retira el anuncio y detiene el daemon de descubrimiento propio.
    pub async fn stop(self) {
        self.task.abort();
        let _ = self.daemon.stop_browse(SERVICE);
        if let Ok(done) = self.daemon.shutdown() {
            let _ =
                tokio::time::timeout(std::time::Duration::from_secs(2), done.recv_async()).await;
        }
    }
}
impl Drop for Discovery {
    fn drop(&mut self) {
        self.task.abort();
        let _ = self.daemon.shutdown();
    }
}
