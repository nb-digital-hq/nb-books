//! Comandos IPC para la integración local con NB Hub y copias automáticas.

use std::path::Path;

use tauri::State;

use crate::copia_seguridad::{self, EstadoCopia};
use crate::enlace_hub::{self, EstadoEnlaceHub};
use crate::error::{NbError, NbResult};
use crate::frecuencia_compartida::{self, CambioFrecuenciaCopia, FrecuenciaCopia, RevisionCopia};
use crate::AppState;

/// Estado actual del enlace local con NB Hub y sus concesiones recordadas.
#[tauri::command(async)]
pub fn hub_estado(state: State<'_, AppState>) -> NbResult<EstadoEnlaceHub> {
    state.enlace_hub.estado()
}

/// Responde a una solicitud de acceso local en curso desde NB Hub.
#[tauri::command(async)]
pub async fn hub_responder(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: String,
    permitir: bool,
) -> NbResult<()> {
    let service = std::sync::Arc::clone(&state.enlace_hub);
    service.responder(&id, permitir).await?;
    enlace_hub::notificar(&app);
    Ok(())
}

/// Revoca todas las concesiones recordadas para NB Hub y cierra sesiones abiertas.
#[tauri::command(async)]
pub fn hub_revocar(app: tauri::AppHandle, state: State<'_, AppState>) -> NbResult<()> {
    state.enlace_hub.revocar()?;
    enlace_hub::notificar(&app);
    Ok(())
}

/// Permite que NB Hub vuelva a solicitar consentimiento tras una revocación previa.
#[tauri::command(async)]
pub fn hub_permitir_solicitudes(app: tauri::AppHandle, state: State<'_, AppState>) -> NbResult<()> {
    state.enlace_hub.permitir_solicitudes()?;
    enlace_hub::notificar(&app);
    Ok(())
}

/// Consulta la frecuencia de copias automáticas y su revisión compartida.
#[tauri::command(async)]
pub fn copia_frecuencia_estado(state: State<'_, AppState>) -> NbResult<FrecuenciaCopia> {
    let recurso = state
        .frecuencia_copia
        .as_ref()
        .ok_or(NbError::ComponentUnavailable)?;
    frecuencia_compartida::consultar(recurso)
}

/// Cambia la frecuencia de copias automáticas comparando la revisión compartida.
#[tauri::command(async)]
pub fn copia_frecuencia(
    state: State<'_, AppState>,
    revision: RevisionCopia,
    dias: u32,
) -> NbResult<CambioFrecuenciaCopia> {
    let recurso = state
        .frecuencia_copia
        .as_ref()
        .ok_or(NbError::ComponentUnavailable)?;
    frecuencia_compartida::cambiar(recurso, revision, dias)
}

/// Estado visible de las copias automáticas locales (frecuencia, carpeta y última fecha).
#[tauri::command(async)]
pub fn copia_estado(state: State<'_, AppState>) -> NbResult<EstadoCopia> {
    copia_seguridad::estado(&state.db, &state.paths)
}

/// Guarda la carpeta elegida para copias automáticas tras canonicalizar y acotar.
#[tauri::command(async)]
pub fn copia_elegir_carpeta(state: State<'_, AppState>, path: String) -> NbResult<EstadoCopia> {
    let carpeta = Path::new(&path)
        .canonicalize()
        .map_err(|_| NbError::PathNotAllowed)?;
    if let Ok(datos) = state.paths.data.canonicalize() {
        if carpeta.starts_with(&datos) {
            return Err(NbError::PathNotAllowed);
        }
    }
    copia_seguridad::fijar_carpeta(&state.db, &carpeta)?;
    copia_seguridad::estado(&state.db, &state.paths)
}
