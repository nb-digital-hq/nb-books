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

/// Módulos de NB Hub compilados en esta instalación y ámbitos de NB Mesh de NB Books.
#[tauri::command(async)]
pub fn suite_estado(state: State<'_, AppState>) -> NbResult<EstadoSuite> {
    let conn = state.db.connection()?;
    Ok(EstadoSuite {
        modulos: crate::suite::modulos(),
        ambitos: crate::suite::ambitos(),
        tablero: crate::suite::tablero::activo_en(&conn),
        carpeta_tablero: nb_suite::tablero::carpeta().is_some(),
    })
}

/// Estado de la integración con NB Hub para Ajustes → NB Hub.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct EstadoSuite {
    pub modulos: crate::suite::ModulosSuite,
    pub ambitos: Vec<String>,
    /// Si se publica en el tablero de NB Hub y se atiende Spotlight NB.
    pub tablero: bool,
    /// Si el sistema expone la carpeta del tablero.
    pub carpeta_tablero: bool,
}

/// Enciende o apaga la publicación en el tablero de NB Hub (persistente e inmediato).
#[tauri::command(async)]
pub fn suite_tablero(state: State<'_, AppState>, activo: bool) -> NbResult<EstadoSuite> {
    {
        let conn = state.db.connection()?;
        crate::settings::set(
            &conn,
            crate::settings::SettingKey::SuiteBoard,
            &crate::settings::SettingValue::Flag(activo),
        )?;
    }
    crate::suite::tablero::fijar_activo(activo);
    suite_estado(state)
}

/// Estado de la Llave Soberana para las copias cifradas.
///
/// Sin el módulo `copias` compilado responde `COMPONENT_UNAVAILABLE`, como pide el contrato
/// para un módulo ausente: la interfaz lo dice en vez de fallar.
#[tauri::command(async)]
pub fn suite_llave_estado() -> NbResult<LlaveSuite> {
    #[cfg(feature = "suite-copias")]
    {
        Ok(crate::suite::copias::estado())
    }
    #[cfg(not(feature = "suite-copias"))]
    {
        Err(NbError::ComponentUnavailable)
    }
}

#[cfg(feature = "suite-copias")]
type LlaveSuite = crate::suite::copias::EstadoLlave;
#[cfg(not(feature = "suite-copias"))]
type LlaveSuite = ();

/// Activa la Llave Soberana con su frase; opcionalmente la guarda en el llavero.
#[tauri::command(async)]
pub fn suite_llave_usar(frase: String, custodiar: bool) -> NbResult<LlaveSuite> {
    #[cfg(feature = "suite-copias")]
    {
        // BIP-39 compara palabras: espacios simples y minúsculas.
        let frase = frase
            .split_whitespace()
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
            .join(" ");
        crate::suite::copias::usar(&frase, custodiar)
    }
    #[cfg(not(feature = "suite-copias"))]
    {
        let _ = (frase, custodiar);
        Err(NbError::ComponentUnavailable)
    }
}

/// Descarga la llave y retira su custodia del llavero.
#[tauri::command(async)]
pub fn suite_llave_olvidar() -> NbResult<LlaveSuite> {
    #[cfg(feature = "suite-copias")]
    {
        crate::suite::copias::olvidar()
    }
    #[cfg(not(feature = "suite-copias"))]
    {
        Err(NbError::ComponentUnavailable)
    }
}

/// Restaura una copia `.nbbackup` de NB Books sobre una biblioteca vacía.
#[tauri::command(async)]
pub fn suite_copia_restaurar(state: State<'_, AppState>, path: String) -> NbResult<()> {
    #[cfg(feature = "suite-copias")]
    {
        let origen = Path::new(&path)
            .canonicalize()
            .map_err(|_| NbError::FileNotFound)?;
        if !origen.is_file() {
            return Err(NbError::FileNotFound);
        }
        let _ = std::fs::create_dir_all(&state.paths.cache);
        let temporal = state
            .paths
            .cache
            .join(format!(".restaurando-{}.json", std::process::id()));
        let exportacion = crate::suite::copias::descifrar(&origen, &temporal)?;
        let mut conn = state.db.connection()?;
        crate::portability::import(&mut conn, &exportacion)
    }
    #[cfg(not(feature = "suite-copias"))]
    {
        let _ = (state, path);
        Err(NbError::ComponentUnavailable)
    }
}

/// Ruta compartida de modelos de la suite y recomendaciones para este equipo.
#[tauri::command(async)]
pub fn suite_modelos(state: State<'_, AppState>) -> NbResult<ModelosSuite> {
    #[cfg(feature = "suite-modelos")]
    {
        Ok(crate::suite::modelos::estado(&state.carpeta_modelos))
    }
    #[cfg(not(feature = "suite-modelos"))]
    {
        let _ = state;
        Err(NbError::ComponentUnavailable)
    }
}

#[cfg(feature = "suite-modelos")]
type ModelosSuite = crate::suite::modelos::EstadoModelosSuite;
#[cfg(not(feature = "suite-modelos"))]
type ModelosSuite = ();

