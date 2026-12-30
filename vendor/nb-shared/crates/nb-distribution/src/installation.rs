//! ADR-010: registro activo como commit; recuperación limitada al árbol privado.
use crate::directory::Directory;
use crate::{Artifact, Cache, Catalog, Error, InstallationState, Result, store::verify_file};
use flate2::read::GzDecoder;
use rustix::fs::Mode;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{Read, Seek, Write},
    path::{Path, PathBuf},
};

const MARKER: &[u8] = b"nb-hub-managed-v1\n";
#[cfg(test)]
const APP: &str = "nb.sound";
const MAX_EXPANDED: u64 = 512 * 1024 * 1024;
const MAX_TREE_ENTRIES: usize = 8191;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema: u32,
    artifact_id: String,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    schema: u32,
    previous: Option<Receipt>,
    next: Option<Receipt>,
}

/// Instalaciones por usuario con diario, exclusión y recuperación sin tocar datos de dominio.
pub struct InstallationStore {
    root: Directory,
    path: PathBuf,
    app: &'static crate::apps::AppSpec,
}

/// Rutas del paquete de una versión: la raíz y lo que cuelga de ella.
struct Layout {
    root: String,
    executables: Vec<String>,
    required: Vec<String>,
    launch: String,
}

impl Layout {
    fn of(spec: &crate::apps::AppSpec, version: &str) -> Self {
        let root = (spec.root)(version);
        let under = |p: &str| format!("{root}/{p}");
        Self {
            executables: spec.executables.iter().map(|e| under(e)).collect(),
            // `a|b`: basta una de las alternativas (p. ej. el `.desktop` renombrado).
            required: spec
                .required
                .iter()
                .map(|e| e.split('|').map(under).collect::<Vec<_>>().join("|"))
                .collect(),
            launch: under(spec.launch),
            root,
        }
    }
    fn marker(&self) -> String {
        format!("{}/bin/.nb-hub-managed", self.root)
    }
    fn is_executable(&self, name: &str) -> bool {
        self.executables.iter().any(|e| e == name)
    }
}

/// Abre un directorio anidado del árbol extraído, componente a componente.
fn descend(dir: &Directory, path: &str, create: bool) -> Result<Directory> {
    let mut current = Directory(io(dir.0.try_clone())?);
    for part in path.split('/') {
        current = current.child(part, create)?;
    }
    Ok(current)
}

#[derive(Clone, Copy)]
enum Phase {
    Journal,
    Published,
    Committed,
}

fn io<T>(result: std::io::Result<T>) -> Result<T> {
    result.map_err(|_| Error::Io)
}

fn read_json<T: DeserializeOwned>(dir: &Directory, name: &str) -> Result<Option<T>> {
    if !dir.contains(name)? {
        return Ok(None);
    }
    let mut data = Vec::new();
    io(dir
        .file(name, false, false)?
        .take(8193)
        .read_to_end(&mut data))?;
    if data.len() > 8192 {
        return Err(Error::InvalidInstallation);
    }
    serde_json::from_slice(&data)
        .map(Some)
        .map_err(|_| Error::InvalidInstallation)
}

fn write_json<T: Serialize>(dir: &Directory, name: &str, value: &T) -> Result<()> {
    dir.replace(
        name,
        &serde_json::to_vec(value).map_err(|_| Error::InvalidInstallation)?,
    )
}

fn active(dir: &Directory) -> Result<Option<Receipt>> {
    Ok(read_json::<Option<Receipt>>(dir, "active.json")?.flatten())
}

impl Receipt {
    fn from_artifact(a: &Artifact) -> Self {
        Self {
            schema: 1,
            artifact_id: a.id.clone(),
            sha256: a.sha256.clone(),
        }
    }
    fn artifact<'a>(&self, catalog: &'a Catalog, app: &str) -> Result<&'a Artifact> {
        if self.schema != 1 {
            return Err(Error::InvalidInstallation);
        }
        let a = catalog
            .artifacts
            .iter()
            .find(|a| a.id == self.artifact_id && a.sha256 == self.sha256)
            .ok_or(Error::InvalidInstallation)?;
        a.validate()?;
        if !a.supports_managed_installation() || a.app != app {
            return Err(Error::InvalidInstallation);
        }
        Ok(a)
    }
    fn staging(&self) -> String {
        format!("{}.staging", self.sha256)
    }
}

fn operation_lock(app: &Directory) -> Result<File> {
    let file = app.file("operation.lock", true, false)?;
    file.try_lock().map_err(|e| match e {
        std::fs::TryLockError::WouldBlock => Error::Busy,
        _ => Error::Io,
    })?;
    Ok(file)
}

