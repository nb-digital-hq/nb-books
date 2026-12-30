//! Ensayos aislados de nb-distribution; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
use crate::{
    catalog::ManagedLayout,
    tests::{fixture, private_temp, private_write},
};
use flate2::{Compression, write::GzEncoder};
use std::{fs, io::Write};

fn archive(extra: Option<(&str, tar::EntryType)>, label: &str) -> Vec<u8> {
    let encoder = GzEncoder::new(Vec::new(), Compression::fast());
    let mut tar = tar::Builder::new(encoder);
    for name in [
        "usr/bin/nb-sound",
        "usr/bin/fpcalc",
        "usr/lib/NB Sound/libonnxruntime.so",
        "usr/lib/NB Sound/LICENSE",
        "usr/lib/NB Sound/THIRD-PARTY-NOTICES.md",
        "usr/share/applications/NB Sound.desktop",
    ] {
        let data = format!("fixture-{label}-{name}");
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(&mut header, name, data.as_bytes()).unwrap();
    }
    if let Some((name, kind)) = extra {
        let mut header = tar::Header::new_gnu();
        header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        header.set_entry_type(kind);
        header.set_size(0);
        header.set_mode(0o7777);
        if kind.is_symlink() || kind.is_hard_link() {
            header.set_link_name("/outside/personal").unwrap();
        }
        header.set_cksum();
        tar.append(&header, &[][..]).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

fn prepared(data: &[u8], cache: &Path, version: &str) -> Artifact {
    let mut a = fixture(data);
    a.id = format!("fixture-{version}");
    a.version = version.into();
    a.tag = format!("v{version}");
    a.managed_layout = Some(ManagedLayout::SoundLinuxV1);
    Cache::open(cache).unwrap();
    private_write(&cache.join(format!("{}.package", a.sha256)), data);
    a
}

fn catalog(artifacts: Vec<Artifact>) -> Catalog {
    let mut catalog = Catalog::bundled().unwrap();
    catalog.artifacts = artifacts;
    catalog
}

#[test]
fn instala_verifica_y_desinstala_solo_binarios_sin_tocar_datos() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let a = prepared(&archive(None, "one"), &cache_path, "0.0.1");
    let catalog = catalog(vec![a.clone()]);
    let store = InstallationStore::open(&temp.path().join("store")).unwrap();
    let cache = Cache::open(&cache_path).unwrap();
    let personal = temp.path().join("owner-data");
    fs::write(&personal, b"preservar").unwrap();
    assert_eq!(store.status(&catalog).unwrap(), InstallationState::Absent);
    assert!(matches!(
        store.install(&catalog, &a, &cache).unwrap(),
        InstallationState::Installed { .. }
    ));
    let executable = store.executable(&catalog).unwrap().unwrap();
    assert!(executable.starts_with(temp.path().join("store")));
    assert_eq!(
        fs::read(executable).unwrap(),
        b"fixture-one-usr/bin/nb-sound"
    );
    assert_eq!(
        store.uninstall(&catalog).unwrap(),
        InstallationState::Absent
    );
    assert_eq!(
        store.uninstall(&catalog).unwrap(),
        InstallationState::Absent
    );
    assert_eq!(fs::read(personal).unwrap(), b"preservar");
    assert!(temp.path().join("store/nb.sound/running.lock").exists());
}

#[test]
fn recupera_interrupciones_antes_y_despues_del_commit_sin_downgrade() {
    for phase in [Phase::Journal, Phase::Published, Phase::Committed] {
        let temp = private_temp();
        let cache_path = temp.path().join("cache");
        let old = prepared(&archive(None, "old"), &cache_path, "0.0.1");
        let new = prepared(&archive(None, "new"), &cache_path, "0.0.2");
        let catalog = catalog(vec![old.clone(), new.clone()]);
        let root = temp.path().join("store");
        let store = InstallationStore::open(&root).unwrap();
        let cache = Cache::open(&cache_path).unwrap();
        store.install(&catalog, &old, &cache).unwrap();
        assert!(
            store
                .install_inner(&catalog, &new, &cache, |point| {
                    if std::mem::discriminant(&point) == std::mem::discriminant(&phase) {
                        Err(Error::Io)
                    } else {
                        Ok(())
                    }
                })
                .is_err()
        );
        drop(store);
        let reopened = InstallationStore::open(&root).unwrap();
        let expected = if matches!(phase, Phase::Committed) {
            &new
        } else {
            &old
        };
        assert_eq!(
            reopened.status(&catalog).unwrap(),
            InstallationState::Installed {
                version: expected.version.clone(),
                artifact_id: expected.id.clone()
            }
        );
        assert!(!root.join("nb.sound/operation.json").exists());
        assert!(
            !root
                .join(APP)
                .join(new.sha256.clone() + ".staging")
                .exists()
        );
        reopened.install(&catalog, &new, &cache).unwrap();
        assert!(matches!(
            reopened.install(&catalog, &old, &cache),
            Err(Error::Downgrade)
        ));
    }
}

#[test]
fn una_primera_instalacion_interrumpida_no_se_anuncia_como_instalada() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let a = prepared(&archive(None, "first"), &cache_path, "0.0.1");
    let catalog = catalog(vec![a.clone()]);
    let store = InstallationStore::open(&temp.path().join("store")).unwrap();
    let cache = Cache::open(&cache_path).unwrap();
    assert!(
        store
            .install_inner(&catalog, &a, &cache, |_| Err(Error::Io))
            .is_err()
    );
    assert_eq!(store.status(&catalog).unwrap(), InstallationState::Absent);
    assert!(store.executable(&catalog).unwrap().is_none());
    store.install(&catalog, &a, &cache).unwrap();
}

