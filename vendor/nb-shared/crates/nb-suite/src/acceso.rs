//! Acceso de una app vinculada al host local de NB Hub, sin pegar claves a mano.
//!
//! Al autorizar una app (vínculo local con proceso verificado), NB Hub emite para ella una
//! concesión **propia y mínima**: `Ping`, `MeshData {app}` y `BackupAppKey {app}`. La deja en el
//! llavero del sistema (servicio [`SERVICIO`], cuenta = id de la app) junto con el endpoint y el
//! PID del host que el cliente debe comprobar en el transporte. NB Hub la renueva mientras el
//! vínculo siga vivo (vigencia de 15 minutos), la reescribe si el host se reinicia y la revoca y
//! borra al desvincular. La app la lee con [`cargar`] y abre una sesión con [`conectar`];
//! [`clave_app`], [`enviar_mesh`] y [`recibir_mesh`] cubren los usos del contrato 1.1.
//!
//! Frontera de confianza: igual que el resto del canal local, protege frente a otros usuarios y
//! procesos remotos, no frente a procesos maliciosos del mismo usuario (ver `adhesion-local.md`).
//! La concesión no sirve para otra app: el host comprueba que `app` coincide en cada operación.

use std::path::PathBuf;

use nb_protocol::{
    Operation, ResultData,
    client::Client,
    frame::{read_frame, write_frame},
    host::{Authenticate, Authentication, Credential},
    local as transporte,
    mesh::{Inbound, Scope},
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::io::{ReadHalf, WriteHalf, split};
use zeroize::Zeroizing;

/// Servicio del llavero donde NB Hub deja el acceso de cada app.
pub const SERVICIO: &str = "NB Hub App Access v1";

/// Apps de escritorio que pueden recibir acceso.
pub const APPS: [&str; 4] = ["nb.sound", "nb.books", "nb.selfcare", "nb.capital"];

/// Acceso de una app al host: endpoint, PID esperado y credencial de su concesión.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccesoApp {
    /// Versión del formato (1).
    pub version: u8,
    /// Id de la app (`nb.selfcare`…).
    pub app: String,
    /// Endpoint local del host.
    pub endpoint: PathBuf,
    /// PID del host que el transporte debe verificar.
    pub pid: u32,
    /// Credencial de la concesión de la app.
    pub credential: Credential,
}

impl std::fmt::Debug for AccesoApp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AccesoApp")
            .field("app", &self.app)
            .field("pid", &self.pid)
            .finish_non_exhaustive()
    }
}

/// Errores estables del acceso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErrorAcceso {
    /// NB Hub no ha vinculado esta app (o la desvinculó).
    #[error("HUB_ACCESS_MISSING")]
    Ausente,
    /// El llavero no está disponible o rechazó la operación.
    #[error("HUB_ACCESS_KEYRING")]
    Llavero,
    /// Contenido inválido o de otra app.
    #[error("HUB_ACCESS_INVALID")]
    Invalido,
    /// El host no responde o rechazó la credencial (reintentar más tarde).
    #[error("HUB_ACCESS_UNAVAILABLE")]
    NoDisponible,
}

fn entrada(app: &str) -> Result<keyring::Entry, ErrorAcceso> {
    if !APPS.contains(&app) {
        return Err(ErrorAcceso::Invalido);
    }
    keyring::Entry::new(SERVICIO, app).map_err(|_| ErrorAcceso::Llavero)
}

impl AccesoApp {
    /// Serializa a JSON en memoria borrable.
    fn a_json(&self) -> Result<Zeroizing<String>, ErrorAcceso> {
        serde_json::to_string(self)
            .map(Zeroizing::new)
            .map_err(|_| ErrorAcceso::Invalido)
    }

    /// Lee y valida el JSON guardado para `app`.
    ///
    /// # Errors
    ///
    /// `Invalido` si el formato, la versión o la app no coinciden.
    pub fn desde_json(app: &str, json: &str) -> Result<Self, ErrorAcceso> {
        let a: Self = serde_json::from_str(json).map_err(|_| ErrorAcceso::Invalido)?;
        if a.version != 1 || a.app != app || a.pid == 0 || !APPS.contains(&app) {
            return Err(ErrorAcceso::Invalido);
        }
        Ok(a)
    }
}

/// NB Hub guarda el acceso de una app (lo llama el escritorio al autorizarla).
///
/// # Errors
///
/// `Invalido` para apps fuera de [`APPS`]; `Llavero` si el sistema rechaza la escritura.
pub fn guardar(a: &AccesoApp) -> Result<(), ErrorAcceso> {
    entrada(&a.app)?
        .set_password(&a.a_json()?)
        .map_err(|_| ErrorAcceso::Llavero)
}

/// La app lee su acceso.
///
/// # Errors
///
/// `Ausente` si NB Hub no la vinculó; `Llavero` o `Invalido` en otros casos.
pub fn cargar(app: &str) -> Result<AccesoApp, ErrorAcceso> {
    let json = Zeroizing::new(entrada(app)?.get_password().map_err(|e| match e {
        keyring::v1::Error::NoEntry => ErrorAcceso::Ausente,
        _ => ErrorAcceso::Llavero,
    })?);
    AccesoApp::desde_json(app, &json)
}