fn mutation_lock(app: &Directory) -> Result<File> {
    let file = app.file("running.lock", true, false)?;
    file.try_lock().map_err(|e| match e {
        std::fs::TryLockError::WouldBlock => Error::InstallationInUse,
        _ => Error::Io,
    })?;
    app.sync()?;
    Ok(file)
}

fn recover(app: &Directory, catalog: &Catalog, spec: &crate::apps::AppSpec) -> Result<()> {
    let Some(journal) = read_json::<Journal>(app, "operation.json")? else {
        return Ok(());
    };
    if journal.schema != 1 {
        return Err(Error::InvalidInstallation);
    }
    for receipt in journal.previous.iter().chain(journal.next.iter()) {
        receipt.artifact(catalog, spec.id)?;
    }
    if journal
        .previous
        .as_ref()
        .zip(journal.next.as_ref())
        .is_some_and(|(previous, next)| previous.sha256 == next.sha256)
    {
        return Err(Error::InvalidInstallation);
    }
    let current = active(app)?;
    if current != journal.previous && current != journal.next {
        return Err(Error::InvalidInstallation);
    }
    let _usage = match mutation_lock(app) {
        Ok(guard) => guard,
        // Una app puede abrir la versión confirmada después de una caída del
        // gestor. Permitir su lectura y aplazar limpieza, sin mutar binarios en uso.
        Err(Error::InstallationInUse) => return Ok(()),
        Err(error) => return Err(error),
    };
    if let Some(next) = journal.next.as_ref() {
        app.remove_tree(&next.staging())?;
        if current != journal.next {
            app.remove_tree(&next.sha256)?;
        }
    }
    if current == journal.next
        && let Some(previous) = journal.previous.as_ref()
    {
        app.remove_tree(&previous.sha256)?;
    }
    app.unlink("operation.json")
}

impl InstallationStore {
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open(root: &Path) -> Result<Self> {
        Self::open_for(root, "nb.sound")
    }