#[test]
fn no_instala_actualiza_o_elimina_una_copia_en_uso() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let old = prepared(&archive(None, "old"), &cache_path, "0.0.1");
    let new = prepared(&archive(None, "new"), &cache_path, "0.0.2");
    let catalog = catalog(vec![old.clone(), new.clone()]);
    let root = temp.path().join("store");
    let store = InstallationStore::open(&root).unwrap();
    let cache = Cache::open(&cache_path).unwrap();
    store.install(&catalog, &old, &cache).unwrap();
    let active = File::open(root.join("nb.sound/running.lock")).unwrap();
    active.try_lock_shared().unwrap();
    assert!(matches!(
        store.install(&catalog, &new, &cache),
        Err(Error::InstallationInUse)
    ));
    assert!(matches!(
        store.uninstall(&catalog),
        Err(Error::InstallationInUse)
    ));
    assert!(matches!(
        store.status(&catalog),
        Ok(InstallationState::Installed { .. })
    ));
    drop(active);
    store.install(&catalog, &new, &cache).unwrap();
}

#[test]
fn rechaza_rutas_enlaces_entradas_especiales_y_duplicados() {
    for (path, kind) in [
        ("../outside", tar::EntryType::Regular),
        ("/tmp/outside", tar::EntryType::Regular),
        ("usr/../outside", tar::EntryType::Regular),
        ("usr/bin/alias", tar::EntryType::Symlink),
        ("usr/bin/alias", tar::EntryType::Link),
        ("usr/bin/pipe", tar::EntryType::Fifo),
        ("usr/bin/nb-sound", tar::EntryType::Regular),
        ("usr/bin/unreviewed", tar::EntryType::Regular),
    ] {
        let temp = private_temp();
        let cache_path = temp.path().join("cache");
        let a = prepared(&archive(Some((path, kind)), "bad"), &cache_path, "0.0.1");
        let catalog = catalog(vec![a.clone()]);
        let store = InstallationStore::open(&temp.path().join("store")).unwrap();
        assert!(matches!(
            store.install(&catalog, &a, &Cache::open(&cache_path).unwrap()),
            Err(Error::UnsafeArchive)
        ));
        assert_eq!(store.status(&catalog).unwrap(), InstallationState::Absent);
    }
}

