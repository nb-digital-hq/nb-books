//! Uso real del acceso de NB Books al host de NB Hub (feature `suite-hub`).
//!
//! NB Hub deja en el llavero una concesión mínima de la app (servicio `NB Hub App Access v1`,
//! cuenta `nb.books`: `Ping`, `MeshData {nb.books}`, `BackupAppKey {nb.books}`) y la renueva
//! mientras dure el vínculo. Con ella, [`nb_suite::acceso::conectar`] abre una sesión
//! autenticada con el host. Este hilo, cada [`CADA`]:
//!
//! 1. Si aún no hay clave de copias de app, la pide (`backup_app_key`) y la custodia.
//! 2. Retira la bandeja de `nb.books/reading.sync`: aplica las posiciones que ganan, contesta
//!    las `solicitud` con las posiciones pedidas y recuerda a los pares que escriben.
//! 3. Envía a esos pares las posiciones que cambiaron desde la vuelta anterior.
//!
//! Sin vínculo (`HUB_ACCESS_MISSING`) o con el host apagado (`HUB_ACCESS_UNAVAILABLE`) no
//! hace nada y lo vuelve a intentar: NB Books funciona igual sin NB Hub.

use std::collections::BTreeSet;
use std::time::Duration;

use nb_suite::acceso::{self, ErrorAcceso};

use super::lectura_sync::MensajeLectura;
use super::{mesh, APP};
use crate::db::Database;

/// Intervalo entre vueltas.
pub const CADA: Duration = Duration::from_secs(30);
/// Pares recordados como mucho.
const MAX_PARES: usize = 16;

/// Arranca el hilo del acceso a NB Hub.
pub fn iniciar(db: Database) {
    tauri::async_runtime::spawn(async move {
        let mut pares = BTreeSet::new();
        let mut cursor = db
            .connection()
            .ok()
            .and_then(|c| mesh::marca_actual(&c).ok());
        loop {
            match vuelta(&db, &mut pares, cursor.as_deref()).await {
                Ok(nuevo) => cursor = nuevo.or(cursor),
                Err(ErrorAcceso::Ausente | ErrorAcceso::NoDisponible) => {}
                Err(e) => tracing::info!(code = %e, "acceso a NB Hub no disponible"),
            }
            tokio::time::sleep(CADA).await;
        }
    });
}

async fn vuelta(
    db: &Database,
    pares: &mut BTreeSet<String>,
    cursor: Option<&str>,
) -> Result<Option<String>, ErrorAcceso> {
    let mut sesion = acceso::conectar(APP).await?;

    #[cfg(feature = "suite-copias")]
    if !super::copias::tiene_clave_app() {
        if let Err(e) = super::copias::pedir_a_hub(&mut sesion).await {
            tracing::info!(code = e.code(), "sin clave de copias de NB Hub");
        }
    }

    let recibidos = mesh::recibir(&mut sesion)
        .await
        .map_err(|_| ErrorAcceso::NoDisponible)?;
    let mut respuestas: Vec<(String, MensajeLectura)> = Vec::new();
    if let Ok(conn) = db.connection() {
        for r in &recibidos {
            if pares.len() < MAX_PARES || pares.contains(&r.peer_id) {
                pares.insert(r.peer_id.clone());
            }
            match &r.mensaje {
                MensajeLectura::Posicion { .. } => {
                    if let Err(e) = mesh::aplicar(&conn, &r.mensaje) {
                        tracing::info!(code = e.code(), "posición remota no aplicada");
                    }
                }
                MensajeLectura::Solicitud { obras } => {
                    for m in mesh::de_obras(&conn, obras).unwrap_or_default() {
                        respuestas.push((r.peer_id.clone(), m));
                    }
                }
            }
        }
    }
    let (cambiadas, marca) = match db.connection() {
        Ok(conn) => (
            cursor
                .map(|c| mesh::cambiadas_desde(&conn, c).unwrap_or_default())
                .unwrap_or_default(),
            mesh::marca_actual(&conn).ok(),
        ),
        Err(_) => (Vec::new(), None),
    };
    for par in pares.iter() {
        for m in &cambiadas {
            respuestas.push((par.clone(), m.clone()));
        }
    }
    for (par, m) in respuestas {
        match mesh::enviar(&mut sesion, &par, &m).await {
            Ok(mesh::Envio::Enviado) => {}
            Ok(_) | Err(_) => break,
        }
    }
    Ok(marca)
}
