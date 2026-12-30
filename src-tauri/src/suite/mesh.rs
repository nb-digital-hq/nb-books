//! Transporte de `nb.books/reading.sync` por el canal local de apps de NB Hub.
//!
//! Contrato `integracion-suite.md` (1.1): la app no abre nodo propio de NB Mesh ni ve claves.
//! Con el permiso `MeshData {app: "nb.books"}` que NB Hub concede al vincular la app, envía
//! con `mesh_send {peer_id, scope: nb.books/reading.sync, body}` y retira su bandeja con
//! `mesh_receive {app: "nb.books", max}`. El cuerpo es el de [`super::lectura_sync`] (mismo
//! vector que NB Books Mobile) y nunca pasa de 48 KiB.
//!
//! Lo que llega se valida entero: ámbito exacto, cuerpo bien formado y dentro de los
//! límites. Lo demás se descarta sin error para no romper la bandeja por un mensaje malo.

use nb_protocol::client::Client;
use nb_protocol::mesh::Scope;
use nb_protocol::{Operation, ResultData};
use rusqlite::OptionalExtension;
use tokio::io::{AsyncRead, AsyncWrite};

use super::lectura_sync::MensajeLectura;
use super::APP;
use crate::error::{NbError, NbResult};

/// Capacidad del ámbito de lectura en el catálogo de NB Mesh.
pub const CAPACIDAD: &str = "reading.sync";
/// Mensajes retirados por llamada (`max` admite 1–128).
pub const MAX_RECIBIR: u16 = 64;

/// Ámbito `nb.books/reading.sync`.
#[must_use]
pub fn ambito() -> Scope {
    Scope {
        app: APP.to_owned(),
        capability: CAPACIDAD.to_owned(),
    }
}

/// Resultado de un envío.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Envio {
    /// NB Hub lo puso en la cola de la sesión con el par.
    Enviado,
    /// Rechazado con un código estable `MESH_*` (p. ej. el par no concedió el ámbito).
    Rechazado(String),
    /// NB Mesh no está en marcha en NB Hub.
    SinMesh,
}

/// Envía un mensaje de lectura a un par vinculado.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si el mensaje no es válido o pasa de 48 KiB;
/// [`NbError::ComponentUnavailable`] si el canal falla o responde otra cosa.
pub async fn enviar<R, W>(
    cliente: &mut Client<R, W>,
    peer_id: &str,
    mensaje: &MensajeLectura,
) -> NbResult<Envio>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    if peer_id.is_empty() || peer_id.len() > 128 {
        return Err(NbError::PathNotAllowed);
    }
    let body = mensaje.cuerpo().map_err(|_| NbError::PathNotAllowed)?;
    let r = cliente
        .call(Operation::MeshSend {
            peer_id: peer_id.to_owned(),
            scope: ambito(),
            body,
        })
        .await
        .map_err(|_| NbError::ComponentUnavailable)?;
    match r {
        ResultData::MeshSent => Ok(Envio::Enviado),
        ResultData::MeshFailure { code } => Ok(Envio::Rechazado(code)),
        ResultData::MeshUnavailable => Ok(Envio::SinMesh),
        _ => Err(NbError::ComponentUnavailable),
    }
}

/// Un mensaje de lectura recibido de un par.
#[derive(Debug, Clone, PartialEq)]
pub struct Recibido {
    pub peer_id: String,
    pub mensaje: MensajeLectura,
    pub recibido: u64,
}

/// Retira la bandeja de NB Books y devuelve solo los mensajes de lectura válidos.
///
/// # Errors
///
/// [`NbError::ComponentUnavailable`] si el canal falla o responde otra cosa.
pub async fn recibir<R, W>(cliente: &mut Client<R, W>) -> NbResult<Vec<Recibido>>
where
    R: AsyncRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let r = cliente
        .call(Operation::MeshReceive {
            app: APP.to_owned(),
            max: MAX_RECIBIR,
        })
        .await
        .map_err(|_| NbError::ComponentUnavailable)?;
    match r {
        ResultData::MeshInbox { messages } => Ok(messages
            .into_iter()
            .filter(|m| m.scope == ambito())
            .filter_map(|m| {
                MensajeLectura::desde(&m.body).ok().map(|mensaje| Recibido {
                    peer_id: m.peer_id,
                    mensaje,
                    recibido: m.received_at,
                })
            })
            .collect()),
        ResultData::MeshUnavailable | ResultData::MeshFailure { .. } => Ok(Vec::new()),
        _ => Err(NbError::ComponentUnavailable),
    }
}