/// NB Hub borra el acceso de una app al desvincularla.
///
/// # Errors
///
/// `Llavero` si el sistema rechaza el borrado (una entrada ausente no es error).
pub fn olvidar(app: &str) -> Result<(), ErrorAcceso> {
    match entrada(app)?.delete_credential() {
        Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
        Err(_) => Err(ErrorAcceso::Llavero),
    }
}

/// Sesión autenticada con el host de NB Hub.
pub type Sesion = Client<ReadHalf<transporte::Stream>, WriteHalf<transporte::Stream>>;

const PLAZO: Duration = Duration::from_secs(5);

/// La app abre una sesión autenticada con el host de NB Hub usando su acceso guardado. El
/// transporte comprueba usuario y PID del host antes de enviar la credencial.
///
/// # Errors
///
/// Los de [`cargar`], o `NoDisponible` si el host no está en marcha o rechazó la credencial
/// (p. ej. NB Hub se reinició y aún no reescribió el acceso: reintentar más tarde).
pub async fn conectar(app: &str) -> Result<Sesion, ErrorAcceso> {
    let a = cargar(app)?;
    let mut s = transporte::connect_endpoint(&a.endpoint, a.pid)
        .await
        .map_err(|_| ErrorAcceso::NoDisponible)?;
    let ok = tokio::time::timeout(PLAZO, async {
        write_frame(
            &mut s,
            &Authenticate {
                credential: a.credential,
            },
        )
        .await
        .ok()?;
        read_frame::<_, Authentication>(&mut s).await.ok().flatten()
    })
    .await
    .ok()
    .flatten();
    if ok != Some(Authentication::Authenticated) {
        return Err(ErrorAcceso::NoDisponible);
    }
    let (r, w) = split(s);
    tokio::time::timeout(PLAZO, Client::connect(r, w))
        .await
        .map_err(|_| ErrorAcceso::NoDisponible)?
        .map_err(|_| ErrorAcceso::NoDisponible)
}

/// Pide la clave de copias derivada de la Llave Soberana para `app` (hex de 64 caracteres).
/// `Ok(None)` si la Llave Soberana está bloqueada o sin configurar en NB Hub.
///
/// # Errors
///
/// Los de [`conectar`] o `NoDisponible` si la respuesta no es la esperada.
pub async fn clave_app(app: &str) -> Result<Option<zeroize::Zeroizing<String>>, ErrorAcceso> {
    let mut s = conectar(app).await?;
    match s
        .call(Operation::BackupAppKey {
            app: app.to_owned(),
        })
        .await
        .map_err(|_| ErrorAcceso::NoDisponible)?
    {
        ResultData::BackupAppKey { app: a, key } if a == app => Ok(Some(key.0)),
        ResultData::BackupKeyUnavailable => Ok(None),
        _ => Err(ErrorAcceso::NoDisponible),
    }
}

/// Envía un cuerpo JSON a un par de NB Mesh por un ámbito de la propia app.
///
/// # Errors
///
/// Los de [`conectar`], `Invalido` si el ámbito es de otra app, o `NoDisponible` (incluye
/// `MESH_*` del host: par sin sesión, ámbito no concedido, cola llena).
pub async fn enviar_mesh(
    app: &str,
    peer_id: &str,
    scope: Scope,
    body: serde_json::Value,
) -> Result<(), ErrorAcceso> {
    if scope.app != app {
        return Err(ErrorAcceso::Invalido);
    }
    let mut s = conectar(app).await?;
    match s
        .call(Operation::MeshSend {
            peer_id: peer_id.to_owned(),
            scope,
            body,
        })
        .await
        .map_err(|_| ErrorAcceso::NoDisponible)?
    {
        ResultData::MeshSent => Ok(()),
        _ => Err(ErrorAcceso::NoDisponible),
    }
}

/// Retira hasta `max` (1–128) mensajes de NB Mesh dirigidos a los ámbitos de la app.
///
/// # Errors
///
/// Los de [`conectar`] o `NoDisponible`.
pub async fn recibir_mesh(app: &str, max: u16) -> Result<Vec<Inbound>, ErrorAcceso> {
    let mut s = conectar(app).await?;
    match s
        .call(Operation::MeshReceive {
            app: app.to_owned(),
            max: max.clamp(1, 128),
        })
        .await
        .map_err(|_| ErrorAcceso::NoDisponible)?
    {
        ResultData::MeshInbox { messages } => Ok(messages),
        _ => Err(ErrorAcceso::NoDisponible),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_acceso_solo_vale_para_su_app_y_no_expone_la_credencial() {
        let a = AccesoApp {
            version: 1,
            app: "nb.selfcare".into(),
            endpoint: PathBuf::from("/tmp/x"),
            pid: 42,
            credential: Credential::from_secret("a".repeat(64)).unwrap(),
        };
        let json = a.a_json().unwrap();
        assert!(AccesoApp::desde_json("nb.selfcare", &json).is_ok());
        assert_eq!(
            AccesoApp::desde_json("nb.books", &json).unwrap_err(),
            ErrorAcceso::Invalido
        );
        assert!(!format!("{a:?}").contains("aaaa"));
        assert!(matches!(entrada("nb.hub"), Err(ErrorAcceso::Invalido)));
    }
}