#[test]
fn no_confia_en_el_recibo_si_el_paquete_o_los_binarios_cambiaron() {
    for target in ["usr/bin/nb-sound", "package", "usr/bin/.nb-hub-managed"] {
        let temp = private_temp();
        let cache_path = temp.path().join("cache");
        let a = prepared(&archive(None, "authentic"), &cache_path, "0.0.1");
        let catalog = catalog(vec![a.clone()]);
        let root = temp.path().join("store");
        let store = InstallationStore::open(&root).unwrap();
        store
            .install(&catalog, &a, &Cache::open(&cache_path).unwrap())
            .unwrap();
        fs::write(root.join(APP).join(&a.sha256).join(target), b"alterado").unwrap();
        assert!(matches!(
            store.status(&catalog).unwrap(),
            InstallationState::Corrupt { .. }
        ));
        assert!(store.executable(&catalog).unwrap().is_none());
        store.uninstall(&catalog).unwrap();
    }
}

#[test]
fn no_instala_paquetes_sin_contrato_administrado_o_con_firma_invalida() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let mut a = prepared(&archive(None, "untrusted"), &cache_path, "0.0.1");
    a.managed_layout = None;
    let store = InstallationStore::open(&temp.path().join("store")).unwrap();
    let cache = Cache::open(&cache_path).unwrap();
    assert!(matches!(
        store.install(&catalog(vec![a.clone()]), &a, &cache),
        Err(Error::UnsupportedInstallation)
    ));
    a.managed_layout = Some(ManagedLayout::SoundLinuxV1);
    private_write(
        &cache_path.join(format!("{}.package", a.sha256)),
        b"corrupt",
    );
    let catalog = catalog(vec![a.clone()]);
    assert!(matches!(
        store.install(&catalog, &a, &cache),
        Err(Error::Integrity)
    ));
    assert_eq!(store.status(&catalog).unwrap(), InstallationState::Absent);
}

#[test]
fn el_descriptor_no_sigue_la_sustitucion_de_la_raiz() {
    use std::os::unix::fs::symlink;
    let temp = private_temp();
    let victim = private_temp();
    let cache_path = temp.path().join("cache");
    let a = prepared(&archive(None, "anchored"), &cache_path, "0.0.1");
    let catalog = catalog(vec![a.clone()]);
    let root = temp.path().join("store");
    let moved = temp.path().join("moved");
    let store = InstallationStore::open(&root).unwrap();
    fs::rename(&root, &moved).unwrap();
    symlink(victim.path(), &root).unwrap();
    store
        .install(&catalog, &a, &Cache::open(&cache_path).unwrap())
        .unwrap();
    assert!(store.executable(&catalog).is_err());
    assert_eq!(fs::read_dir(victim.path()).unwrap().count(), 0);
}

#[test]
fn limita_el_tamano_expandido_antes_de_escribirlo() {
    let temp = private_temp();
    let mut header = tar::Header::new_gnu();
    header.set_path("usr/large").unwrap();
    header.set_size(MAX_EXPANDED + 1);
    header.set_mode(0o600);
    header.set_cksum();
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    gz.write_all(header.as_bytes()).unwrap();
    gz.write_all(&[0u8; 1024]).unwrap();
    let data = gz.finish().unwrap();
    let cache_path = temp.path().join("cache");
    let a = prepared(&data, &cache_path, "0.0.1");
    let catalog = catalog(vec![a.clone()]);
    let store = InstallationStore::open(&temp.path().join("store")).unwrap();
    assert!(matches!(
        store.install(&catalog, &a, &Cache::open(&cache_path).unwrap()),
        Err(Error::UnsafeArchive)
    ));
    assert_eq!(store.status(&catalog).unwrap(), InstallationState::Absent);
}