/// Cuántas posiciones se envían como mucho por vuelta.
pub const MAX_POSICIONES: usize = 64;

fn fallo(_: rusqlite::Error) -> NbError {
    NbError::StorageFailure
}

fn progreso_de(locator: &serde_json::Value) -> f64 {
    locator["locations"]["totalProgression"]
        .as_f64()
        .filter(|p| p.is_finite())
        .map_or(0.0, |p| p.clamp(0.0, 1.0))
}

fn posiciones(
    conn: &rusqlite::Connection,
    filtro: &str,
    arg: &str,
) -> NbResult<Vec<MensajeLectura>> {
    let sql = format!(
        "SELECT lower(replace(f.content_hash, 'sha256:', '')), p.locator, CAST(strftime('%s', p.updated_at) AS INTEGER)
           FROM progress p
           JOIN files f ON f.edition_id = p.edition_id AND f.availability = 'available'
          WHERE p.profile = 'default' AND {filtro}
          GROUP BY p.edition_id
          ORDER BY p.updated_at
          LIMIT {MAX_POSICIONES}"
    );
    let mut st = conn.prepare(&sql).map_err(fallo)?;
    let filas = st
        .query_map([arg], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })
        .map_err(fallo)?;
    let mut v = Vec::new();
    for f in filas {
        let (obra, locator, t) = f.map_err(fallo)?;
        let Ok(locator) = serde_json::from_str::<serde_json::Value>(&locator) else {
            continue;
        };
        let m = MensajeLectura::Posicion {
            obra: obra.to_lowercase(),
            progreso: progreso_de(&locator),
            locator,
            actualizado: u64::try_from(t).unwrap_or(0),
        };
        if m.validar().is_ok() {
            v.push(m);
        }
    }
    Ok(v)
}

/// Posiciones cambiadas después de `desde` (marca ISO de `progress.updated_at`).
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn cambiadas_desde(conn: &rusqlite::Connection, desde: &str) -> NbResult<Vec<MensajeLectura>> {
    posiciones(conn, "p.updated_at > ?1", desde)
}

/// Posiciones de las obras pedidas en una `solicitud`.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn de_obras(conn: &rusqlite::Connection, obras: &[String]) -> NbResult<Vec<MensajeLectura>> {
    let lista = serde_json::to_string(obras).map_err(|_| NbError::Internal)?;
    posiciones(
        conn,
        "lower(replace(f.content_hash, 'sha256:', '')) IN (SELECT value FROM json_each(?1))",
        &lista,
    )
}

/// Marca de tiempo actual en el formato de `progress.updated_at`.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn marca_actual(conn: &rusqlite::Connection) -> NbResult<String> {
    conn.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ', 'now')", [], |r| {
        r.get(0)
    })
    .map_err(fallo)
}

