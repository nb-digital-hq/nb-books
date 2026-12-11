//! Comandos IPC del dominio `movil`.

use tauri::State;

use crate::error::NbResult;
use crate::events::DomainEvent;
use crate::settings::{self, SettingKey, SettingValue};
use crate::AppState;

/// Si el servidor del teléfono escucha, y dónde.
#[tauri::command(async)]
pub fn mobile_state(state: State<'_, AppState>) -> crate::movil::EstadoMovil {
    state.movil.estado()
}

/// Enciende o apaga el servidor del teléfono, y lo recuerda para el próximo
/// arranque.
///
/// # Errors
///
/// - [`NbError::ComponentUnavailable`] si no queda ningún puerto libre.
/// - [`NbError::StorageFailure`] si no se puede guardar la preferencia.
#[tauri::command(async)]
pub fn mobile_set_enabled(
    state: State<'_, AppState>,
    enabled: bool,
) -> NbResult<crate::movil::EstadoMovil> {
    if enabled {
        state.movil.encender()?;
    } else {
        state.movil.apagar();
    }
    let conn = state.db.connection()?;
    settings::set(
        &conn,
        SettingKey::MobileServer,
        &SettingValue::Flag(enabled),
    )?;
    state.bus.emit(DomainEvent::MobileDevicesChanged);
    Ok(state.movil.estado())
}

/// Un QR y un código nuevos para emparejar un teléfono. Enciende el servidor si
/// estaba apagado, porque emparejar sin escuchar no tiene sentido.
///
/// # Errors
///
/// Los de [`mobile_set_enabled`].
#[tauri::command(async)]
pub fn mobile_pair(state: State<'_, AppState>) -> NbResult<crate::movil::Emparejar> {
    let emparejar = state.movil.emparejar()?;
    let conn = state.db.connection()?;
    settings::set(&conn, SettingKey::MobileServer, &SettingValue::Flag(true))?;
    state.bus.emit(DomainEvent::MobileDevicesChanged);
    Ok(emparejar)
}

/// Los teléfonos emparejados.
///
/// Cota: [`crate::movil::repositorio::MAX_DISPOSITIVOS`].
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn mobile_devices(state: State<'_, AppState>) -> NbResult<Vec<crate::movil::Telefono>> {
    state.movil.telefonos()
}

/// Revoca un teléfono: deja de poder conectarse en ese momento.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si no se puede escribir.
#[tauri::command(async)]
pub fn mobile_revoke(state: State<'_, AppState>, id: String) -> NbResult<()> {
    state.movil.revocar(&id)
}

/// Corta Leer en el PC: ningún teléfono maneja el lector hasta que vuelva a
/// pedirlo.
#[tauri::command(async)]
pub fn mobile_release_control(state: State<'_, AppState>) {
    state.movil.cortar_control();
}
