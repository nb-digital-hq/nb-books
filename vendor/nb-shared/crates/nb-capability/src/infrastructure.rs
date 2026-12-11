//! Puertos de las apps: la propiedad y la transacción SQLite permanecen en el adaptador.
pub use nb_protocol::infrastructure::{BackupManifest, Estimate, EstimateInput, ExportKind};
/// Una exportación consistente y cerrada por la app, nunca una ruta a su base activa.
pub struct ExportedBackup {
    pub manifest: BackupManifest,
    pub file: std::fs::File,
}
/// Frontera de exportación y restauración transaccional que implementa cada app propietaria.
pub trait BackupOwnerPort {
    /// Fallo tipado del adaptador, sin rutas ni datos privados en su representación.
    type Error;
    /// Genera una exportación consistente sin entregar la ruta de la base activa.
    ///
    /// # Errors
    ///
    /// Devuelve el error del adaptador si faltan permiso, recurso o precondiciones del propietario.
    fn export(
        &self,
        kind: ExportKind,
        base_sha256: Option<&str>,
    ) -> Result<ExportedBackup, Self::Error>;
    /// La app valida versión/base, restaura de forma transaccional y confirma su revisión.
    /// Importa la exportación verificada con comparación de revisión y transacción propia.
    ///
    /// # Errors
    ///
    /// Devuelve el error del adaptador si faltan permiso, recurso o precondiciones del propietario.
    fn restore_verified(&self, export: ExportedBackup) -> Result<(), Self::Error>;
}
/// Consulta de requisitos y acceso de solo lectura a modelos verificados del hub.
pub trait SharedModelPort {
    /// Declaración versionada de IDs y runtimes que la app realmente consume.
    fn requirements(&self) -> nb_protocol::infrastructure::ApplicationModelRequirements;
    /// Fallo tipado del adaptador, sin rutas ni datos privados en su representación.
    type Error;
    /// La app renueva antes de 60 s y mantiene el descriptor abierto mientras lo consume.
    /// Abre la referencia verificada conservando descriptor y renovación del lease.
    ///
    /// # Errors
    ///
    /// Devuelve el error del adaptador si faltan permiso, recurso o precondiciones del propietario.
    fn open_verified(&self, model_id: &str) -> Result<std::fs::File, Self::Error>;
}
/// Estimación de infraestructura opcional sin trasladar reglas de la app al hub.
pub trait OptionalInfrastructurePort {
    /// Fallo tipado del adaptador, sin rutas ni datos privados en su representación.
    type Error;
    /// Consulta únicamente una estimación del ámbito propio antes de cualquier consentimiento.
    ///
    /// # Errors
    ///
    /// Devuelve el error del adaptador si faltan permiso, recurso o precondiciones del propietario.
    fn estimate(&self, input: EstimateInput) -> Result<Estimate, Self::Error>;
}
