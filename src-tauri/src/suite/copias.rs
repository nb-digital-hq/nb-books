//! Copias automáticas cifradas `.nbbackup` con la Llave Soberana (módulo `copias` de NB Hub).
//!
//! Contrato `integracion-suite.md` § «Copias automáticas» y `respaldos.md`: la exportación
//! portable de la biblioteca se cifra con [`nb_suite::nb_backup::automatico::ejecutar`], que
//! nombra la copia `nb.books-AAAAMMDDTHHMMSSZ.nbbackup` y rota las antiguas. La frecuencia sigue
//! siendo la misma que ya se comparte con NB Hub por el vínculo local.
//!
//! La Llave Soberana es la frase BIP-39 que la persona ya tiene de NB Hub. NB Books no puede
//! leer la custodia de NB Hub (es su cuenta del llavero), así que se escribe aquí una vez y,
//! si se pide, se guarda en el llavero del sistema bajo una cuenta propia de NB Books. Nunca
//! va a la base, a preferencias ni a los registros. Sin llave, las copias siguen siendo
//! `.nbbooks` portables como siempre.
//!
//! Desde el contrato 1.1 cerrado, la vía preferida es la **clave de app** que NB Hub entrega con
//! `backup_app_key {app: "nb.books"}` por el canal local de apps (HKDF de la Llave Soberana con
//! el id de la app): no hay que escribir la frase. Se custodia con `ClaveApp::guardar` (servicio
//! de llavero `NB Backup App v1`, cuenta `nb.books`) y se carga sola al arrancar, aunque NB Hub
//! no esté. La frase manual sigue como respaldo cuando NB Hub no está o tiene la llave
//! bloqueada. Cifrar usa la clave de app si existe; descifrar prueba las dos.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use nb_suite::nb_backup::{self, automatico, ClaveApp, SovereignKey};
use serde::Serialize;
use sha2::{Digest, Sha256};
use ts_rs::TS;

use super::APP;
use crate::error::{NbError, NbResult};

/// Copias cifradas conservadas en la carpeta elegida.
pub const CONSERVAR: u16 = 3;

static LLAVE: Mutex<Option<SovereignKey>> = Mutex::new(None);
/// Clave de copias derivada para NB Books que entrega NB Hub (preferida sobre la frase).
static CLAVE_APP: Mutex<Option<SovereignKey>> = Mutex::new(None);

