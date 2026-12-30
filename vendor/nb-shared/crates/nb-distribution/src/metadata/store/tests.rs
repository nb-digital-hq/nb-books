//! Ensayos aislados de nb-distribution; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
use crate::tests::{fixture, private_temp};
use serde_json::{Value, json};

fn payload(version: &str, issued: u64) -> Value {
    let mut value = super::super::tests::body();
    value["version"] = json!(version);
    value["issued_at"] = json!(issued);
    value["expires_at"] = json!(issued + 1000);
    for a in value["artifacts"].as_array_mut().unwrap() {
        for field in ["id", "version", "tag", "filename"] {
            a[field] = json!(a[field].as_str().unwrap().replace("1.0.0", version));
        }
        let proof = fixture(a["id"].as_str().unwrap().as_bytes());
        a["sha256"] = json!(proof.sha256);
        a["bytes"] = json!(proof.bytes);
        a["signature"] = json!(proof.signature);
    }
    value
}
fn verify(bytes: &[u8], proof: &str) -> Result<OwnerCatalog> {
    super::super::verify_for_anchor(bytes, proof, &fixture(b"key").public_key)
}
fn signed(value: &Value) -> OwnerCatalog {
    let bytes = serde_json::to_vec(value).unwrap();
    verify(&bytes, &fixture(&bytes).signature).unwrap()
}
fn owner(version: &str, issued: u64) -> OwnerCatalog {
    signed(&payload(version, issued))
}
fn store(path: &Path) -> MetadataStore {
    let mut store = MetadataStore::open(path).unwrap();
    store.verifier = verify; // Solo este módulo privado de pruebas acepta la clave del ensayo.
    store
}
fn reference(owner: &OwnerCatalog) -> ArtifactReference {
    let a = owner
        .catalog
        .artifacts
        .iter()
        .find(|a| a.format == "tar-gz")
        .unwrap();
    ArtifactReference {
        id: a.id.clone(),
        sha256: a.sha256.clone(),
    }
}
#[test]
fn el_anclaje_de_produccion_no_acepta_el_propietario_del_ensayo() {
    let temp = private_temp();
    let store = MetadataStore::open(temp.path()).unwrap();
    assert!(matches!(
        store.accept(&owner("2.1.4", 1000), 1000),
        Err(Error::Metadata)
    ));
    assert!(!store.directory.contains("index.json").unwrap());
}
#[test]
fn la_version_y_emision_confirmadas_no_retroceden_ni_admiten_un_fork() {
    let temp = private_temp();
    let store = store(temp.path());
    let first = owner("2.1.5", 1000);
    store.accept(&first, 1000).unwrap();
    assert!(matches!(
        store.accept(&owner("2.1.5", 999), 1100),
        Err(Error::MetadataRollback)
    ));
    assert!(matches!(
        store.accept(&owner("2.1.4", 1100), 1100),
        Err(Error::MetadataRollback)
    ));
    let mut fork = payload("2.1.5", 1000);
    fork["expires_at"] = json!(2100);
    assert!(matches!(
        store.accept(&signed(&fork), 1100),
        Err(Error::MetadataRollback)
    ));
    store.accept(&first, 1200).unwrap();
    let (_, info) = store.load(1200, &[]).unwrap();
    let info = info.unwrap();
    assert_eq!(info.issued_at, 1000);
    assert_eq!(info.checked_at, 1200);
}
#[test]
fn un_id_no_cambia_sus_bytes_durante_una_renovacion_del_catalogo() {
    let temp = private_temp();
    let store = store(temp.path());
    store.accept(&owner("2.1.4", 1000), 1000).unwrap();
    let mut altered = payload("2.1.4", 1100);
    altered["artifacts"][0]["sha256"] = json!("0".repeat(64));
    assert!(matches!(
        store.accept(&signed(&altered), 1100),
        Err(Error::Metadata)
    ));
    assert_eq!(store.load(1200, &[]).unwrap().1.unwrap().issued_at, 1000);
}
#[test]
fn la_caducidad_retira_la_oferta_pero_conserva_evidencia_para_la_instalacion() {
    let temp = private_temp();
    let store = store(temp.path());
    let first = owner("2.1.4", 1000);
    store.accept(&first, 1000).unwrap();
    let requested = reference(&first);
    let (catalog, info) = store.load(2000, std::slice::from_ref(&requested)).unwrap();
    assert!(!info.unwrap().fresh);
    assert!(catalog.managed_artifact(OWNER, "linux", "x86_64").is_none());
    assert!(
        catalog
            .artifact(&requested.id)
            .unwrap()
            .supports_managed_installation()
    );
    let newer = owner("2.1.5", 2100);
    store.accept(&newer, 2100).unwrap();
    let (catalog, _) = store.load(2200, std::slice::from_ref(&requested)).unwrap();
    assert_eq!(
        catalog
            .managed_artifact(OWNER, "linux", "x86_64")
            .unwrap()
            .version(),
        "2.1.5"
    );
    assert!(!catalog.artifact(&requested.id).unwrap().offered);
}
#[test]
fn las_caidas_conservan_el_indice_confirmado_en_tres_fronteras() {
    for phase in [Phase::Journal, Phase::BodySynced, Phase::Committed] {
        let temp = private_temp();
        let store = store(temp.path());
        let previous = owner("2.1.4", 1000);
        store.accept(&previous, 1000).unwrap();
        let next = owner("2.1.5", 1100);
        assert!(
            store
                .accept_inner(&next, 1100, MAX_HISTORY, |at| {
                    if std::mem::discriminant(&at) == std::mem::discriminant(&phase) {
                        Err(Error::Io)
                    } else {
                        Ok(())
                    }
                })
                .is_err()
        );
        let (_, info) = store.load(1200, &[reference(&previous)]).unwrap();
        let expected = if matches!(phase, Phase::Committed) {
            "2.1.5"
        } else {
            "2.1.4"
        };
        assert_eq!(info.unwrap().version, expected);
        assert!(!store.directory.contains("pending.json").unwrap());
    }
}
#[test]
fn una_primera_escritura_interrumpida_no_simula_un_indice_confirmado() {
    for phase in [Phase::Journal, Phase::BodySynced, Phase::Committed] {
        let temp = private_temp();
        let store = store(temp.path());
        assert!(
            store
                .accept_inner(&owner("2.1.4", 1000), 1000, MAX_HISTORY, |at| {
                    if std::mem::discriminant(&at) == std::mem::discriminant(&phase) {
                        Err(Error::Io)
                    } else {
                        Ok(())
                    }
                })
                .is_err()
        );
        let (_, info) = store.load(1100, &[]).unwrap();
        assert_eq!(info.is_some(), matches!(phase, Phase::Committed));
    }
}
#[test]
fn perder_o_alterar_el_indice_no_reinicia_la_proteccion() {
    for mode in ["missing", "null", "sequence"] {
        let temp = private_temp();
        let store = store(temp.path());
        store.accept(&owner("2.1.4", 1000), 1000).unwrap();
        if mode == "missing" {
            store.directory.unlink("index.json").unwrap();
        } else if mode == "null" {
            store.directory.replace("index.json", b"null").unwrap();
        } else {
            let mut index: Index = json(&store.directory, "index.json", MAX_STATE)
                .unwrap()
                .unwrap();
            index.issued_at += 1;
            write_json(&store.directory, "index.json", &index, MAX_STATE).unwrap();
        }
        assert!(store.load(1100, &[]).is_err());
    }
}
#[test]
fn los_cuerpos_y_firmas_guardados_se_vuelven_a_comprobar() {
    for extension in ["json", "sig"] {
        let temp = private_temp();
        let store = store(temp.path());
        let first = owner("2.1.4", 1000);
        store.accept(&first, 1000).unwrap();
        store
            .directory
            .replace(&format!("{}.{}", first.digest(), extension), b"altered")
            .unwrap();
        assert!(store.load(1100, &[]).is_err());
    }
}
#[test]
fn renovar_la_misma_version_retira_solo_el_cuerpo_que_ya_no_se_referencia() {
    let temp = private_temp();
    let store = store(temp.path());
    let first = owner("2.1.4", 1000);
    store.accept(&first, 1000).unwrap();
    let next = owner("2.1.4", 1200);
    store.accept(&next, 1200).unwrap();
    assert!(
        !store
            .directory
            .contains(&format!("{}.json", first.digest()))
            .unwrap()
    );
    assert!(
        !store
            .directory
            .contains(&format!("{}.sig", first.digest()))
            .unwrap()
    );
    assert!(
        store
            .directory
            .contains(&format!("{}.json", next.digest()))
            .unwrap()
    );
    assert!(store.load(1300, &[reference(&first)]).is_ok());
}
#[test]
fn un_proceso_concurrente_no_muta_el_indice_y_un_lookup_falso_no_se_autentica() {
    let temp = private_temp();
    let first = store(temp.path());
    let guard = first.lock().unwrap();
    let second = store(temp.path());
    assert!(matches!(second.load(1000, &[]), Err(Error::Busy)));
    drop(guard);
    let owner = owner("2.1.4", 1000);
    first.accept(&owner, 1000).unwrap();
    let mut requested = reference(&owner);
    requested.sha256 = "0".repeat(64);
    assert!(first.load(1100, &[requested]).is_err());
}

