//! Coordinación dentro de la aplicación propietaria. No accede a bases ni valida dominio.

#[cfg(all(feature = "local", any(unix, windows)))]
/// Adaptadores que se ejecutan en la app propietaria y publican solo estados confirmados. Módulo port.
pub mod port;

#[cfg(all(feature = "attachment", any(unix, windows)))]
/// Adaptadores que se ejecutan en la app propietaria y publican solo estados confirmados. Módulo attachment.
pub mod attachment;

/// Adaptadores que se ejecutan en la app propietaria y publican solo estados confirmados. Módulo infrastructure.
pub mod infrastructure;

use std::sync::{Arc, Mutex, MutexGuard};

use nb_protocol::capability::{
    ChangeResult, Epoch, ResourceError, ResourceKey, Revision, Sequence, Snapshot,
};
use tokio::sync::watch;

/// La aplicación obtiene valor y secuencia de una lectura consistente de su almacenamiento.
pub struct StoredSnapshot<V> {
    pub sequence: Sequence,
    pub value: V,
}

/// Resultado de la transacción propietaria, incluido el caso sin cambios.
pub enum Commit<V> {
    Applied(StoredSnapshot<V>),
    Unchanged(StoredSnapshot<V>),
    Conflict(StoredSnapshot<V>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Fallos del adaptador propietario que el recurso convierte a códigos compartidos.
pub enum OwnerError {
    InvalidInput,
    Persistence,
    ResultUnknown,
    Unavailable,
    RevisionExhausted,
}

impl From<OwnerError> for ResourceError {
    fn from(error: OwnerError) -> Self {
        match error {
            OwnerError::InvalidInput => Self::InvalidInput,
            OwnerError::Persistence => Self::Persistence,
            OwnerError::ResultUnknown => Self::ResultUnknown,
            OwnerError::Unavailable => Self::Unavailable,
            OwnerError::RevisionExhausted => Self::RevisionExhausted,
        }
    }
}

/// Implementado en la app. `compare_and_set` debe comprobar y persistir en una transacción.
/// Ejecutar estos métodos síncronos en hilos de trabajo, fuera de la UI/event loop.
///
/// # Ejemplo
///
/// Adaptador mínimo en memoria: demuestra el contrato, no sustituye una transacción persistente.
/// ```
/// use nb_capability::{StateOwner, StoredSnapshot, Commit, OwnerError};
/// use nb_protocol::capability::Sequence;
/// struct Contador { secuencia: Sequence, valor: u64 }
/// impl StateOwner for Contador {
///     type Value = u64;
///     type Command = u64;
///     fn read(&mut self) -> Result<StoredSnapshot<u64>, OwnerError> {
///         Ok(StoredSnapshot { sequence: self.secuencia, value: self.valor })
///     }
///     fn compare_and_set(&mut self, esperada: Sequence, valor: u64)
///         -> Result<Commit<u64>, OwnerError> {
///         if esperada != self.secuencia { return Ok(Commit::Conflict(self.read()?)); }
///         self.secuencia = self.secuencia.checked_next().ok_or(OwnerError::RevisionExhausted)?;
///         self.valor = valor;
///         Ok(Commit::Applied(self.read()?))
///     }
/// }
/// let mut propietario = Contador { secuencia: Sequence::ZERO, valor: 0 };
/// assert_eq!(propietario.read().unwrap().value, 0);
/// ```
pub trait StateOwner: Send + 'static {
    /// Valor consistente que la app lee junto con su secuencia.
    type Value: Clone + PartialEq + Send + Sync + 'static;
    /// Comando que solo la app interpreta y valida.
    type Command;

    /// Lee valor y secuencia de un mismo estado propietario.
    ///
    /// # Errors
    ///
    /// Propaga fallo de persistencia o indisponibilidad sin devolver un estado supuesto.
    fn read(&mut self) -> Result<StoredSnapshot<Self::Value>, OwnerError>;
    /// Compara la secuencia y persiste el comando dentro de una única transacción de la app.
    ///
    /// # Errors
    ///
    /// Propaga fallos de validación/persistencia; un conflicto de revisión es `Commit::Conflict`.
    fn compare_and_set(
        &mut self,
        expected: Sequence,
        command: Self::Command,
    ) -> Result<Commit<Self::Value>, OwnerError>;
}

#[derive(Debug)]
/// Cambio confirmado o cierre del flujo observado por un consumidor.
pub enum ResourceEvent<V> {
    Confirmed(Arc<Snapshot<V>>),
    Unavailable(ResourceError),
}

impl<V> Clone for ResourceEvent<V> {
    fn clone(&self) -> Self {
        match self {
            Self::Confirmed(snapshot) => Self::Confirmed(snapshot.clone()),
            Self::Unavailable(error) => Self::Unavailable(*error),
        }
    }
}

/// Suscripción a revisiones del recurso, sin mantener una copia autoritativa del dominio.
pub struct Subscription<V> {
    receiver: watch::Receiver<ResourceEvent<V>>,
}

/// Instantánea inicial y suscripción obtenidas de forma coherente.
pub type Observation<V> = (Arc<Snapshot<V>>, Subscription<V>);

impl<V> Subscription<V> {
    /// Los cambios intermedios pueden agruparse. No es una cola de eventos de dominio.
    ///
    /// # Errors
    ///
    /// Propaga rechazo de autorización, revisión incompatible, cierre del puerto o fallo comunicado por el propietario.
    pub async fn next(&mut self) -> Result<ResourceEvent<V>, ResourceError> {
        self.receiver
            .changed()
            .await
            .map_err(|_| ResourceError::Unavailable)?;
        Ok(self.receiver.borrow_and_update().clone())
    }

