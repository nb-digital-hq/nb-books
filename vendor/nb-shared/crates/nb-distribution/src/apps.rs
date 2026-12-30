//! Las aplicaciones cuya distribución conoce el Hub, con lo que las distingue.
//!
//! Cada una tiene su propietario, su repositorio, su clave editorial y la forma de
//! su paquete administrado. Nada de esto se acepta de la red: viaja en el binario
//! del Hub, igual que el índice incorporado (ADR-011).
use crate::catalog::ManagedLayout;

/// Un formato que el catálogo de una aplicación tiene que traer, y su nombre.
pub(crate) struct Formato {
    pub id: &'static str,
    pub platform: &'static str,
    pub architecture: &'static str,
    pub format: &'static str,
    pub filename: fn(&str) -> String,
}

/// Autoridad editorial y disposición administrada de una aplicación conocida.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) struct AppSpec {
    pub id: &'static str,
    pub repository: &'static str,
    /// Clave minisign del propietario, codificada como el campo `public_key`.
    /// Nula cuando la clave sale del índice incorporado (Sound).
    pub anchor: Option<&'static str>,
    pub catalog_url: &'static str,
    pub layout: ManagedLayout,
    /// Versión mínima cuyo `.tar.gz` declara el contrato administrado.
    pub managed_since: (u64, u64, u64),
    /// Carpeta raíz del `.tar.gz`, según la versión.
    pub root: fn(&str) -> String,
    /// Ejecutables que el contrato admite, relativos a la raíz.
    pub executables: &'static [&'static str],
    /// El que se abre.
    pub launch: &'static str,
    /// Lo que tiene que traer el paquete, relativo a la raíz.
    pub required: &'static [&'static str],
    /// Nombre del archivo con la preparación pendiente.
    pub preparation: &'static str,
    pub formats: &'static [Formato],
}

/// Identificador del propietario Sound dentro del registro de distribución.
pub(crate) const SOUND: AppSpec = AppSpec {
    id: "nb.sound",
    repository: "nb-digital-hq/nb-sound",
    anchor: None,
    catalog_url: "https://github.com/nb-digital-hq/nb-sound/releases/latest/download/hub-catalog.json",
    layout: ManagedLayout::SoundLinuxV1,
    managed_since: (1, 0, 0),
    root: |_| "usr".to_owned(),
    executables: &["bin/nb-sound", "bin/fpcalc"],
    launch: "bin/nb-sound",
    required: &[
        "bin/nb-sound",
        "bin/fpcalc",
        "lib/NB Sound/libonnxruntime.so",
        "lib/NB Sound/LICENSE",
        "lib/NB Sound/THIRD-PARTY-NOTICES.md",
        "share/applications/nb-sound.desktop|share/applications/NB Sound.desktop",
    ],
    preparation: "sound.preparation.json",
    formats: &[
        Formato {
            id: "sound-linux-x64-tar",
            platform: "linux",
            architecture: "x86_64",
            format: "tar-gz",
            filename: |v| format!("NB.Sound_{v}_amd64.tar.gz"),
        },
        Formato {
            id: "sound-linux-x64-appimage",
            platform: "linux",
            architecture: "x86_64",
            format: "appimage",
            filename: |v| format!("NB.Sound_{v}_amd64.AppImage"),
        },
        Formato {
            id: "sound-linux-x64-deb",
            platform: "linux",
            architecture: "x86_64",
            format: "deb",
            filename: |v| format!("NB.Sound_{v}_amd64.deb"),
        },
        Formato {
            id: "sound-linux-x64-rpm",
            platform: "linux",
            architecture: "x86_64",
            format: "rpm",
            filename: |v| format!("NB.Sound-{v}-1.x86_64.rpm"),
        },
        Formato {
            id: "sound-windows-x64-nsis",
            platform: "windows",
            architecture: "x86_64",
            format: "nsis",
            filename: |v| format!("NB.Sound_{v}_x64-setup.exe"),
        },
        Formato {
            id: "sound-windows-x64-msi",
            platform: "windows",
            architecture: "x86_64",
            format: "msi",
            filename: |v| format!("NB.Sound_{v}_x64_en-US.msi"),
        },
        Formato {
            id: "sound-macos-arm64-tar",
            platform: "macos",
            architecture: "aarch64",
            format: "app-tar-gz",
            filename: |_| "NB.Sound_aarch64.app.tar.gz".to_owned(),
        },
    ],
};

/// NB Books publica en Linux cuatro formatos firmados; el `.tar.gz` lleva las dos
/// ediciones del programa (universal y AVX2) y su motor de PDF con sus licencias.
pub(crate) const BOOKS: AppSpec = AppSpec {
    id: "nb.books",
    repository: "nb-digital-hq/nb-books",
    anchor: Some(include_str!("../../../distribution/books.pub")),
    catalog_url: "https://github.com/nb-digital-hq/nb-books/releases/latest/download/hub-catalog.json",
    layout: ManagedLayout::BooksLinuxV1,
    managed_since: (1, 0, 0),
    root: |v| format!("nb-books-{v}-linux-x86_64"),
    executables: &["bin/nb-books", "bin/nb-books-avx2"],
    launch: "bin/nb-books",
    required: &[
        "bin/nb-books",
        "bin/nb-books-avx2",
        "lib/NB Books/LICENSE",
        "lib/NB Books/NOTICE",
        "lib/NB Books/THIRD-PARTY-NOTICES.md",
        "share/applications/nb-books.desktop|share/applications/NB Books.desktop",
    ],
    preparation: "books.preparation.json",
    formats: &[
        Formato {
            id: "books-linux-x64-tar",
            platform: "linux",
            architecture: "x86_64",
            format: "tar-gz",
            filename: |v| format!("nb-books_{v}_linux-x86_64.tar.gz"),
        },
        Formato {
            id: "books-linux-x64-appimage",
            platform: "linux",
            architecture: "x86_64",
            format: "appimage",
            filename: |v| format!("nb-books_{v}_amd64.AppImage"),
        },
        Formato {
            id: "books-linux-x64-deb",
            platform: "linux",
            architecture: "x86_64",
            format: "deb",
            filename: |v| format!("nb-books_{v}_amd64.deb"),
        },
        Formato {
            id: "books-linux-x64-rpm",
            platform: "linux",
            architecture: "x86_64",
            format: "rpm",
            filename: |v| format!("nb-books-{v}-1.x86_64.rpm"),
        },
    ],
};