#[test]
fn no_procesa_metadatos_pax_antes_de_aplicar_sus_limites() {
    let normal = archive(None, "pax");
    let mut raw = Vec::new();
    GzDecoder::new(normal.as_slice())
        .read_to_end(&mut raw)
        .unwrap();
    let mut header = tar::Header::new_gnu();
    header.set_path("usr/metadata").unwrap();
    header.set_entry_type(tar::EntryType::XHeader);
    header.set_size(0);
    header.set_mode(0o600);
    header.set_cksum();
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(header.as_bytes()).unwrap();
    encoder.write_all(&raw).unwrap();
    let data = encoder.finish().unwrap();
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let artifact = prepared(&data, &cache_path, "0.0.1");
    let catalog = catalog(vec![artifact.clone()]);
    let store = InstallationStore::open(&temp.path().join("store")).unwrap();
    assert!(matches!(
        store.install(&catalog, &artifact, &Cache::open(&cache_path).unwrap()),
        Err(Error::UnsafeArchive)
    ));
    assert_eq!(store.status(&catalog).unwrap(), InstallationState::Absent);
}

#[test]
fn la_presencia_para_listados_no_sustituye_la_verificacion_antes_de_ejecutar() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let artifact = prepared(&archive(None, "registered"), &cache_path, "0.0.1");
    let catalog = catalog(vec![artifact.clone()]);
    let root = temp.path().join("store");
    let store = InstallationStore::open(&root).unwrap();
    store
        .install(&catalog, &artifact, &Cache::open(&cache_path).unwrap())
        .unwrap();
    let path = store.registered_executable(&catalog).unwrap().unwrap();
    fs::write(&path, b"modified").unwrap();
    assert!(store.registered_executable(&catalog).unwrap().is_some());
    assert!(store.executable(&catalog).unwrap().is_none());
    store.uninstall(&catalog).unwrap();
}

#[test]
fn puede_leer_la_version_confirmada_en_uso_y_aplaza_la_limpieza_interrumpida() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let old = prepared(&archive(None, "old"), &cache_path, "0.0.1");
    let new = prepared(&archive(None, "new"), &cache_path, "0.0.2");
    let catalog = catalog(vec![old.clone(), new.clone()]);
    let root = temp.path().join("store");
    let store = InstallationStore::open(&root).unwrap();
    let cache = Cache::open(&cache_path).unwrap();
    store.install(&catalog, &old, &cache).unwrap();
    assert!(
        store
            .install_inner(&catalog, &new, &cache, |point| {
                if matches!(point, Phase::Committed) {
                    Err(Error::Io)
                } else {
                    Ok(())
                }
            })
            .is_err()
    );
    let usage = File::open(root.join("nb.sound/running.lock")).unwrap();
    usage.try_lock_shared().unwrap();
    assert!(
        matches!(store.status(&catalog).unwrap(), InstallationState::Installed { version, .. } if version == "0.0.2")
    );
    assert!(store.executable(&catalog).unwrap().is_some());
    assert!(root.join("nb.sound/operation.json").exists());
    assert!(root.join(APP).join(&old.sha256).exists());
    assert!(matches!(
        store.uninstall(&catalog),
        Err(Error::InstallationInUse)
    ));
    drop(usage);
    store.status(&catalog).unwrap();
    assert!(!root.join("nb.sound/operation.json").exists());
    assert!(!root.join(APP).join(&old.sha256).exists());
}