#[test]
fn el_limite_de_historial_conserva_la_version_confirmada_sin_publicar_mas_archivos() {
    let temp = private_temp();
    let store = store(temp.path());
    store
        .accept_inner(&owner("2.1.4", 1000), 1000, 2, |_| Ok(()))
        .unwrap();
    store
        .accept_inner(&owner("2.1.5", 1100), 1100, 2, |_| Ok(()))
        .unwrap();
    let next = owner("2.1.6", 1200);
    assert!(matches!(
        store.accept_inner(&next, 1200, 2, |_| Ok(())),
        Err(Error::MetadataLimit)
    ));
    assert!(
        !store
            .directory
            .contains(&format!("{}.json", next.digest()))
            .unwrap()
    );
    assert_eq!(store.load(1300, &[]).unwrap().1.unwrap().version, "2.1.5");
}
#[test]
fn el_directorio_abierto_no_redirige_escrituras_si_sustituyen_su_ruta() {
    let temp = private_temp();
    let root = temp.path().join("metadata");
    let moved = temp.path().join("moved");
    let store = store(&root);
    std::fs::rename(&root, &moved).unwrap();
    std::fs::create_dir(&root).unwrap();
    store.accept(&owner("2.1.4", 1000), 1000).unwrap();
    assert!(!root.join(OWNER).exists());
    assert!(moved.join(OWNER).join("index.json").is_file());
}
