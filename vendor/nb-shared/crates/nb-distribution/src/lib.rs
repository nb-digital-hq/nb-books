//! Distribución autenticada; datos y reglas de dominio permanecen en cada aplicación.
mod apps;
pub use apps::managed_apps;
mod catalog;
#[cfg(target_os = "linux")]
mod directory;
mod download;
mod hub_release;
#[cfg(target_os = "linux")]
mod installation;
mod metadata;
pub use hub_release::{HubRelease, verify_hub_release};
#[cfg(target_os = "linux")]
mod preparation;
#[cfg(target_os = "linux")]
pub use preparation::PreparationStore;
mod store;
#[cfg(target_os = "linux")]
pub use installation::{InstallationStore, olvidar_verificaciones};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
/// Estado comprobado del gestor; descargar un paquete no significa tenerlo instalado.
pub enum InstallationState {
    Absent,
    Installed {
        version: String,
        artifact_id: String,
    },
    Corrupt {
        version: String,
        artifact_id: String,
    },
}

pub use catalog::{Artifact, Catalog};
pub use download::{Downloader, Progress};
#[cfg(target_os = "linux")]
pub use metadata::MetadataStore;
pub use metadata::{
    ArtifactReference, MetadataInfo, OwnerCatalog, verify_books_catalog, verify_owner_catalog,
    verify_selfcare_catalog, verify_sound_catalog,
};
pub use store::{Cache, CacheState};
pub use tokio_util::sync::CancellationToken;

#[derive(Debug, thiserror::Error)]
/// Rechazos estables de catálogo, integridad, persistencia e instalación administrada.
pub enum Error {
    #[error("HUB_RELEASE_INVALID")]
    HubRelease,
    #[error("PACKAGE_CATALOG_INVALID")]
    Catalog,
    #[error("PACKAGE_METADATA_INVALID")]
    Metadata,
    #[error("PACKAGE_METADATA_EXPIRED")]
    MetadataExpired,
    #[error("PACKAGE_METADATA_ROLLBACK")]
    MetadataRollback,
    #[error("PACKAGE_METADATA_LIMIT")]
    MetadataLimit,
    #[error("PACKAGE_PREPARATION_INVALID")]
    Preparation,
    #[error("PACKAGE_UNKNOWN")]
    Unknown,
    #[error("PACKAGE_CACHE_UNSAFE")]
    UnsafeCache,
    #[error("PACKAGE_CACHE_BUSY")]
    Busy,
    #[error("PACKAGE_IO_FAILED")]
    Io,
    #[error("PACKAGE_NETWORK_FAILED")]
    Network,
    #[error("PACKAGE_HTTP_INVALID")]
    Http,
    #[error("PACKAGE_INTEGRITY_FAILED")]
    Integrity,
    #[error("PACKAGE_PAUSED")]
    Paused,
    #[error("INSTALLATION_UNSUPPORTED")]
    UnsupportedInstallation,
    #[error("INSTALLATION_IN_USE")]
    InstallationInUse,
    #[error("INSTALLATION_RECORD_INVALID")]
    InvalidInstallation,
    #[error("INSTALLATION_DOWNGRADE_REJECTED")]
    Downgrade,
    #[error("INSTALLATION_ARCHIVE_UNSAFE")]
    UnsafeArchive,
}
/// Resultado de distribución que conserva la distinción entre pausa, corrupción y ausencia.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;