    ///
    /// # Errors
    ///
    /// Propaga rechazo de autorización, revisión incompatible, cierre del puerto o fallo comunicado por el propietario.
    pub fn has_changed(&self) -> Result<bool, ResourceError> {
        self.receiver
            .has_changed()
            .map_err(|_| ResourceError::Unavailable)
    }
}

struct Inner<O: StateOwner> {
    owner: O,
    current: Arc<Snapshot<O::Value>>,
    events: watch::Sender<ResourceEvent<O::Value>>,
    unavailable: bool,
    faulted: bool,
}

/// Un recurso por instancia de autoridad; compartir clones entre todos sus escritores locales.
pub struct OwnedResource<O: StateOwner> {
    inner: Arc<Mutex<Inner<O>>>,
}

impl<O: StateOwner> Clone for OwnedResource<O> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<O: StateOwner> OwnedResource<O> {
    ///
    /// # Errors
    ///
    /// Propaga rechazo de autorización, revisión incompatible, cierre del puerto o fallo comunicado por el propietario.
    pub fn new(key: ResourceKey, mut owner: O) -> Result<Self, ResourceError> {
        let stored = owner.read().map_err(ResourceError::from)?;
        let current = Arc::new(Snapshot {
            key,
            revision: Revision {
                epoch: new_epoch()?,
                sequence: stored.sequence,
            },
            value: stored.value,
        });
        let (events, _) = watch::channel(ResourceEvent::Confirmed(current.clone()));
        Ok(Self {
            inner: Arc::new(Mutex::new(Inner {
                owner,
                current,
                events,
                unavailable: false,
                faulted: false,
            })),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Inner<O>>, ResourceError> {
        self.inner
            .lock()
            .map_err(|_| ResourceError::Synchronization)
    }

    ///
    /// # Errors
    ///
    /// Propaga rechazo de autorización, revisión incompatible, cierre del puerto o fallo comunicado por el propietario.
    pub fn read(&self) -> Result<Arc<Snapshot<O::Value>>, ResourceError> {
        let mut inner = self.lock()?;
        inner.refresh()?;
        Ok(inner.current.clone())
    }

    /// Captura y receptor se establecen bajo la misma exclusión que las publicaciones.
    ///
    /// # Errors
    ///
    /// Propaga rechazo de autorización, revisión incompatible, cierre del puerto o fallo comunicado por el propietario.
    pub fn subscribe(&self) -> Result<Observation<O::Value>, ResourceError> {
        let mut inner = self.lock()?;
        inner.refresh()?;
        Ok((
            inner.current.clone(),
            Subscription {
                receiver: inner.events.subscribe(),
            },
        ))
    }

    ///
    /// # Errors
    ///
    /// Propaga fallos del propietario o de exclusión; una revisión en conflicto se devuelve como resultado de dominio.
    pub fn compare_and_set(
        &self,
        expected: &Revision,
        command: O::Command,
    ) -> Result<ChangeResult<O::Value>, ResourceError> {
        let mut inner = self.lock()?;
        inner.refresh()?;
        if &inner.current.revision != expected {
            return Ok(ChangeResult::Conflict((*inner.current).clone()));
        }
        let result = inner.owner.compare_and_set(expected.sequence, command);
        match result {
            Ok(Commit::Applied(stored)) => {
                if stored.sequence <= expected.sequence {
                    return Err(inner.contract_failure());
                }
                inner.accept(stored)?;
                Ok(ChangeResult::Applied((*inner.current).clone()))
            }
            Ok(Commit::Unchanged(stored)) => {
                if stored.sequence != expected.sequence || stored.value != inner.current.value {
                    return Err(inner.contract_failure());
                }
                inner.accept(stored)?;
                Ok(ChangeResult::Unchanged((*inner.current).clone()))
            }
            Ok(Commit::Conflict(stored)) => {
                if stored.sequence <= expected.sequence {
                    return Err(inner.contract_failure());
                }
                inner.accept(stored)?;
                Ok(ChangeResult::Conflict((*inner.current).clone()))
            }
            Err(error) => Err(inner.owner_failure(error)),
        }
    }

    /// Usar al reabrir tras restauración: una época nueva invalida todas las revisiones antiguas.
    ///
    /// # Errors
    ///
    /// Propaga rechazo de autorización, revisión incompatible, cierre del puerto o fallo comunicado por el propietario.
    pub fn reinitialize(&self, mut owner: O) -> Result<Arc<Snapshot<O::Value>>, ResourceError> {
        let mut inner = self.lock()?;
        let stored = owner.read().map_err(ResourceError::from)?;
        let epoch = new_epoch()?;
        let current = Arc::new(Snapshot {
            key: inner.current.key.clone(),
            revision: Revision {
                epoch,
                sequence: stored.sequence,
            },
            value: stored.value,
        });
        inner.owner = owner;
        inner.current = current.clone();
        inner.unavailable = false;
        inner.faulted = false;
        inner
            .events
            .send_replace(ResourceEvent::Confirmed(current.clone()));
        Ok(current)
    }
}

impl<O: StateOwner> Inner<O> {
    fn refresh(&mut self) -> Result<(), ResourceError> {
        if self.faulted {
            return Err(ResourceError::OwnerContractViolation);
        }
        match self.owner.read() {
            Ok(stored) => self.accept(stored),
            Err(error) => Err(self.owner_failure(error)),
        }
    }

    fn accept(&mut self, stored: StoredSnapshot<O::Value>) -> Result<(), ResourceError> {
        let previous = self.current.revision.sequence;
        if stored.sequence < previous
            || (stored.sequence == previous && stored.value != self.current.value)
        {
            return Err(self.contract_failure());
        }
        if stored.sequence != previous || self.unavailable {
            self.current = Arc::new(Snapshot {
                key: self.current.key.clone(),
                revision: Revision {
                    epoch: self.current.revision.epoch.clone(),
                    sequence: stored.sequence,
                },
                value: stored.value,
            });
            self.unavailable = false;
            self.events
                .send_replace(ResourceEvent::Confirmed(self.current.clone()));
        }
        Ok(())
    }

    fn contract_failure(&mut self) -> ResourceError {
        self.faulted = true;
        self.unavailable = true;
        self.events.send_replace(ResourceEvent::Unavailable(
            ResourceError::OwnerContractViolation,
        ));
        ResourceError::OwnerContractViolation
    }

    fn owner_failure(&mut self, error: OwnerError) -> ResourceError {
        let error = ResourceError::from(error);
        if error != ResourceError::InvalidInput {
            self.unavailable = true;
            self.events.send_replace(ResourceEvent::Unavailable(error));
        }
        error
    }
}

fn new_epoch() -> Result<Epoch, ResourceError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| ResourceError::EntropyUnavailable)?;
    let mut encoded = String::with_capacity(32);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for byte in bytes {
        encoded.push(HEX[(byte >> 4) as usize] as char);
        encoded.push(HEX[(byte & 15) as usize] as char);
    }
    Epoch::try_from(encoded).map_err(|_| ResourceError::EntropyUnavailable)
}