/// Cuenta del llavero de NB Books para la custodia de la llave (64 hexadecimales, como
/// exige `nb-backup`). Distinta de la de NB Hub: cada app retira su custodia por separado.
#[must_use]
pub fn cuenta() -> String {
    let h = Sha256::digest(b"nb.books/nbbackup-custodia-v1");
    h.iter().fold(String::with_capacity(64), |mut s, b| {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Estado visible de la llave. Nunca incluye la frase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoLlave {
    /// Hay una llave cargada en esta sesión: las copias automáticas salen cifradas.
    pub cargada: bool,
    /// La llave está guardada en el llavero del sistema y se carga sola al arrancar.
    pub custodiada: bool,
    /// Hay clave de app entregada por NB Hub (no hace falta la frase).
    pub de_hub: bool,
}

fn custodiada() -> bool {
    SovereignKey::load(&cuenta()).is_ok()
}

/// Carga la custodia del llavero al arrancar, si existe. Sin llavero no pasa nada.
pub fn cargar_custodia() {
    if let Ok(c) = ClaveApp::cargar(APP) {
        if c.app() == APP {
            if let Ok(mut g) = CLAVE_APP.lock() {
                *g = Some(c.llave());
            }
        }
    }
    if let Ok(k) = SovereignKey::load(&cuenta()) {
        if let Ok(mut g) = LLAVE.lock() {
            *g = Some(k);
        }
    }
}

/// Estado actual.
#[must_use]
pub fn estado() -> EstadoLlave {
    EstadoLlave {
        cargada: hay_llave(),
        custodiada: custodiada(),
        de_hub: CLAVE_APP.lock().is_ok_and(|g| g.is_some()),
    }
}

/// Activa la llave con su frase y, si se pide, la deja en el llavero.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si la frase no es una frase BIP-39 válida;
/// [`NbError::ComponentUnavailable`] si se pidió custodia y el llavero no responde.
pub fn usar(frase: &str, custodiar: bool) -> NbResult<EstadoLlave> {
    let k = SovereignKey::parse(frase).map_err(|_| NbError::PathNotAllowed)?;
    if custodiar {
        k.store(&cuenta())
            .map_err(|_| NbError::ComponentUnavailable)?;
    }
    *LLAVE.lock().map_err(|_| NbError::Internal)? = Some(k);
    Ok(estado())
}

/// Descarga la llave de la sesión y retira su custodia.
///
/// # Errors
///
/// [`NbError::ComponentUnavailable`] si el llavero no permite retirarla.
pub fn olvidar() -> NbResult<EstadoLlave> {
    *LLAVE.lock().map_err(|_| NbError::Internal)? = None;
    *CLAVE_APP.lock().map_err(|_| NbError::Internal)? = None;
    SovereignKey::forget(&cuenta()).map_err(|_| NbError::ComponentUnavailable)?;
    ClaveApp::olvidar(APP).map_err(|_| NbError::ComponentUnavailable)?;
    Ok(estado())
}

/// Si ya hay clave de app entregada por NB Hub.
#[must_use]
pub fn tiene_clave_app() -> bool {
    CLAVE_APP.lock().is_ok_and(|g| g.is_some())
}

/// Si hay llave para cifrar.
#[must_use]
pub fn hay_llave() -> bool {
    LLAVE.lock().is_ok_and(|g| g.is_some()) || CLAVE_APP.lock().is_ok_and(|g| g.is_some())
}

/// Resultado de pedir la clave de copias a NB Hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeHub {
    /// Clave recibida, custodiada y en uso.
    Guardada,
    /// La Llave Soberana está bloqueada o no existe en NB Hub: se reintenta más tarde y la
    /// frase manual sigue valiendo.
    NoDisponible,
}

/// Convierte la respuesta de `backup_app_key` en la [`ClaveApp`] de NB Books.
///
/// # Errors
///
/// [`NbError::PathNotAllowed`] si la clave es de otra app o no es hexadecimal de 32 bytes;
/// [`NbError::ComponentUnavailable`] ante una respuesta que no es de esta operación.
pub fn aceptar_de_hub(respuesta: &nb_protocol::ResultData) -> NbResult<Option<ClaveApp>> {
    match respuesta {
        nb_protocol::ResultData::BackupAppKey { app, key } => {
            if app != APP {
                return Err(NbError::PathNotAllowed);
            }
            ClaveApp::from_hex(APP, key.0.as_str())
                .map(Some)
                .map_err(|_| NbError::PathNotAllowed)
        }
        nb_protocol::ResultData::BackupKeyUnavailable => Ok(None),
        _ => Err(NbError::ComponentUnavailable),
    }
}

/// Pide `backup_app_key` por un cliente autenticado del canal local de apps de NB Hub, la
/// custodia en el llavero (si lo hay) y la deja en uso.
///
/// # Errors
///
/// [`NbError::ComponentUnavailable`] si el canal falla; los de [`aceptar_de_hub`].
pub async fn pedir_a_hub<R, W>(cliente: &mut nb_protocol::client::Client<R, W>) -> NbResult<DeHub>
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let r = cliente
        .call(nb_protocol::Operation::BackupAppKey {
            app: APP.to_owned(),
        })
        .await
        .map_err(|_| NbError::ComponentUnavailable)?;
    let Some(clave) = aceptar_de_hub(&r)? else {
        return Ok(DeHub::NoDisponible);
    };
    if clave.guardar(APP).is_err() {
        tracing::info!("clave de app sin llavero: solo en esta sesión");
    }
    *CLAVE_APP.lock().map_err(|_| NbError::Internal)? = Some(clave.llave());
    Ok(DeHub::Guardada)
}

fn frecuencia(dias: u32) -> automatico::Frecuencia {
    match dias {
        1 => automatico::Frecuencia::Diaria,
        7 => automatico::Frecuencia::Semanal,
        30 => automatico::Frecuencia::Mensual,
        _ => automatico::Frecuencia::Desactivada,
    }
}

/// Cifra una exportación ya escrita en `plano` dentro de `destino` y rota las antiguas.
///
/// Devuelve la ruta de la copia, o `None` si no hay llave cargada.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si `nb-backup` no puede crear la copia.
pub fn cifrar(
    plano: &Path,
    destino: &Path,
    cada_dias: u32,
    ahora: u64,
) -> NbResult<Option<PathBuf>> {
    let de_app = CLAVE_APP.lock().map_err(|_| NbError::Internal)?.clone();
    let manual = LLAVE.lock().map_err(|_| NbError::Internal)?.clone();
    let Some(llave) = de_app.or(manual) else {
        return Ok(None);
    };
    let llave = &llave;
    let politica = automatico::Politica {
        app: APP.to_owned(),
        frecuencia: frecuencia(cada_dias),
        destino: destino.to_path_buf(),
        conservar: CONSERVAR,
    };
    // La decisión de si toca ya la tomó quien llama, con su propia marca; aquí se cifra.
    match automatico::ejecutar(llave, &politica, plano, ahora, None) {
        Ok(Some((ruta, _))) => Ok(Some(ruta)),
        Ok(None) => Ok(None),
        Err(e) => {
            tracing::warn!(error = %e, "no se pudo cifrar la copia automática");
            Err(NbError::StorageFailure)
        }
    }
}

/// Descifra una copia `.nbbackup` de NB Books y devuelve la exportación portable.
///
/// # Errors
///
/// [`NbError::ComponentUnavailable`] sin llave; [`NbError::DocumentCorrupted`] si la copia
/// no se autentica, no es de NB Books o no contiene una exportación válida.
pub fn descifrar(origen: &Path, temporal: &Path) -> NbResult<crate::portability::Export> {
    let llaves: Vec<SovereignKey> = [
        CLAVE_APP.lock().map_err(|_| NbError::Internal)?.clone(),
        LLAVE.lock().map_err(|_| NbError::Internal)?.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    if llaves.is_empty() {
        return Err(NbError::ComponentUnavailable);
    }
    let _ = std::fs::remove_file(temporal);
    let resultado = (|| {
        let manifiesto = llaves
            .iter()
            .find_map(|llave| {
                let _ = std::fs::remove_file(temporal);
                nb_backup::restore(llave, origen, temporal).ok()
            })
            .ok_or(NbError::DocumentCorrupted)?;
        if manifiesto.app != APP {
            return Err(NbError::DocumentCorrupted);
        }
        let bytes = std::fs::read(temporal).map_err(|_| NbError::StorageFailure)?;
        serde_json::from_slice(&bytes).map_err(|_| NbError::DocumentCorrupted)
    })();
    let _ = std::fs::remove_file(temporal);
    resultado
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[tokio::test]
    async fn la_clave_de_app_de_nb_hub_se_acepta_y_la_de_otra_app_no() {
        use nb_protocol::infrastructure::Secret;
        use nb_protocol::ResultData;
        let hex = "ab".repeat(32);
        let mia = ResultData::BackupAppKey {
            app: APP.to_owned(),
            key: Secret(hex.clone().into()),
        };
        assert!(aceptar_de_hub(&mia).unwrap().is_some());
        let ajena = ResultData::BackupAppKey {
            app: "nb.sound".to_owned(),
            key: Secret(hex.into()),
        };
        assert!(aceptar_de_hub(&ajena).is_err());
        assert!(aceptar_de_hub(&ResultData::BackupKeyUnavailable)
            .unwrap()
            .is_none());
        assert!(aceptar_de_hub(&ResultData::Pong).is_err());
    }

    #[tokio::test]
    async fn pedir_a_hub_con_la_llave_bloqueada_no_cambia_nada() {
        use nb_protocol::{Operation, ResultData};
        let (mut cliente, hub) = super::super::mesh::pruebas::hub_simulado(|op| match op {
            Operation::BackupAppKey { app } if app == APP => ResultData::BackupKeyUnavailable,
            _ => ResultData::Pong,
        })
        .await;
        assert_eq!(
            pedir_a_hub(&mut cliente).await.unwrap(),
            DeHub::NoDisponible
        );
        drop(cliente);
        assert_eq!(hub.await.unwrap().len(), 1);
    }

    const FRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

    #[test]
    fn la_cuenta_del_llavero_es_propia_y_valida_para_nb_backup() {
        let c = cuenta();
        assert_eq!(c.len(), 64);
        assert!(c.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn una_frase_invalida_se_rechaza_sin_cargar_nada() {
        assert_eq!(
            usar("no es una frase", false).unwrap_err(),
            NbError::PathNotAllowed
        );
    }

    #[test]
    fn cifrar_y_descifrar_conserva_la_exportacion_y_rota_las_antiguas() {
        let base = std::env::temp_dir().join(format!("nbb-nbbackup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        usar(FRASE, false).unwrap();
        let plano = base.join("plano.json");
        let export = serde_json::json!({"formatVersion": 1});
        std::fs::write(&plano, serde_json::to_vec(&export).unwrap()).unwrap();
        let mut ultimas = vec![];
        for i in 0..5_u64 {
            let r = cifrar(&plano, &base, 1, 1_766_300_000 + i * 86_400)
                .unwrap()
                .unwrap();
            assert!(r
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("nb.books-"));
            ultimas.push(r);
        }
        assert_eq!(
            automatico::existentes(&base, APP).len(),
            usize::from(CONSERVAR)
        );
        // La exportación de prueba no es una biblioteca completa: se comprueba el
        // descifrado con el contenedor directamente y el rechazo de lo que no encaja.
        let tmp = base.join("descifrado.json");
        let manifiesto = nb_backup::restore(
            &SovereignKey::parse(FRASE).unwrap(),
            ultimas.last().unwrap(),
            &tmp,
        )
        .unwrap();
        assert_eq!(manifiesto.app, "nb.books");
        assert_eq!(std::fs::read(&tmp).unwrap(), std::fs::read(&plano).unwrap());
        assert_eq!(
            descifrar(&plano, &base.join("x.json")).unwrap_err(),
            NbError::DocumentCorrupted
        );
        *LLAVE.lock().unwrap() = None;
        let _ = std::fs::remove_dir_all(base);
    }
}
