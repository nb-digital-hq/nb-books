//! Ensayos aislados de nb-mesh; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
fn root() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    dir
}
#[tokio::test]
async fn cancelar_una_confirmacion_aceptada_impide_el_commit_y_retira_el_incompleto() {
    let root = root();
    let node = Node::start(
        root.path(),
        "127.0.0.1".into(),
        0,
        "Prueba".into(),
        false,
        true,
        None,
    )
    .await
    .unwrap();
    let id = "a".repeat(32);
    let peer = "b".repeat(64);
    node.inner
        .add_pending(
            id.clone(),
            peer.clone(),
            "Par".into(),
            "123456".into(),
            now() + 120,
        )
        .unwrap();
    node.confirm(&id, "123456", true, vec![Scope::presence()])
        .unwrap();
    // Commit local previo al intercambio final. Cancelar aún no debe dejar confianza.
    node.inner
        .authorize(
            &id,
            &peer,
            "Par".into(),
            "127.0.0.1:12345".parse().unwrap(),
            vec![Scope::presence()],
        )
        .unwrap();
    node.confirm(&id, "123456", false, vec![]).unwrap();
    assert!(node.inner.online(&peer, Some(&id)).is_err());
    assert!(node.inner.trusted(&peer).is_err());
    node.stop().await;
    let store = Store::open(root.path()).unwrap();
    assert!(store.record.peers.is_empty());
}
#[tokio::test]
async fn codigo_erroneo_no_admite_reintento_de_consentimiento_y_los_ambitos_son_cerrados() {
    let root = root();
    let node = Node::start(
        root.path(),
        "127.0.0.1".into(),
        0,
        "Prueba".into(),
        false,
        true,
        None,
    )
    .await
    .unwrap();
    let id = "a".repeat(32);
    node.inner
        .add_pending(
            id.clone(),
            "b".repeat(64),
            "Par".into(),
            "123456".into(),
            now() + 120,
        )
        .unwrap();
    assert!(matches!(
        node.confirm(&id, "654321", true, vec![Scope::presence()]),
        Err(Error::Rejected)
    ));
    assert!(
        node.confirm(&id, "123456", true, vec![Scope::presence()])
            .is_err()
    );
    node.stop().await;
}
#[cfg(unix)]
#[test]
fn no_se_sigue_un_enlace_ni_se_acepta_un_directorio_publico() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = root();
    let link = root.path().join("link");
    symlink(root.path(), &link).unwrap();
    assert!(Store::open(&link).is_err());
    std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(Store::open(root.path()).is_err());
}
#[tokio::test]
async fn registro_publico_no_contiene_la_clave_privada_y_rechaza_un_destino_no_local() {
    let root = root();
    let node = Node::start(
        root.path(),
        "127.0.0.1".into(),
        0,
        "Prueba".into(),
        false,
        true,
        None,
    )
    .await
    .unwrap();
    let invitation = node.invitation(120).unwrap();
    let MeshReply::Invitation { uri, .. } = invitation else {
        panic!("invitation");
    };
    let mut decoded = Invitation::decode(&uri).unwrap();
    decoded.address = "8.8.8.8:443".into();
    assert!(Invitation::decode(&decoded.encode().unwrap()).is_err());
    let public = std::fs::read_to_string(root.path().join("mesh.json")).unwrap();
    assert!(!public.contains("PRIVATE"));
    assert!(!public.contains(&uri));
    assert!(!public.contains(&decoded.code));
    node.stop().await;
}
#[tokio::test]
async fn el_puerto_fijo_ocupado_no_impide_arrancar_el_nodo() {
    // Si el puerto ya estaba ocupado por otro programa, la prueba vale igual.
    let _ocupado = std::net::TcpListener::bind(("127.0.0.1", PREFERRED_PORT));
    let root = root();
    let node = Node::start(
        root.path(),
        "127.0.0.1".into(),
        PREFERRED_PORT,
        "Prueba".into(),
        false,
        true,
        None,
    )
    .await
    .unwrap();
    let puerto = node.inner.address.port();
    assert_ne!(puerto, PREFERRED_PORT);
    assert_ne!(puerto, 0);
}

#[test]
fn prioriza_la_lan_sobre_el_puente_virtual() {
    let puente = "192.168.122.1".parse().unwrap();
    let lan = "192.168.50.119".parse().unwrap();
    let mut ips = [puente, lan];
    priorizar_interfaz(&mut ips, Some(lan));
    assert_eq!(ips, [lan, puente]);
}
