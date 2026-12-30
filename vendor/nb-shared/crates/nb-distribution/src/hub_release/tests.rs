//! Ensayos aislados de nb-distribution; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
use crate::tests::fixture;
use serde_json::{Value, json};

#[test]
fn el_anclaje_editorial_del_hub_es_valido_e_independiente_de_sound() {
    PublicKey::decode(&decoded(ANCHOR).unwrap()).unwrap();
    for artifact in crate::Catalog::bundled().unwrap().artifacts {
        assert_ne!(artifact.public_key.trim(), ANCHOR.trim());
    }
}

fn body() -> Value {
    let names = [
        ("linux", "x86_64", "tar-gz", "NB.Hub_0.1.0_amd64.tar.gz"),
        ("linux", "x86_64", "deb", "NB.Hub_0.1.0_amd64.deb"),
        ("linux", "x86_64", "rpm", "NB.Hub-0.1.0-1.x86_64.rpm"),
        ("linux", "x86_64", "appimage", "NB.Hub_0.1.0_amd64.AppImage"),
        ("windows", "x86_64", "nsis", "NB.Hub_0.1.0_x64-setup.exe"),
        ("windows", "x86_64", "msi", "NB.Hub_0.1.0_x64_en-US.msi"),
        (
            "macos",
            "aarch64",
            "app-tar-gz",
            "NB.Hub_0.1.0_aarch64.app.tar.gz",
        ),
        ("macos", "aarch64", "dmg", "NB.Hub_0.1.0_aarch64.dmg"),
    ];
    let artifacts: Vec<_> = names.into_iter().map(|(platform, architecture, format, filename)| {
        let proof = fixture(filename.as_bytes());
        json!({"platform":platform,"architecture":architecture,"format":format,"filename":filename,
        "bytes":proof.bytes,"sha256":proof.sha256,"signature":proof.signature})
    }).collect();
    json!({"schema":1,"product":"nb.hub","repository":"nb-digital-hq/nb-hub",
        "version":"0.1.0","tag":"v0.1.0","commit":"a".repeat(40),"artifacts":artifacts})
}
fn verified(value: &Value) -> Result<HubRelease> {
    let bytes = serde_json::to_vec(value).unwrap();
    let proof = fixture(&bytes);
    verify_for_anchor(&bytes, &proof.signature, &proof.public_key)
}
#[test]
fn la_clave_de_ensayo_y_los_bytes_alterados_no_se_confunden_con_la_editorial() {
    let bytes = serde_json::to_vec(&body()).unwrap();
    let proof = fixture(&bytes);
    assert!(verify_hub_release(&bytes, &proof.signature).is_err());
    let mut altered = bytes.clone();
    altered.push(b' ');
    assert!(verify_for_anchor(&altered, &proof.signature, &proof.public_key).is_err());
    assert!(verified(&body()).is_ok());
}
#[test]
fn ni_el_firmante_puede_extender_el_inventario_a_otra_app_o_un_formato_no_revisado() {
    for (field, value) in [
        ("product", json!("nb.sound")),
        ("repository", json!("other/repository")),
        ("tag", json!("v9.0.0")),
        ("commit", json!("main")),
        ("schema", json!(2)),
    ] {
        let mut wire = body();
        wire[field] = value;
        assert!(verified(&wire).is_err());
    }
    for (field, value) in [
        ("filename", json!("../outside")),
        ("format", json!("zip")),
        ("architecture", json!("aarch64")),
        ("bytes", json!(0)),
        ("sha256", json!("f".repeat(63))),
    ] {
        let mut wire = body();
        wire["artifacts"][0][field] = value;
        assert!(verified(&wire).is_err());
    }
    let mut wire = body();
    wire["artifacts"].as_array_mut().unwrap().pop();
    assert!(verified(&wire).is_err());
    let mut wire = body();
    wire["anchor"] = json!("untrusted");
    assert!(verified(&wire).is_err());
}
#[test]
fn verificar_un_paquete_exige_tamano_hash_y_firma_sobre_los_bytes_leidos() {
    let temp = tempfile::tempdir().unwrap();
    let release = verified(&body()).unwrap();
    for a in &release.artifacts {
        std::fs::write(temp.path().join(&a.filename), a.filename.as_bytes()).unwrap();
    }
    assert_eq!(release.verify_files(temp.path(), None).unwrap(), 8);
    let selected = &release.artifacts[0].filename;
    assert_eq!(
        release.verify_files(temp.path(), Some(selected)).unwrap(),
        1
    );
    assert!(
        release
            .verify_files(temp.path(), Some("../outside"))
            .is_err()
    );
    let path = temp.path().join(selected);
    let mut bytes = selected.as_bytes().to_vec();
    bytes[0] ^= 1;
    std::fs::write(&path, bytes).unwrap();
    assert!(release.verify_files(temp.path(), Some(selected)).is_err());
    std::fs::write(&path, b"short").unwrap();
    assert!(release.verify_files(temp.path(), None).is_err());
    let unverified: HubRelease = serde_json::from_value(body()).unwrap();
    assert!(
        unverified
            .verify_files(temp.path(), Some(selected))
            .is_err()
    );
}
#[cfg(unix)]
#[test]
fn un_enlace_no_se_acepta_como_paquete_de_release() {
    let temp = tempfile::tempdir().unwrap();
    let release = verified(&body()).unwrap();
    let name = &release.artifacts[0].filename;
    let source = temp.path().join("source");
    std::fs::write(&source, name.as_bytes()).unwrap();
    std::os::unix::fs::symlink(source, temp.path().join(name)).unwrap();
    assert!(release.verify_files(temp.path(), Some(name)).is_err());
}