/// SelfCare conserva los registros de salud fuera del almacén de binarios.
pub(crate) const SELFCARE: AppSpec = AppSpec {
    id: "nb.selfcare",
    repository: "nb-digital-hq/nb-selfcare",
    anchor: Some(include_str!("../../../distribution/selfcare.pub")),
    catalog_url: "https://github.com/nb-digital-hq/nb-selfcare/releases/latest/download/hub-catalog.json",
    layout: ManagedLayout::SelfCareLinuxV1,
    managed_since: (1, 0, 0),
    root: |_| "usr".to_owned(),
    executables: &["bin/nb-selfcare"],
    launch: "bin/nb-selfcare",
    required: &[
        "bin/nb-selfcare",
        "lib/NB SelfCare/LICENSE",
        "lib/NB SelfCare/NOTICE",
        "lib/NB SelfCare/THIRD-PARTY-NOTICES.md",
        "share/applications/nb-selfcare.desktop|share/applications/NB SelfCare.desktop",
    ],
    preparation: "selfcare.preparation.json",
    formats: &[
        Formato {
            id: "selfcare-linux-x64-tar",
            platform: "linux",
            architecture: "x86_64",
            format: "tar-gz",
            filename: |v| format!("NB.SelfCare_{v}_amd64.tar.gz"),
        },
        Formato {
            id: "selfcare-linux-x64-appimage",
            platform: "linux",
            architecture: "x86_64",
            format: "appimage",
            filename: |v| format!("NB.SelfCare_{v}_amd64.AppImage"),
        },
        Formato {
            id: "selfcare-linux-x64-deb",
            platform: "linux",
            architecture: "x86_64",
            format: "deb",
            filename: |v| format!("NB.SelfCare_{v}_amd64.deb"),
        },
        Formato {
            id: "selfcare-linux-x64-rpm",
            platform: "linux",
            architecture: "x86_64",
            format: "rpm",
            filename: |v| format!("NB.SelfCare-{v}-1.x86_64.rpm"),
        },
    ],
};

/// NB Capital (ADR-013 de NB Capital): árbol `usr/` del `.deb`; las bases y copias del
/// usuario viven fuera del almacén de binarios y se conservan al quitarlo.
pub(crate) const CAPITAL: AppSpec = AppSpec {
    id: "nb.capital",
    repository: "nb-digital-hq/nb-capital",
    anchor: Some(include_str!("../../../distribution/capital.pub")),
    catalog_url: "https://github.com/nb-digital-hq/nb-capital/releases/latest/download/hub-catalog.json",
    layout: ManagedLayout::CapitalLinuxV1,
    managed_since: (1, 1, 0),
    root: |_| "usr".to_owned(),
    executables: &["bin/nb-capital"],
    launch: "bin/nb-capital",
    required: &[
        "bin/nb-capital",
        "lib/NB Capital/LICENSE",
        "lib/NB Capital/NOTICE",
        "lib/NB Capital/THIRD-PARTY-NOTICES.md",
        "share/applications/NB Capital.desktop|share/applications/nb-capital.desktop",
    ],
    preparation: "capital.preparation.json",
    formats: &[
        Formato {
            id: "capital-linux-x64-tar",
            platform: "linux",
            architecture: "x86_64",
            format: "tar-gz",
            filename: |v| format!("NB.Capital_{v}_amd64.tar.gz"),
        },
        Formato {
            id: "capital-linux-x64-appimage",
            platform: "linux",
            architecture: "x86_64",
            format: "appimage",
            filename: |v| format!("NB.Capital_{v}_amd64.AppImage"),
        },
        Formato {
            id: "capital-linux-x64-deb",
            platform: "linux",
            architecture: "x86_64",
            format: "deb",
            filename: |v| format!("NB.Capital_{v}_amd64.deb"),
        },
        Formato {
            id: "capital-linux-x64-rpm",
            platform: "linux",
            architecture: "x86_64",
            format: "rpm",
            filename: |v| format!("NB.Capital-{v}-1.x86_64.rpm"),
        },
    ],
};

/// Aplicaciones reconocidas por el gestor; no supone que tengan release disponible.
pub(crate) const TODAS: &[&AppSpec] = &[&SOUND, &BOOKS, &SELFCARE, &CAPITAL];

/// Resuelve solo propietarios conocidos y evita aceptar repositorios arbitrarios.
pub(crate) fn spec(id: &str) -> Option<&'static AppSpec> {
    TODAS.iter().copied().find(|s| s.id == id)
}

/// Las aplicaciones cuya distribución administra el Hub.
pub fn managed_apps() -> Vec<&'static str> {
    TODAS.iter().map(|s| s.id).collect()
}
