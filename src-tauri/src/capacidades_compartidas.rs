//! Registro cerrado de adaptadores reales de NB Books sobre nb-shared.
//!
//! Añadir una capacidad exige propietario, revisión y permiso propios. NB Cloud y NB Turbo
//! pertenecen exclusivamente a NB Hub: este registro nunca despacha su administración,
//! mutaciones ni el inicio de sincronizaciones remotas.

use crate::error::{NbError, NbResult};
use nb_protocol::capability::{Identifier, ResourceKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adaptador {
    FrecuenciaCopia,
}

/// Inventario único: solo se anuncian adaptadores con propietario implementado.
pub const ADAPTADORES: [Adaptador; 1] = [Adaptador::FrecuenciaCopia];

impl Adaptador {
    pub fn clave(self, instalacion: String) -> NbResult<ResourceKey> {
        let id = |s: String| Identifier::try_from(s).map_err(|_| NbError::Internal);
        let (capacidad, recurso) = match self {
            Self::FrecuenciaCopia => ("backup.frequency", "schedule"),
        };
        Ok(ResourceKey {
            app_id: id("nb.books".into())?,
            installation_id: id(instalacion)?,
            capability_id: id(capacidad.into())?,
            major_version: std::num::NonZeroU16::MIN,
            resource_id: id(recurso.into())?,
        })
    }
}

/// Solo resuelve puertos implementados y su versión exacta, nunca nombres administrativos.
pub fn resolver(clave: &ResourceKey) -> NbResult<Adaptador> {
    for adaptador in ADAPTADORES {
        if adaptador.clave(String::from(clave.installation_id.clone()))? == *clave {
            return Ok(adaptador);
        }
    }
    Err(NbError::PathNotAllowed)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn registro_solo_admite_capacidades_reales_y_excluye_cloud_y_turbo() {
        let mut clave = Adaptador::FrecuenciaCopia.clave("fixture".into()).unwrap();
        assert_eq!(resolver(&clave).unwrap(), Adaptador::FrecuenciaCopia);
        for id in [
            "cloud",
            "turbo",
            "cloud.sync",
            "turbo.execute",
            "backup.restore",
            "appearance.theme",
        ] {
            clave.capability_id = id.to_owned().try_into().unwrap();
            assert_eq!(resolver(&clave), Err(NbError::PathNotAllowed));
        }
    }
}