    /// El almacén de una aplicación conocida. Cada una vive en su carpeta, con su
    /// diario y su registro activo: instalar Books no toca nada de Sound.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn open_for(root: &Path, app: &str) -> Result<Self> {
        let spec = crate::apps::spec(app).ok_or(Error::UnsupportedInstallation)?;
        let dir = Directory::open(root)?;
        Ok(Self {
            root: dir,
            path: io(root.canonicalize())?,
            app: spec,
        })
    }

    /// Referencias propias necesarias para cargar evidencia antes de recuperar el diario.
    /// No confirma instalaciones ni consulta datos de la aplicación propietaria.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn required_artifacts(&self) -> Result<Vec<crate::ArtifactReference>> {
        let app = self.root.child(self.app.id, true)?;
        let _operation = operation_lock(&app)?;
        let current = active(&app)?;
        let journal = read_json::<Journal>(&app, "operation.json")?;
        if journal.as_ref().is_some_and(|j| j.schema != 1) {
            return Err(Error::InvalidInstallation);
        }
        let mut references = BTreeSet::new();
        for receipt in current.iter().chain(
            journal
                .iter()
                .flat_map(|j| j.previous.iter().chain(j.next.iter())),
        ) {
            if receipt.schema != 1
                || receipt.artifact_id.is_empty()
                || receipt.artifact_id.len() > 160
                || receipt.sha256.len() != 64
                || !receipt
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(Error::InvalidInstallation);
            }
            references.insert((receipt.artifact_id.clone(), receipt.sha256.clone()));
        }
        Ok(references
            .into_iter()
            .map(|(id, sha256)| crate::ArtifactReference { id, sha256 })
            .collect())
    }

    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn status(&self, catalog: &Catalog) -> Result<InstallationState> {
        let app = self.root.child(self.app.id, true)?;
        let _operation = operation_lock(&app)?;
        recover(&app, catalog, self.app)?;
        let Some(receipt) = active(&app)? else {
            return Ok(InstallationState::Absent);
        };
        let artifact = receipt.artifact(catalog, self.app.id)?;
        match app
            .child(&receipt.sha256, false)
            .and_then(|version| verify_installation_cached(&version, artifact, self.app))
        {
            Ok(()) => Ok(InstallationState::Installed {
                version: artifact.version.clone(),
                artifact_id: artifact.id.clone(),
            }),
            Err(Error::Integrity | Error::UnsafeArchive | Error::UnsafeCache) => {
                Ok(InstallationState::Corrupt {
                    version: artifact.version.clone(),
                    artifact_id: artifact.id.clone(),
                })
            }
            Err(error) => Err(error),
        }
    }

    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn install(
        &self,
        catalog: &Catalog,
        artifact: &Artifact,
        cache: &Cache,
    ) -> Result<InstallationState> {
        self.install_inner(catalog, artifact, cache, |_| Ok(()))?;
        self.status(catalog)
    }

    fn install_inner(
        &self,
        catalog: &Catalog,
        artifact: &Artifact,
        cache: &Cache,
        checkpoint: impl Fn(Phase) -> Result<()>,
    ) -> Result<()> {
        artifact.validate()?;
        if artifact.platform != std::env::consts::OS
            || artifact.architecture != std::env::consts::ARCH
            || !artifact.supports_managed_installation()
        {
            return Err(Error::UnsupportedInstallation);
        }
        let next = Receipt::from_artifact(artifact);
        next.artifact(catalog, self.app.id)?;
        let app = self.root.child(self.app.id, true)?;
        let _operation = operation_lock(&app)?;
        recover(&app, catalog, self.app)?;
        let _usage = mutation_lock(&app)?;
        let previous = active(&app)?;
        if let Some(receipt) = previous.as_ref() {
            let old = receipt.artifact(catalog, self.app.id)?;
            if old.sha256 == artifact.sha256 {
                return verify_installation(&app.child(&old.sha256, false)?, old, self.app);
            }
            let current =
                semver::Version::parse(&old.version).map_err(|_| Error::InvalidInstallation)?;
            let target = semver::Version::parse(&artifact.version)
                .map_err(|_| Error::InvalidInstallation)?;
            if target <= current {
                return Err(Error::Downgrade);
            }
            verify_installation(&app.child(&old.sha256, false)?, old, self.app)?;
        }
        if app.contains(&next.sha256)? || app.contains(&next.staging())? {
            return Err(Error::InvalidInstallation);
        }
        write_json(
            &app,
            "operation.json",
            &Journal {
                schema: 1,
                previous: previous.clone(),
                next: Some(next.clone()),
            },
        )?;
        checkpoint(Phase::Journal)?;
        let staging = app.child(&next.staging(), true)?;
        let mut package = staging.file("package", true, true)?;
        cache.copy_verified(artifact, &mut package)?;
        let layout = Layout::of(self.app, &artifact.version);
        visit_archive(&mut package, &staging, true, &layout)?;
        let bin = descend(&staging, &format!("{}/bin", layout.root), false)?;
        let mut marker = bin.file(".nb-hub-managed", true, true)?;
        io(marker.write_all(MARKER))?;
        io(marker.sync_all())?;
        staging.sync_tree()?;
        verify_installation(&staging, artifact, self.app)?;
        app.rename(&next.staging(), &next.sha256)?;
        checkpoint(Phase::Published)?;
        write_json(&app, "active.json", &Some(&next))?;
        checkpoint(Phase::Committed)?;
        if let Some(previous) = previous {
            app.remove_tree(&previous.sha256)?;
        }
        app.unlink("operation.json")
    }

    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn uninstall(&self, catalog: &Catalog) -> Result<InstallationState> {
        let app = self.root.child(self.app.id, true)?;
        let _operation = operation_lock(&app)?;
        recover(&app, catalog, self.app)?;
        let _usage = mutation_lock(&app)?;
        if let Some(previous) = active(&app)? {
            previous.artifact(catalog, self.app.id)?;
            write_json(
                &app,
                "operation.json",
                &Journal {
                    schema: 1,
                    previous: Some(previous.clone()),
                    next: None,
                },
            )?;
            write_json(&app, "active.json", &Option::<Receipt>::None)?;
            app.remove_tree(&previous.sha256)?;
            app.unlink("operation.json")?;
        }
        Ok(InstallationState::Absent)
    }

    /// Solo devuelve ejecutables cuyo paquete y archivos se acaban de comprobar.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn executable(&self, catalog: &Catalog) -> Result<Option<PathBuf>> {
        let app = self.root.child(self.app.id, true)?;
        let _operation = operation_lock(&app)?;
        recover(&app, catalog, self.app)?;
        let Some(receipt) = active(&app)? else {
            return Ok(None);
        };
        let artifact = receipt.artifact(catalog, self.app.id)?;
        match app
            .child(&receipt.sha256, false)
            .and_then(|version| verify_installation(&version, artifact, self.app))
        {
            Ok(()) => {}
            Err(Error::Integrity | Error::UnsafeArchive | Error::UnsafeCache) => return Ok(None),
            Err(error) => return Err(error),
        }
        self.path_for(&receipt, catalog).map(Some)
    }

    /// Presencia registrada para listados. No acredita integridad: antes de iniciar
    /// un proceso debe llamarse a `executable`, que comprueba paquete y payload.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn registered_executable(&self, catalog: &Catalog) -> Result<Option<PathBuf>> {
        let app = self.root.child(self.app.id, true)?;
        let _operation = operation_lock(&app)?;
        recover(&app, catalog, self.app)?;
        let Some(receipt) = active(&app)? else {
            return Ok(None);
        };
        receipt.artifact(catalog, self.app.id)?;
        let artifact = receipt.artifact(catalog, self.app.id)?;
        let layout = Layout::of(self.app, &artifact.version);
        let (dir, leaf) = layout
            .launch
            .rsplit_once('/')
            .ok_or(Error::InvalidInstallation)?;
        let file =
            descend(&app.child(&receipt.sha256, false)?, dir, false)?.file(leaf, false, false)?;
        use std::os::unix::fs::MetadataExt;
        if io(file.metadata())?.mode() & 0o100 == 0 {
            return Ok(None);
        }
        self.path_for(&receipt, catalog).map(Some)
    }

    fn path_for(&self, receipt: &Receipt, catalog: &Catalog) -> Result<PathBuf> {
        let version = receipt.artifact(catalog, self.app.id)?.version.clone();
        // Comprobar que la ruta pública sigue nombrando el directorio abierto.
        use std::os::unix::fs::MetadataExt;
        let current = Directory::open(&self.path)?;
        let expected = io(self.root.0.metadata())?;
        let actual = io(current.0.metadata())?;
        if expected.ino() != actual.ino() || expected.dev() != actual.dev() {
            return Err(Error::UnsafeCache);
        }
        Ok(self
            .path
            .join(self.app.id)
            .join(&receipt.sha256)
            .join(Layout::of(self.app, &version).launch))
    }
}

