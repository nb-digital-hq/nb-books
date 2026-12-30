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

/// Si el cortafuegos del sistema deja llegar al teléfono. Solo comprueba: no
/// pide nada ni abre ventanas.
#[tauri::command(async)]
#[must_use]
pub fn mobile_firewall() -> crate::cortafuegos::PermisosRed {
    crate::cortafuegos::comprobar()
}

/// Pide al sistema, con su ventana de administrador, que deje llegar al
/// teléfono, y devuelve cómo quedó. Si se dice que no, se puede volver a pedir.
#[tauri::command(async)]
#[must_use]
pub fn mobile_firewall_allow() -> crate::cortafuegos::PermisosRed {
    let _ = crate::cortafuegos::pedir();
    crate::cortafuegos::comprobar()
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

/// El teléfono que va más adelante que este equipo en un libro, para ofrecer el
/// salto al abrirlo. Nada si ninguno lo está.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
#[tauri::command(async)]
pub fn mobile_position(
    state: State<'_, AppState>,
    edition_id: String,
) -> NbResult<Option<crate::movil::PosicionDeTelefono>> {
    crate::movil::repositorio::mas_adelante(&state.db, &edition_id)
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
