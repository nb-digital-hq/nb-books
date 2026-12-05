//! ADR-013 / Hub: Books conserva validación y transacción; nb-capability coordina revisiones.

use nb_capability::{Commit, OwnedResource, OwnerError, StateOwner, StoredSnapshot};
use nb_protocol::capability::{ChangeResult, Epoch, ResourceError, Revision, Sequence, Snapshot};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    copia_seguridad,
    db::{self, Database},
    error::{NbError, NbResult},
};

pub type RecursoFrecuencia = OwnedResource<Propietario>;

pub struct Propietario {
    db: Database,
}

impl Propietario {
    pub fn nuevo(db: Database) -> Self {
        Self { db }
    }
}

fn leer(conn: &rusqlite::Connection) -> NbResult<StoredSnapshot<u32>> {
    let sequence: i64 = conn
        .query_row(
            "SELECT sequence FROM resource_revisions WHERE resource='backup_frequency'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| NbError::StorageFailure)?;
    Ok(StoredSnapshot {
        sequence: Sequence::try_from(u64::try_from(sequence).map_err(|_| NbError::StorageFailure)?)
            .map_err(|_| NbError::StorageFailure)?,
        value: copia_seguridad::leer_frecuencia(conn)?,
    })
}

fn almacenamiento(_: NbError) -> OwnerError {
    OwnerError::Persistence
}

impl StateOwner for Propietario {
    type Value = u32;
    type Command = u32;

    fn read(&mut self) -> Result<StoredSnapshot<u32>, OwnerError> {
        let mut conn = self.db.connection().map_err(almacenamiento)?;
        let tx = db::read_snapshot(&mut conn).map_err(almacenamiento)?;
        leer(&tx).map_err(almacenamiento)
    }

    fn compare_and_set(
        &mut self,
        expected: Sequence,
        dias: u32,
    ) -> Result<Commit<u32>, OwnerError> {
        if !copia_seguridad::FRECUENCIAS.contains(&dias) {
            return Err(OwnerError::InvalidInput);
        }
        let mut conn = self.db.connection().map_err(almacenamiento)?;
        let tx = db::write_transaction(&mut conn).map_err(almacenamiento)?;
        let actual = leer(&tx).map_err(almacenamiento)?;
        if actual.sequence != expected {
            return Ok(Commit::Conflict(actual));
        }
        if actual.value == dias {
            return Ok(Commit::Unchanged(actual));
        }
        let siguiente = expected
            .checked_next()
            .ok_or(OwnerError::RevisionExhausted)?;
        copia_seguridad::fijar_frecuencia_en(&tx, dias).map_err(almacenamiento)?;
        tx.execute(
            "UPDATE resource_revisions SET sequence=?1 WHERE resource='backup_frequency'",
            [i64::try_from(siguiente.get()).map_err(|_| OwnerError::RevisionExhausted)?],
        )
        .map_err(|_| OwnerError::Persistence)?;
        tx.commit().map_err(|_| OwnerError::ResultUnknown)?;
        Ok(Commit::Applied(StoredSnapshot {
            sequence: siguiente,
            value: dias,
        }))
    }
}

/// Solo se construye tras abrir/migrar la base y recuperar si procedía.
pub fn nuevo(db: &Database) -> NbResult<RecursoFrecuencia> {
    let installation: String = db
        .connection()?
        .query_row(
            "SELECT value FROM app_metadata WHERE key='install_id'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| NbError::StorageFailure)?;
    let key = crate::capacidades_compartidas::Adaptador::FrecuenciaCopia.clave(installation)?;
    OwnedResource::new(key, Propietario::nuevo(db.clone())).map_err(error_recurso)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
pub struct RevisionCopia {
    pub epoch: String,
    #[ts(type = "number")]
    pub sequence: u64,
}

impl TryFrom<RevisionCopia> for Revision {
    type Error = NbError;
    fn try_from(value: RevisionCopia) -> NbResult<Self> {
        Ok(Self {
            epoch: Epoch::try_from(value.epoch).map_err(|_| NbError::Internal)?,
            sequence: Sequence::try_from(value.sequence).map_err(|_| NbError::Internal)?,
        })
    }
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct FrecuenciaCopia {
    pub cada_dias: u32,
    pub revision: RevisionCopia,
}

impl From<&Snapshot<u32>> for FrecuenciaCopia {
    fn from(snapshot: &Snapshot<u32>) -> Self {
        Self {
            cada_dias: snapshot.value,
            revision: RevisionCopia {
                epoch: String::from(snapshot.revision.epoch.clone()),
                sequence: snapshot.revision.sequence.get(),
            },
        }
    }
}

#[derive(Debug, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(tag = "resultado", content = "frecuencia", rename_all = "camelCase")]
pub enum CambioFrecuenciaCopia {
    Aplicado(FrecuenciaCopia),
    SinCambios(FrecuenciaCopia),
    Conflicto(FrecuenciaCopia),
}

pub fn consultar(recurso: &RecursoFrecuencia) -> NbResult<FrecuenciaCopia> {
    recurso
        .read()
        .map(|snapshot| FrecuenciaCopia::from(snapshot.as_ref()))
        .map_err(error_recurso)
}

pub fn cambiar(
    recurso: &RecursoFrecuencia,
    revision: RevisionCopia,
    dias: u32,
) -> NbResult<CambioFrecuenciaCopia> {
    match recurso
        .compare_and_set(&Revision::try_from(revision)?, dias)
        .map_err(error_recurso)?
    {
        ChangeResult::Applied(s) => Ok(CambioFrecuenciaCopia::Aplicado(FrecuenciaCopia::from(&s))),
        ChangeResult::Unchanged(s) => {
            Ok(CambioFrecuenciaCopia::SinCambios(FrecuenciaCopia::from(&s)))
        }
        ChangeResult::Conflict(s) => {
            Ok(CambioFrecuenciaCopia::Conflicto(FrecuenciaCopia::from(&s)))
        }
    }
}

pub fn error_propietario(error: OwnerError) -> NbError {
    error_recurso(ResourceError::from(error))
}

pub fn error_recurso(error: ResourceError) -> NbError {
    match error {
        ResourceError::Persistence | ResourceError::ResultUnknown => NbError::StorageFailure,
        ResourceError::Unavailable | ResourceError::EntropyUnavailable => {
            NbError::ComponentUnavailable
        }
        _ => NbError::Internal,
    }
}

/// El recurso publica después del commit; el listener también recibe cambios del enlace local.
pub fn escuchar(app: tauri::AppHandle, recurso: RecursoFrecuencia) {
    tauri::async_runtime::spawn(async move {
        use tauri::Emitter;
        let observation = tauri::async_runtime::spawn_blocking(move || recurso.subscribe()).await;
        let Ok(Ok((initial, mut changes))) = observation else {
            return;
        };
        let _ = app.emit(
            "copia:frecuencia",
            Some(FrecuenciaCopia::from(initial.as_ref())),
        );
        while let Ok(event) = changes.next().await {
            let value = match event {
                nb_capability::ResourceEvent::Confirmed(snapshot) => {
                    Some(FrecuenciaCopia::from(snapshot.as_ref()))
                }
                nb_capability::ResourceEvent::Unavailable(_) => None,
            };
            let _ = app.emit("copia:frecuencia", value);
        }
    });
}

/// Se activa solo por el supervisor; stdout conserva sus registros normales.
pub fn iniciar_enlace_si_se_pidio(
    recurso: RecursoFrecuencia,
    bloqueo: Option<tokio::sync::watch::Receiver<bool>>,
) {
    if !std::env::args_os().any(|arg| arg == "--nb-hub") {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("enlace-hub".into())
        .spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            if runtime
                .block_on(servir_heredado(recurso, tokio::io::stdin(), bloqueo))
                .is_err()
            {
                tracing::warn!("el enlace local del Hub terminó sin completarse");
            }
            runtime.shutdown_background();
        });
}

async fn servir_heredado<R: tokio::io::AsyncRead + Unpin>(
    recurso: RecursoFrecuencia,
    supervisor: R,
    bloqueo: Option<tokio::sync::watch::Receiver<bool>>,
) -> Result<(), nb_capability::port::PortError> {
    if let Some(bloqueo) = bloqueo {
        if *bloqueo.borrow() {
            return Ok(());
        }
        nb_capability::port::serve_revocable(recurso, supervisor, bloqueo).await
    } else {
        nb_capability::port::serve(recurso, supervisor).await
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::db::migrations;

    fn base_migrada() -> Database {
        let dir = std::env::temp_dir().join(format!(
            "nbb-frec-{}",
            String::from(nb_protocol::local::new_session().unwrap())
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = Database::open(&dir.join("lib.sqlite")).unwrap();
        assert_eq!(db.schema_version().unwrap(), migrations::target_version());
        db
    }

    #[test]
    fn cas_es_atomico_y_detecta_conflictos() {
        let db = base_migrada();
        let recurso = nuevo(&db).unwrap();
        let inicial = consultar(&recurso).unwrap();
        assert_eq!(inicial.cada_dias, 0);

        let aplicado = cambiar(&recurso, inicial.revision.clone(), 7).unwrap();
        let nuevo_estado = match aplicado {
            CambioFrecuenciaCopia::Aplicado(s) => s,
            _ => panic!("se esperaba Aplicado"),
        };
        assert_eq!(nuevo_estado.cada_dias, 7);
        assert_eq!(
            nuevo_estado.revision.sequence,
            inicial.revision.sequence + 1
        );

        let conflicto = cambiar(&recurso, inicial.revision, 30).unwrap();
        assert!(matches!(conflicto, CambioFrecuenciaCopia::Conflicto(s) if s.cada_dias == 7));
        assert!(cambiar(&recurso, nuevo_estado.revision, 15).is_err());
    }
}
