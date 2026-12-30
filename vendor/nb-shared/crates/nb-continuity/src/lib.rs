//! Continuidad entre dispositivos de la suite NB Digital sobre NB Mesh.
//!
//! Módulo removible: define el vocabulario ([`Mensaje`]), la transferencia de archivos
//! ([`archivos`]), los comandos remotos ([`comandos`]) y, con la característica `entrada`,
//! la inyección de ratón y teclado por sistema (`entrada`). No abre red por sí mismo:
//! los mensajes viajan dentro de `Wire::Data` de NB Mesh con el ámbito de cada tipo.

/// Transferencia de archivos por bloques con verificación SHA-256.
pub mod archivos;
/// Registro de comandos remotos sin shell.
pub mod comandos;
/// Control remoto de ratón y teclado multi-SO.
#[cfg(feature = "entrada")]
pub mod entrada;
mod mensajes;

pub use mensajes::{
    AGENDA_EVENTOS_MAX, AGENDA_MAX, APPS_DICTADO, AccionMedios, Boton, ComandoPublico, Contacto,
    EntradaFs, EstadoLlamada, HiloSms, Mensaje, MensajeSms, Modificador, SALDOS_MAX, Tecla,
    VERSION, numero_valido, ruta_valida, url_valida,
};

/// Errores estables de continuidad; el texto es un código para la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("CONTINUITY_INVALID")]
    Invalido,
    #[error("CONTINUITY_SCOPE")]
    Ambito,
    #[error("CONTINUITY_FILE")]
    Archivo,
    #[error("CONTINUITY_INTEGRITY")]
    Integridad,
    #[error("CONTINUITY_LIMIT")]
    Limite,
    #[error("CONTINUITY_NOT_FOUND")]
    NoEncontrado,
    #[error("CONTINUITY_SYSTEM")]
    Sistema,
    #[error("INPUT_UNAVAILABLE")]
    EntradaNoDisponible,
    #[error("INPUT_PERMISSION")]
    EntradaPermiso,
    #[error("INPUT_TEXT_LAYOUT")]
    EntradaTexto,
}

/// Resultado de continuidad.
pub type Result<T> = std::result::Result<T, Error>;

/// Módulos de continuidad que este binario incluye, para anunciarlos en `Hello`.
pub fn modulos() -> Vec<String> {
    let mut m: Vec<String> = [
        "clipboard",
        "files",
        "notifications",
        "media",
        "find",
        "battery",
        "commands",
        "links",
        "dictation",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    if cfg!(feature = "entrada") {
        m.push("input".into());
    }
    m
}

#[cfg(test)]
mod tests;