/// Huella barata de una versión ya verificada a fondo: metadatos de todo su
/// árbol. Si nada cambió desde la última verificación completa, `status` no
/// vuelve a descomprimir ni comparar. `executable`, que precede a iniciar un
/// proceso, siempre verifica a fondo.
type Huella = u64;
static VERIFICADAS: std::sync::Mutex<BTreeMap<(String, String), Huella>> =
    std::sync::Mutex::new(BTreeMap::new());

fn huella(version: &Directory) -> Result<Huella> {
    version.tree_fingerprint()
}

/// Verificación rápida: completa la primera vez (o si la huella cambió) y desde
/// entonces solo la huella. La instalación y la actualización siguen usando la
/// verificación completa; [`olvidar_verificaciones`] fuerza otra completa.
fn verify_installation_cached(
    version: &Directory,
    artifact: &Artifact,
    spec: &crate::apps::AppSpec,
) -> Result<()> {
    let clave = (spec.id.to_owned(), artifact.sha256.clone());
    let actual = huella(version)?;
    if VERIFICADAS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&clave)
        == Some(&actual)
    {
        return Ok(());
    }
    verify_installation(version, artifact, spec)?;
    VERIFICADAS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(clave, actual);
    Ok(())
}

/// Hace que la próxima consulta de estado vuelva a verificar todo a fondo
/// (comprobación manual pedida por la persona).
pub fn olvidar_verificaciones() {
    VERIFICADAS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear();
}

fn verify_installation(
    version: &Directory,
    artifact: &Artifact,
    spec: &crate::apps::AppSpec,
) -> Result<()> {
    let mut package = version.file("package", false, false)?;
    verify_file(artifact, &mut package)?;
    let layout = Layout::of(spec, &artifact.version);
    visit_archive(&mut package, version, false, &layout)?;
    let bin = descend(version, &format!("{}/bin", layout.root), false)?;
    let mut marker = Vec::new();
    io(bin
        .file(".nb-hub-managed", false, false)?
        .take(256)
        .read_to_end(&mut marker))?;
    if marker != MARKER {
        return Err(Error::Integrity);
    }
    Ok(())
}