fn ruta_puentes(state: &AppState) -> std::path::PathBuf {
    state.paths.config.join(crate::suite::PREFERENCIAS_PUENTES)
}

fn dir_tablero() -> NbResult<std::path::PathBuf> {
    nb_suite::tablero::carpeta().ok_or(NbError::ComponentUnavailable)
}

/// Funciones entre apps de la suite y su meta de lectura diaria.
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../src/lib/bindings/")]
#[serde(rename_all = "camelCase")]
pub struct PuentesSuite {
    pub puentes: Vec<crate::suite::puentes::EstadoPuente>,
    pub meta_minutos: u32,
    pub compras: u32,
}

fn puentes_de(state: &AppState) -> NbResult<PuentesSuite> {
    let p = crate::suite::puentes::leer(&ruta_puentes(state));
    Ok(PuentesSuite {
        puentes: crate::suite::puentes::estado(&dir_tablero()?, &p),
        meta_minutos: p.meta_minutos,
        compras: u32::try_from(p.compras.len()).unwrap_or(u32::MAX),
    })
}

/// Estado de los puentes con NB SelfCare, NB Capital, NB Sound, NB Hub y NB Vault.
#[tauri::command(async)]
pub fn suite_puentes(state: State<'_, AppState>) -> NbResult<PuentesSuite> {
    puentes_de(&state)
}

/// Activa o desactiva un puente (solo si la otra app está presente).
#[tauri::command(async)]
pub fn suite_puente(
    state: State<'_, AppState>,
    id: String,
    activo: bool,
) -> NbResult<PuentesSuite> {
    let ruta = ruta_puentes(&state);
    let mut p = crate::suite::puentes::leer(&ruta);
    crate::suite::puentes::fijar(&dir_tablero()?, &mut p, &id, activo)?;
    crate::suite::puentes::guardar(&ruta, &p)?;
    puentes_de(&state)
}

/// Fija la meta diaria de minutos de lectura que se comparte con NB SelfCare (0 = sin meta).
#[tauri::command(async)]
pub fn suite_meta_lectura(state: State<'_, AppState>, minutos: u32) -> NbResult<PuentesSuite> {
    if minutos > 24 * 60 {
        return Err(NbError::PathNotAllowed);
    }
    let ruta = ruta_puentes(&state);
    let mut p = crate::suite::puentes::leer(&ruta);
    p.meta_minutos = minutos;
    crate::suite::puentes::guardar(&ruta, &p)?;
    puentes_de(&state)
}

/// Anota la compra de un libro como gasto para NB Capital.
#[tauri::command(async)]
pub fn suite_compra(
    state: State<'_, AppState>,
    compra: crate::suite::puentes::CompraLibro,
) -> NbResult<PuentesSuite> {
    let ruta = ruta_puentes(&state);
    let mut p = crate::suite::puentes::leer(&ruta);
    crate::suite::puentes::anotar_compra(&mut p, compra)?;
    crate::suite::puentes::guardar(&ruta, &p)?;
    puentes_de(&state)
}

/// Pone o pausa la música de lectura en NB Sound.
#[tauri::command(async)]
pub fn suite_musica(state: State<'_, AppState>) -> NbResult<()> {
    let p = crate::suite::puentes::leer(&ruta_puentes(&state));
    crate::suite::puentes::musica(&dir_tablero()?, &p)
}

/// Lecturas propuestas por los temas de salud de NB SelfCare (puente `lecturas`, opcional).
///
/// Cota: 16 temas como mucho y 5 libros por tema, fijados en `suite::puentes`.
#[tauri::command(async)]
pub fn suite_lecturas(
    state: State<'_, AppState>,
) -> NbResult<Vec<crate::suite::puentes::LecturaPorTema>> {
    let p = crate::suite::puentes::leer(&ruta_puentes(&state));
    let tablero = dir_tablero()?;
    let activo = crate::suite::puentes::estado(&tablero, &p)
        .iter()
        .any(|e| e.id == "lecturas" && e.activo);
    if !activo {
        return Err(NbError::ComponentUnavailable);
    }
    let dir = crate::suite::puentes::carpeta()
        .and_then(|c| c.parent().map(std::path::Path::to_path_buf))
        .ok_or(NbError::ComponentUnavailable)?;
    let temas = crate::suite::puentes::temas_selfcare(&dir);
    let conn = state.db.connection()?;
    crate::suite::puentes::lecturas(&conn, &temas)
}

/// Abre en NB Books una ruta interna `nb-books://…` (la misma vía que las órdenes del tablero).
#[tauri::command(async)]
pub fn suite_abrir_ruta(app: tauri::AppHandle, enlace: String) -> NbResult<()> {
    use tauri::Emitter;
    if !enlace.starts_with(crate::suite::tablero::ESQUEMA) || enlace.len() > 1024 {
        return Err(NbError::PathNotAllowed);
    }
    app.emit(
        "suite:peticion",
        crate::suite::tablero::Peticion::Abrir { ruta: Some(enlace) },
    )
    .map_err(|_| NbError::Internal)
}
