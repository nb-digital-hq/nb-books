//! Ensayos aislados de nb-distribution; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
use crate::tests::fixture;
use serde_json::{Value, json};

/// Construye el cuerpo sintético que será firmado en la prueba de metadatos.
///
/// # Panics
///
/// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
pub(super) fn body() -> Value {
    let key = fixture(b"key").public_key;
    let mut artifacts = Catalog::bundled()
        .unwrap()
        .artifacts
        .into_iter()
        .filter(|a| a.app == OWNER && a.version == "1.0.0")
        .collect::<Vec<_>>();
    for a in &mut artifacts {
        let signed = fixture(a.id.as_bytes());
        a.public_key = key.clone();
        a.signature = signed.signature;
        a.sha256 = signed.sha256;
        a.bytes = signed.bytes;
    }
    json!({"schema":1,"owner":OWNER,"repository":REPOSITORY,"version":"1.0.0",
        "issued_at":1000,"expires_at":2000,"artifacts":artifacts})
}
fn verify(value: &Value) -> Result<OwnerCatalog> {
    let payload = serde_json::to_vec(value).unwrap();
    let proof = fixture(&payload);
    verify_for_anchor(&payload, &proof.signature, &proof.public_key)
}
#[test]
fn solo_un_catalogo_vigente_habilita_la_oferta_y_la_prueba_historica_conserva_integridad() {
    let owner = verify(&body()).unwrap();
    assert_eq!(owner.version(), "1.0.0");
    assert_eq!(owner.issued_at(), 1000);
    assert_eq!(owner.expires_at(), 2000);
    assert_eq!(owner.digest().len(), 64);
    assert!(
        owner
            .catalog
            .managed_artifact(OWNER, "linux", "x86_64")
            .is_none()
    );
    let current = owner.current_catalog(1500).unwrap();
    let a = current.managed_artifact(OWNER, "linux", "x86_64").unwrap();
    assert!(
        owner
            .historical_artifact(a.id(), &a.sha256)
            .unwrap()
            .supports_managed_installation()
    );
    assert!(owner.historical_artifact(a.id(), &"0".repeat(64)).is_none());
    assert!(matches!(
        owner.current_catalog(2000),
        Err(Error::MetadataExpired)
    ));
    assert!(owner.historical_artifact(a.id(), &a.sha256).is_some());
}
#[test]
fn una_firma_del_ensayo_no_es_un_anclaje_de_produccion() {
    let payload = serde_json::to_vec(&body()).unwrap();
    let proof = fixture(&payload);
    assert!(matches!(
        verify_sound_catalog(&payload, &proof.signature),
        Err(Error::Metadata)
    ));
    let mut altered = payload.clone();
    altered.push(b' ');
    assert!(verify_for_anchor(&altered, &proof.signature, &proof.public_key).is_err());
}
#[test]
fn el_firmante_no_puede_extender_su_autoridad_a_otra_app_o_repositorio() {
    for (field, value) in [("owner", "nb.books"), ("repository", "other/repository")] {
        let mut payload = body();
        payload[field] = json!(value);
        assert!(verify(&payload).is_err());
    }
    let mut payload = body();
    payload["artifacts"][0]["public_key"] = json!("foreign-key");
    assert!(verify(&payload).is_err());
}
#[test]
fn las_fechas_y_versiones_deben_ser_coherentes_y_estables() {
    let valid = verify(&body()).unwrap();
    assert!(valid.current_catalog(700).is_ok());
    assert!(matches!(valid.current_catalog(699), Err(Error::Metadata)));
    for (field, value) in [
        ("expires_at", json!(1000)),
        ("expires_at", json!(1000 + 30 * 86400 + 1)),
        ("version", json!("1.0.0-beta.1")),
        ("version", json!("1.0.0+repacked")),
    ] {
        let mut payload = body();
        payload[field] = value;
        assert!(verify(&payload).is_err());
    }
}
#[test]
fn se_rechazan_inventarios_incompletos_duplicados_y_metadatos_no_revisados() {
    let mut incomplete = body();
    incomplete["artifacts"].as_array_mut().unwrap().pop();
    assert!(verify(&incomplete).is_err());
    for (field, value) in [
        ("filename", json!("otro.tar.gz")),
        ("format", json!("unknown")),
        ("architecture", json!("aarch64")),
        ("tag", json!("v1.0.1")),
        ("app", json!("nb.books")),
    ] {
        let mut payload = body();
        payload["artifacts"][0][field] = value;
        assert!(verify(&payload).is_err());
    }
    let mut duplicate = body();
    duplicate["artifacts"][1]["sha256"] = duplicate["artifacts"][0]["sha256"].clone();
    assert!(verify(&duplicate).is_err());
    let mut extra = body();
    extra["unreviewed"] = json!(true);
    assert!(verify(&extra).is_err());
}
#[test]
fn un_paquete_anterior_no_adquiere_el_contrato_administrado_por_estar_firmado() {
    let mut payload = body();
    payload["version"] = json!("0.9.9");
    for a in payload["artifacts"].as_array_mut().unwrap() {
        for field in ["version", "tag", "id", "filename"] {
            let text = a[field].as_str().unwrap().replace("1.0.0", "0.9.9");
            a[field] = json!(text);
        }
    }
    assert!(verify(&payload).is_err());
}
#[test]
fn los_limites_se_aplican_antes_de_parsear_o_comprobar_firmas() {
    assert!(verify_sound_catalog(&vec![b' '; MAX_PAYLOAD + 1], "").is_err());
    assert!(verify_sound_catalog(b"{}", &"x".repeat(MAX_PROOF + 1)).is_err());
}

fn books_body(key: &str) -> Value {
    let artifacts: Vec<Value> = crate::apps::BOOKS
        .formats
        .iter()
        .map(|f| {
            let filename = (f.filename)("1.0.0");
            let signed = fixture(filename.as_bytes());
            let mut a = json!({
                "id": format!("{}-v1.0.0", f.id), "app": "nb.books", "version": "1.0.0",
                "repository": "nb-digital-hq/nb-books", "tag": "v1.0.0", "filename": filename,
                "platform": f.platform, "architecture": f.architecture, "format": f.format,
                "bytes": signed.bytes, "sha256": signed.sha256, "signature": signed.signature,
                "public_key": key
            });
            if f.format == "tar-gz" {
                a["managed_layout"] = json!("books_linux_v1");
            }
            a
        })
        .collect();
    json!({"schema":1,"owner":"nb.books","repository":"nb-digital-hq/nb-books","version":"1.0.0",
        "issued_at":1000,"expires_at":2000,"artifacts":artifacts})
}

/// El catálogo de Books se acepta con su propia forma y ofrece su `.tar.gz`.
/// El mismo cuerpo presentado como de Sound no pasa: un propietario no habla por otro.
#[test]
fn el_catalogo_de_books_ofrece_su_tar_y_no_vale_como_catalogo_de_sound() {
    let key = fixture(b"key").public_key;
    let payload = serde_json::to_vec(&books_body(&key)).unwrap();
    let proof = fixture(&payload);
    let owner = verify_with(
        &crate::apps::BOOKS,
        &payload,
        &proof.signature,
        &proof.public_key,
    )
    .unwrap();
    let current = owner.current_catalog(1500).unwrap();
    let tar = current
        .managed_artifact("nb.books", "linux", "x86_64")
        .unwrap();
    assert_eq!(tar.format(), "tar-gz");
    assert_eq!(tar.version(), "1.0.0");
    assert!(verify_for_anchor(&payload, &proof.signature, &proof.public_key).is_err());
}