fn visit_archive(
    package: &mut File,
    root: &Directory,
    extract: bool,
    layout: &Layout,
) -> Result<()> {
    io(package.rewind())?;
    let mut archive = tar::Archive::new(GzDecoder::new(package));
    let mut names = BTreeSet::new();
    let mut expected_tree = BTreeSet::from(["package".to_owned(), layout.marker()]);
    let mut total = 0u64;
    // La iteración sin procesar permite rechazar PAX/GNU antes de que la
    // biblioteca acumule en memoria un nombre o metadato de tamaño arbitrario.
    for entry in archive
        .entries()
        .map_err(|_| Error::UnsafeArchive)?
        .raw(true)
    {
        let mut entry = entry.map_err(|_| Error::UnsafeArchive)?;
        let kind = entry.header().entry_type();
        if !kind.is_dir() && !kind.is_file() {
            return Err(Error::UnsafeArchive);
        }
        let raw = entry.path_bytes();
        let name = std::str::from_utf8(&raw)
            .map_err(|_| Error::UnsafeArchive)?
            .trim_end_matches('/')
            .to_owned();
        let parts: Vec<_> = name.split('/').collect();
        if parts.len() > 24
            || parts.first() != Some(&layout.root.as_str())
            || names.len() >= 4096
            || !names.insert(name.clone())
            || name == layout.marker()
            || (kind.is_file()
                && name.starts_with(&format!("{}/bin/", layout.root))
                && !layout.is_executable(&name))
            || parts.iter().any(|p| {
                p.is_empty()
                    || matches!(*p, "." | "..")
                    || p.len() > 200
                    || !p
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b" .-_@".contains(&b))
            })
        {
            return Err(Error::UnsafeArchive);
        }
        for length in 1..=parts.len() {
            expected_tree.insert(parts[..length].join("/"));
        }
        if expected_tree.len() > MAX_TREE_ENTRIES {
            return Err(Error::UnsafeArchive);
        }
        let size = entry.size();
        total = total.checked_add(size).ok_or(Error::UnsafeArchive)?;
        if total > MAX_EXPANDED || size > MAX_EXPANDED / 2 || (kind.is_dir() && size != 0) {
            return Err(Error::UnsafeArchive);
        }
        let mut parent = Directory(io(root.0.try_clone())?);
        for part in &parts[..parts.len() - 1] {
            parent = parent.child(part, extract)?;
        }
        let leaf = parts.last().ok_or(Error::UnsafeArchive)?;
        if kind.is_dir() {
            parent.child(leaf, extract)?;
            continue;
        }
        let mut file = parent.file(leaf, extract, extract)?;
        if extract {
            if io(std::io::copy(&mut entry, &mut file))? != size {
                return Err(Error::UnsafeArchive);
            }
            if layout.is_executable(&name) {
                rustix::fs::fchmod(&file, Mode::RUSR | Mode::WUSR | Mode::XUSR)
                    .map_err(|_| Error::Io)?;
            }
            io(file.sync_all())?;
        } else {
            if io(file.metadata())?.len() != size {
                return Err(Error::Integrity);
            }
            use std::os::unix::fs::MetadataExt;
            let executable = layout.is_executable(&name);
            if (io(file.metadata())?.mode() & 0o100 != 0) != executable {
                return Err(Error::Integrity);
            }
            let mut expected = [0u8; 65536];
            let mut actual = [0u8; 65536];
            loop {
                let n = io(entry.read(&mut expected))?;
                if n == 0 {
                    break;
                }
                io(file.read_exact(&mut actual[..n]))?;
                if actual[..n] != expected[..n] {
                    return Err(Error::Integrity);
                }
            }
        }
    }
    for required in &layout.required {
        if !required.split('|').any(|r| names.contains(r)) {
            return Err(Error::UnsafeArchive);
        }
    }
    if !extract {
        let mut actual_tree = BTreeSet::new();
        collect_tree(root, "", &mut actual_tree, 0)?;
        if actual_tree != expected_tree {
            return Err(Error::Integrity);
        }
    }
    Ok(())
}

fn collect_tree(
    root: &Directory,
    prefix: &str,
    names: &mut BTreeSet<String>,
    depth: usize,
) -> Result<()> {
    if depth > 24 || names.len() > 8192 {
        return Err(Error::UnsafeArchive);
    }
    for entry in root.entries()? {
        let path = if prefix.is_empty() {
            entry.clone()
        } else {
            format!("{prefix}/{entry}")
        };
        names.insert(path.clone());
        let stat = rustix::fs::statat(&root.0, &entry, rustix::fs::AtFlags::SYMLINK_NOFOLLOW)
            .map_err(|_| Error::Io)?;
        if rustix::fs::FileType::from_raw_mode(stat.st_mode) == rustix::fs::FileType::Directory {
            collect_tree(&root.child(&entry, false)?, &path, names, depth + 1)?;
        } else {
            root.file(&entry, false, false)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