fn books_archive(version: &str) -> Vec<u8> {
    let encoder = GzEncoder::new(Vec::new(), Compression::fast());
    let mut tar = tar::Builder::new(encoder);
    let root = format!("nb-books-{version}-linux-x86_64");
    for name in [
        "bin/nb-books",
        "bin/nb-books-avx2",
        "lib/NB Books/LICENSE",
        "lib/NB Books/NOTICE",
        "lib/NB Books/THIRD-PARTY-NOTICES.md",
        "lib/NB Books/libpdfium.so",
        "share/applications/NB Books.desktop",
    ] {
        let data = format!("books-{name}");
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(&mut header, format!("{root}/{name}"), data.as_bytes())
            .unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

/// Books se instala en su propia carpeta del almacén, con sus dos ediciones
/// ejecutables y la marca junto a ellas, sin tocar la copia de Sound.
#[test]
fn books_se_instala_en_su_carpeta_con_sus_dos_ediciones_y_sin_tocar_sound() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let data = books_archive("1.0.0");
    let mut a = fixture(&data);
    a.id = "books-linux-x64-tar-v1.0.0".into();
    a.app = "nb.books".into();
    a.repository = "nb-digital-hq/nb-books".into();
    a.version = "1.0.0".into();
    a.tag = "v1.0.0".into();
    a.managed_layout = Some(ManagedLayout::BooksLinuxV1);
    Cache::open(&cache_path).unwrap();
    private_write(&cache_path.join(format!("{}.package", a.sha256)), &data);
    let catalog = catalog(vec![a.clone()]);
    let root = temp.path().join("store");
    let books = InstallationStore::open_for(&root, "nb.books").unwrap();
    let cache = Cache::open(&cache_path).unwrap();
    assert!(matches!(
        books.install(&catalog, &a, &cache).unwrap(),
        InstallationState::Installed { .. }
    ));
    let executable = books.executable(&catalog).unwrap().unwrap();
    assert!(executable.ends_with("nb-books-1.0.0-linux-x86_64/bin/nb-books"));
    let bin = executable.parent().unwrap();
    assert_eq!(fs::read(bin.join(".nb-hub-managed")).unwrap(), MARKER);
    use std::os::unix::fs::PermissionsExt;
    for exe in ["nb-books", "nb-books-avx2"] {
        assert_ne!(
            fs::metadata(bin.join(exe)).unwrap().permissions().mode() & 0o100,
            0
        );
    }
    // La de Sound sigue vacía: cada aplicación tiene su carpeta.
    let sound = InstallationStore::open_for(&root, "nb.sound").unwrap();
    assert_eq!(sound.status(&catalog).unwrap(), InstallationState::Absent);
    assert_eq!(
        books.uninstall(&catalog).unwrap(),
        InstallationState::Absent
    );
}

/// Un paquete de Books con un ejecutable que el contrato no conoce se rechaza.
#[test]
fn un_paquete_de_books_con_otro_ejecutable_se_rechaza() {
    let temp = private_temp();
    let cache_path = temp.path().join("cache");
    let encoder = GzEncoder::new(Vec::new(), Compression::fast());
    let mut tar = tar::Builder::new(encoder);
    let mut header = tar::Header::new_gnu();
    header.set_size(1);
    header.set_mode(0o755);
    header.set_cksum();
    tar.append_data(
        &mut header,
        "nb-books-1.0.0-linux-x86_64/bin/otro",
        &b"x"[..],
    )
    .unwrap();
    let data = tar.into_inner().unwrap().finish().unwrap();
    let mut a = fixture(&data);
    a.app = "nb.books".into();
    a.repository = "nb-digital-hq/nb-books".into();
    a.version = "1.0.0".into();
    a.tag = "v1.0.0".into();
    a.managed_layout = Some(ManagedLayout::BooksLinuxV1);
    Cache::open(&cache_path).unwrap();
    private_write(&cache_path.join(format!("{}.package", a.sha256)), &data);
    let catalog = catalog(vec![a.clone()]);
    let books = InstallationStore::open_for(&temp.path().join("store"), "nb.books").unwrap();
    assert!(
        books
            .install(&catalog, &a, &Cache::open(&cache_path).unwrap())
            .is_err()
    );
}

#[test]
fn selfcare_se_instala_y_se_quita_sin_tocar_datos_ni_otros_propietarios() {
    let temp = private_temp();
    let encoder = GzEncoder::new(Vec::new(), Compression::fast());
    let mut tar = tar::Builder::new(encoder);
    for name in crate::apps::SELFCARE.required {
        let name = name.split('|').next().unwrap();
        let data = format!("selfcare-{name}");
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(&mut header, format!("usr/{name}"), data.as_bytes())
            .unwrap();
    }
    let data = tar.into_inner().unwrap().finish().unwrap();
    let mut artifact = fixture(&data);
    artifact.app = "nb.selfcare".into();
    artifact.repository = "nb-digital-hq/nb-selfcare".into();
    artifact.version = "1.0.0".into();
    artifact.tag = "v1.0.0".into();
    artifact.managed_layout = Some(ManagedLayout::SelfCareLinuxV1);
    let catalog = catalog(vec![artifact.clone()]);
    let cache_path = temp.path().join("cache");
    let cache = Cache::open(&cache_path).unwrap();
    private_write(
        &cache_path.join(format!("{}.package", artifact.sha256)),
        &data,
    );
    let root = temp.path().join("store");
    let store = InstallationStore::open_for(&root, "nb.selfcare").unwrap();
    let datos = temp.path().join("datos-personales");
    fs::write(&datos, b"se conservan").unwrap();
    assert!(matches!(
        store.install(&catalog, &artifact, &cache).unwrap(),
        InstallationState::Installed { .. }
    ));
    let executable = store.executable(&catalog).unwrap().unwrap();
    assert!(executable.ends_with("usr/bin/nb-selfcare"));
    assert_eq!(
        fs::read(executable.parent().unwrap().join(".nb-hub-managed")).unwrap(),
        MARKER
    );
    for app in ["nb.sound", "nb.books"] {
        assert_eq!(
            InstallationStore::open_for(&root, app)
                .unwrap()
                .status(&catalog)
                .unwrap(),
            InstallationState::Absent
        );
    }
    assert_eq!(
        store.uninstall(&catalog).unwrap(),
        InstallationState::Absent
    );
    assert_eq!(fs::read(datos).unwrap(), b"se conservan");
}

/// Recorrido con el catálogo y los paquetes reales de SelfCare, sin conexión a GitHub.
#[test]
#[ignore = "requiere NB_SELFCARE_CANDIDATE_DIR con catálogo y paquetes firmados"]
fn selfcare_con_firma_editorial_real_pasa_por_el_gestor() {
    let source = std::path::PathBuf::from(
        std::env::var_os("NB_SELFCARE_CANDIDATE_DIR").expect("candidato local"),
    );
    let payload = fs::read(source.join("hub-catalog.json")).unwrap();
    let proof = fs::read_to_string(source.join("hub-catalog.json.sig")).unwrap();
    let owner = crate::metadata::verify_selfcare_catalog(&payload, &proof).unwrap();
    assert!(crate::metadata::verify_books_catalog(&payload, &proof).is_err());
    let now = owner.issued_at();
    let temp = private_temp();
    let metadata =
        crate::MetadataStore::open_for(&temp.path().join("metadata"), "nb.selfcare").unwrap();
    metadata.accept(&owner, now).unwrap();
    let (catalog, _) = metadata.load(now, &[]).unwrap();
    let artifact = catalog
        .managed_artifact("nb.selfcare", "linux", "x86_64")
        .unwrap();
    let cache_path = temp.path().join("cache");
    let cache = Cache::open(&cache_path).unwrap();
    let bytes = fs::read(source.join(&artifact.filename)).unwrap();
    private_write(
        &cache_path.join(format!("{}.package", artifact.sha256)),
        &bytes,
    );
    let store =
        InstallationStore::open_for(&temp.path().join("installations"), "nb.selfcare").unwrap();
    assert!(matches!(
        store.install(&catalog, artifact, &cache).unwrap(),
        InstallationState::Installed { .. }
    ));
    let executable = store.executable(&catalog).unwrap().unwrap();
    assert!(executable.ends_with("usr/bin/nb-selfcare"));
    assert_eq!(
        store.uninstall(&catalog).unwrap(),
        InstallationState::Absent
    );
}