/// Aplica una posición remota si gana a la local (más reciente o, a igualdad, más adelante).
/// La fila guarda la fecha remota, así que el eco al par no vuelve a ganar. Devuelve si cambió.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la base falla.
pub fn aplicar(conn: &rusqlite::Connection, m: &MensajeLectura) -> NbResult<bool> {
    let MensajeLectura::Posicion {
        obra,
        locator,
        progreso,
        actualizado,
    } = m
    else {
        return Ok(false);
    };
    if m.validar().is_err()
        || serde_json::from_value::<crate::reader::Locator>(locator.clone()).is_err()
    {
        return Ok(false);
    }
    let edicion: Option<String> = conn
        .query_row(
            "SELECT edition_id FROM files
              WHERE lower(replace(content_hash, 'sha256:', '')) = ?1 LIMIT 1",
            [obra],
            |r| r.get(0),
        )
        .optional()
        .map_err(fallo)?;
    let Some(edicion) = edicion else {
        return Ok(false);
    };
    let local: Option<(i64, String)> = conn
        .query_row(
            "SELECT CAST(strftime('%s', updated_at) AS INTEGER), locator
               FROM progress WHERE edition_id = ?1 AND profile = 'default'",
            [&edicion],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(fallo)?;
    let local = local.map(|(t, l)| {
        let p = serde_json::from_str(&l).map_or(0.0, |v| progreso_de(&v));
        (u64::try_from(t).unwrap_or(0), p)
    });
    if !super::lectura_sync::gana_remota(local, (*actualizado, *progreso)) {
        return Ok(false);
    }
    let texto = serde_json::to_string(locator).map_err(|_| NbError::Internal)?;
    let t = i64::try_from(*actualizado).map_err(|_| NbError::PathNotAllowed)?;
    conn.execute(
        "INSERT INTO progress (edition_id, profile, locator, precision, updated_at)
         VALUES (?1, 'default', ?2, 'exact', strftime('%Y-%m-%dT%H:%M:%fZ', ?3, 'unixepoch'))
         ON CONFLICT (edition_id, profile) DO UPDATE
           SET locator = excluded.locator,
               precision = excluded.precision,
               updated_at = excluded.updated_at",
        rusqlite::params![edicion, texto, t],
    )
    .map_err(fallo)?;
    Ok(true)
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;
    use nb_protocol::frame::{read_frame, write_frame};
    use nb_protocol::mesh::Inbound;
    use nb_protocol::{Outcome, Request, Response, PROTOCOL_VERSION};

    type Cliente = Client<
        tokio::io::ReadHalf<tokio::io::DuplexStream>,
        tokio::io::WriteHalf<tokio::io::DuplexStream>,
    >;

    /// NB Hub simulado en memoria: responde con `f` y devuelve las operaciones recibidas.
    pub(crate) async fn hub_simulado(
        f: impl Fn(&Operation) -> ResultData + Send + 'static,
    ) -> (Cliente, tokio::task::JoinHandle<Vec<Operation>>) {
        let (cli, srv) = tokio::io::duplex(64 * 1024);
        let (cr, cw) = tokio::io::split(cli);
        let (mut sr, mut sw) = tokio::io::split(srv);
        let hub = tokio::spawn(async move {
            let mut vistas = Vec::new();
            while let Ok(Some(req)) = read_frame::<_, Request>(&mut sr).await {
                let data = match &req.operation {
                    Operation::Hello { .. } => ResultData::Hello {
                        protocol_version: PROTOCOL_VERSION,
                    },
                    op => {
                        let d = f(op);
                        vistas.push(op.clone());
                        d
                    }
                };
                let r = Response {
                    id: req.id,
                    outcome: Outcome::Ok(data),
                };
                if write_frame(&mut sw, &r).await.is_err() {
                    break;
                }
            }
            vistas
        });
        (Client::connect(cr, cw).await.unwrap(), hub)
    }

    fn posicion() -> MensajeLectura {
        MensajeLectura::Posicion {
            obra: "a".repeat(64),
            locator: serde_json::json!({"href": "c1.xhtml", "progression": 0.5}),
            progreso: 0.42,
            actualizado: 1_797_900_000,
        }
    }

    fn base() -> crate::db::Database {
        let dir = std::env::temp_dir().join(format!(
            "nbb-mesh-{}",
            String::from(nb_protocol::local::new_session().unwrap())
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let db = crate::db::Database::open(&dir.join("lib.sqlite")).unwrap();
        db.connection()
            .unwrap()
            .execute_batch(&format!(
                "INSERT INTO works (id, canonical_title) VALUES ('w', 'Obra');
                 INSERT INTO editions (id, work_id, title) VALUES ('e', 'w', 'Edición');
                 INSERT INTO files (id, edition_id, root_id, relative_path, content_hash,
                                    byte_size, media_type, storage_mode)
                 VALUES ('f', 'e', '00000000000000000000000000000001', 'x.epub',
                         'sha256:{}', 1, 'application/epub+zip', 'managed');",
                "a".repeat(64)
            ))
            .unwrap();
        db
    }

    fn locator(p: f64) -> serde_json::Value {
        serde_json::json!({
            "version": 1, "href": "c1.xhtml", "mediaType": "application/xhtml+xml",
            "locations": {"fragments": [], "totalProgression": p}
        })
    }

    #[test]
    fn aplica_la_remota_mas_reciente_y_la_devuelve_igual_sin_eco() {
        let db = base();
        let conn = db.connection().unwrap();
        let antes = marca_actual(&conn).unwrap();
        let remota = MensajeLectura::Posicion {
            obra: "a".repeat(64),
            locator: locator(0.3),
            progreso: 0.3,
            actualizado: 1_797_900_000,
        };
        assert!(aplicar(&conn, &remota).unwrap());
        // La misma otra vez no gana (eco).
        assert!(!aplicar(&conn, &remota).unwrap());
        // Una más antigua tampoco.
        let vieja = MensajeLectura::Posicion {
            obra: "a".repeat(64),
            locator: locator(0.9),
            progreso: 0.9,
            actualizado: 1_700_000_000,
        };
        assert!(!aplicar(&conn, &vieja).unwrap());
        // Obra desconocida: nada.
        let ajena = MensajeLectura::Posicion {
            obra: "b".repeat(64),
            locator: locator(0.5),
            progreso: 0.5,
            actualizado: 1_797_900_001,
        };
        assert!(!aplicar(&conn, &ajena).unwrap());
        assert_eq!(de_obras(&conn, &["a".repeat(64)]).unwrap(), vec![remota]);
        // Guarda la fecha remota (2026), no la de ahora: no sale como cambio local.
        assert!(cambiadas_desde(&conn, &antes).unwrap().is_empty());
    }

    #[test]
    fn un_cambio_local_sale_como_posicion_con_su_progreso() {
        let db = base();
        let conn = db.connection().unwrap();
        let antes = "2000-01-01T00:00:00.000Z";
        let loc: crate::reader::Locator = serde_json::from_value(locator(0.6)).unwrap();
        crate::reader::progress::save(
            &conn,
            "e",
            "default",
            &loc,
            nb_books_lector::reader::provider::Precision::Exact,
        )
        .unwrap();
        let v = cambiadas_desde(&conn, antes).unwrap();
        assert_eq!(v.len(), 1);
        let MensajeLectura::Posicion { obra, progreso, .. } = &v[0] else {
            panic!("no es una posición");
        };
        assert_eq!(obra, &"a".repeat(64));
        assert!((progreso - 0.6).abs() < 1e-9);
    }

    #[tokio::test]
    async fn envia_por_el_ambito_de_nb_books_y_traduce_los_rechazos() {
        let (mut c, hub) = hub_simulado(|op| match op {
            Operation::MeshSend { peer_id, .. } if peer_id == "par-1" => ResultData::MeshSent,
            _ => ResultData::MeshFailure {
                code: "MESH_SCOPE_UNAVAILABLE".into(),
            },
        })
        .await;
        assert_eq!(
            enviar(&mut c, "par-1", &posicion()).await.unwrap(),
            Envio::Enviado
        );
        assert_eq!(
            enviar(&mut c, "par-2", &posicion()).await.unwrap(),
            Envio::Rechazado("MESH_SCOPE_UNAVAILABLE".into())
        );
        assert!(enviar(&mut c, "", &posicion()).await.is_err());
        drop(c);
        let vistas = hub.await.unwrap();
        assert_eq!(vistas.len(), 2);
        let Operation::MeshSend { scope, body, .. } = &vistas[0] else {
            panic!("operación inesperada");
        };
        assert_eq!(scope, &ambito());
        assert_eq!(MensajeLectura::desde(body).unwrap(), posicion());
    }

    #[tokio::test]
    async fn recibe_solo_lectura_valida_de_su_ambito() {
        let bueno = posicion().cuerpo().unwrap();
        let (mut c, hub) = hub_simulado(move |op| match op {
            Operation::MeshReceive { app, max } if app == APP && *max == MAX_RECIBIR => {
                ResultData::MeshInbox {
                    messages: vec![
                        Inbound {
                            peer_id: "par-1".into(),
                            scope: ambito(),
                            body: bueno.clone(),
                            received_at: 7,
                        },
                        Inbound {
                            peer_id: "par-1".into(),
                            scope: ambito(),
                            body: serde_json::json!({"basura": true}),
                            received_at: 8,
                        },
                        Inbound {
                            peer_id: "par-1".into(),
                            scope: Scope {
                                app: "nb.sound".into(),
                                capability: "library.sync".into(),
                            },
                            body: bueno.clone(),
                            received_at: 9,
                        },
                    ],
                }
            }
            _ => ResultData::Pong,
        })
        .await;
        let r = recibir(&mut c).await.unwrap();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].peer_id, "par-1");
        assert_eq!(r[0].mensaje, posicion());
        drop(c);
        let _ = hub.await;
    }
}
