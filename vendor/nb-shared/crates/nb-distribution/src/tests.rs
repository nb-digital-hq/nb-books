//! Ensayos aislados de nb-distribution; las respuestas de fixtures no se anuncian como capacidades reales.

use crate::{Artifact, Cache, CacheState, CancellationToken, Catalog, Error, download::test_fetch};
use base64::{Engine, engine::general_purpose::STANDARD};
use blake2::Blake2b512;
use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

/// Crea una raíz de ensayo con los mismos permisos privados que exige producción.
///
/// # Panics
///
/// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
pub(crate) fn private_temp() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(temp.path(), fs::Permissions::from_mode(0o700)).unwrap();
    }
    temp
}
/// Firma bytes sintéticos del ensayo sin ofrecerlos como release real.
pub(crate) fn fixture(data: &[u8]) -> Artifact {
    let signing = SigningKey::from_bytes(&[42; 32]);
    let id = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let mut key = b"Ed".to_vec();
    key.extend(id);
    key.extend(signing.verifying_key().as_bytes());
    let prehash = Blake2b512::digest(data);
    let sig = signing.sign(&prehash).to_bytes();
    let comment = "timestamp:1\tfile:fixture.bin";
    let global = signing.sign(&[sig.as_slice(), comment.as_bytes()].concat());
    let mut packet = b"ED".to_vec();
    packet.extend(id);
    packet.extend(sig);
    let key = STANDARD.encode(format!(
        "untrusted comment: fixture key\n{}\n",
        STANDARD.encode(key)
    ));
    let signature = STANDARD.encode(format!(
        "untrusted comment: fixture signature\n{}\ntrusted comment: {}\n{}\n",
        STANDARD.encode(packet),
        comment,
        STANDARD.encode(global.to_bytes())
    ));
    Artifact {
        reviewed: true,
        shared_model: false,
        offered: true,
        id: "fixture".into(),
        app: "nb.sound".into(),
        version: "0.0.1".into(),
        repository: "nb-digital-hq/nb-sound".into(),
        tag: "v0.0.1".into(),
        filename: "fixture.bin".into(),
        platform: "linux".into(),
        architecture: "x86_64".into(),
        format: "tar-gz".into(),
        bytes: data.len() as u64,
        sha256: format!("{:x}", Sha256::digest(data)),
        signature,
        public_key: key,
        managed_layout: None,
    }
}
/// Escribe evidencia sintética con permisos privados para el ensayo.
///
/// # Panics
///
/// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
pub(crate) fn private_write(path: &std::path::Path, data: &[u8]) {
    fs::write(path, data).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }
}
/// Sirve una respuesta HTTP local controlada para verificar integridad y rangos.
///
/// # Panics
///
/// El ensayo falla si su fixture o una respuesta real incumplen las invariantes comprobadas.
pub(crate) fn serve(
    status: &str,
    headers: &str,
    body: Vec<u8>,
    range: Option<u64>,
) -> (String, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/fixture", listener.local_addr().unwrap());
    let response = format!("HTTP/1.1 {status}\r\nConnection: close\r\n{headers}\r\n");
    let worker = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut stream = loop {
            if let Ok((stream, _)) = listener.accept() {
                break stream;
            }
            assert!(Instant::now() < deadline, "expected fixture request");
            thread::sleep(Duration::from_millis(5));
        };
        // Winsock hereda el modo no bloqueante del listener; read_timeout solo
        // acota lecturas bloqueantes. No depender de la semántica Unix de accept.
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut request = Vec::new();
        let mut buffer = [0; 1024];
        while !request.ends_with(b"\r\n\r\n") {
            let n = stream.read(&mut buffer).unwrap();
            assert!(n > 0);
            request.extend_from_slice(&buffer[..n]);
            assert!(request.len() < 16384);
        }
        let request = String::from_utf8(request).unwrap().to_lowercase();
        match range {
            Some(start) => assert!(request.contains(&format!("range: bytes={start}-\r\n"))),
            None => assert!(!request.contains("\r\nrange:")),
        }
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.write_all(&body);
    });
    (url, worker)
}
#[test]
fn catalogo_fijado_con_sound_y_selfcare() {
    let catalog = Catalog::bundled().unwrap();
    assert_eq!(catalog.artifacts.len(), 15);
    // Cada propietario publica con su clave: ninguna app queda sin publicación.
    assert!(catalog.unavailable.is_empty());
    for (app, id) in [
        ("nb.books", "books-linux-x64-tar-v1.0.0"),
        ("nb.sound", "sound-linux-x64-tar-v1.0.0"),
        ("nb.selfcare", "selfcare-linux-x64-tar-v1.0.0"),
    ] {
        let managed = catalog.managed_artifact(app, "linux", "x86_64").unwrap();
        assert_eq!(managed.version(), "1.0.0");
        assert_eq!(managed.id(), id);
    }
    assert!(
        catalog
            .managed_artifact("nb.sound", "windows", "x86_64")
            .is_none()
    );
    assert_eq!(
        catalog
            .artifacts
            .iter()
            .filter(|a| a.supports_managed_installation())
            .count(),
        3
    );
    for a in catalog.artifacts {
        let repo = match a.app.as_str() {
            "nb.books" => "nb-books",
            "nb.sound" => "nb-sound",
            _ => "nb-selfcare",
        };
        assert!(a.url().starts_with(&format!(
            "https://github.com/nb-digital-hq/{repo}/releases/download/{}/",
            a.tag
        )));
    }
}
#[test]
fn catalogo_rechaza_rutas_tamanos_y_claves_invalidos() {
    let a = fixture(b"fixture");
    a.validate().unwrap();
    for filename in ["../escape", "/tmp/x", "a\\b", ".hidden"] {
        let mut bad = a.clone();
        bad.filename = filename.into();
        assert!(bad.validate().is_err());
    }
    let mut bad = a.clone();
    bad.sha256 = "../x".into();
    assert!(bad.validate().is_err());
    let mut bad = a.clone();
    bad.public_key = "invalid".into();
    assert!(bad.validate().is_err());
    let mut bad = a.clone();
    bad.bytes = 0;
    assert!(bad.validate().is_err());
    let mut bad = a.clone();
    bad.repository = "another/repository".into();
    assert!(bad.validate().is_err());
}
#[tokio::test]
async fn descarga_firmada_y_estado_sin_red() {
    let data = b"contenido de ensayo; no es una aplicacion";
    let a = fixture(data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    assert_eq!(cache.status(&a).unwrap(), CacheState::Absent);
    let (url, worker) = serve(
        "200 OK",
        &format!("Content-Length: {}\r\n", data.len()),
        data.to_vec(),
        None,
    );
    assert_eq!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {})
            .await
            .unwrap(),
        CacheState::Ready { bytes: a.bytes }
    );
    worker.join().unwrap();
    // El servidor ya terminó: esta segunda operación no debe consultar la red.
    assert_eq!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {})
            .await
            .unwrap(),
        CacheState::Ready { bytes: a.bytes }
    );
    let ready = temp.path().join(format!("{}.package", a.sha256));
    let mut changed = data.to_vec();
    changed[0] ^= 1;
    private_write(&ready, &changed);
    assert_eq!(cache.status(&a).unwrap(), CacheState::Corrupt);
    cache.discard(&a).unwrap();
    assert_eq!(cache.status(&a).unwrap(), CacheState::Absent);
}
#[tokio::test]
async fn pausa_y_reanudacion_validan_el_rango_y_la_firma() {
    let data = vec![73u8; 512 * 1024];
    let a = fixture(&data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    let cancel = CancellationToken::new();
    let sender = cancel.clone();
    let (url, worker) = serve(
        "200 OK",
        &format!("Content-Length: {}\r\n", data.len()),
        data.clone(),
        None,
    );
    assert!(matches!(
        test_fetch(&url, &a, &cache, &cancel, |p| {
            if p.bytes > 0 {
                sender.cancel();
            }
        })
        .await,
        Err(Error::Paused)
    ));
    worker.join().unwrap();
    let CacheState::Partial { bytes } = cache.status(&a).unwrap() else {
        panic!("no partial")
    };
    assert!(bytes > 0 && bytes < a.bytes);
    let remaining = data[bytes as usize..].to_vec();
    let (url, worker) = serve(
        "206 Partial Content",
        &format!(
            "Content-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\n",
            remaining.len(),
            bytes,
            a.bytes - 1,
            a.bytes
        ),
        remaining,
        Some(bytes),
    );
    assert!(matches!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
        Ok(CacheState::Ready { .. })
    ));
    worker.join().unwrap();
}
#[tokio::test]
async fn si_el_servidor_ignora_range_reinicia_sin_concatenar() {
    let data = b"contenido firmado completo";
    let a = fixture(data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    private_write(&temp.path().join(format!("{}.part", a.sha256)), b"wrong");
    let (url, worker) = serve(
        "200 OK",
        &format!("Content-Length: {}\r\n", data.len()),
        data.to_vec(),
        Some(5),
    );
    assert!(matches!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
        Ok(CacheState::Ready { .. })
    ));
    worker.join().unwrap();
}
#[tokio::test]
async fn errores_http_no_destruyen_el_parcial() {
    let data = b"contenido firmado completo";
    let a = fixture(data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    let path = temp.path().join(format!("{}.part", a.sha256));
    private_write(&path, b"conte");
    for (status, headers) in [
        ("404 Not Found", "Content-Length: 0\r\n"),
        (
            "302 Found",
            "Content-Length: 0\r\nLocation: http://127.0.0.1/else\r\n",
        ),
        (
            "206 Partial Content",
            "Content-Length: 0\r\nContent-Range: bytes 0-0/1\r\n",
        ),
        ("200 OK", "Content-Length: 0\r\n"),
        ("200 OK", "Content-Encoding: gzip\r\n"),
    ] {
        let (url, worker) = serve(status, headers, Vec::new(), Some(5));
        assert!(matches!(
            test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
            Err(Error::Http)
        ));
        worker.join().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"conte");
    }
}
#[tokio::test]
async fn corte_de_red_conserva_bytes_y_no_publica() {
    let data = b"contenido de firma";
    let a = fixture(data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    let (url, worker) = serve(
        "200 OK",
        &format!("Content-Length: {}\r\n", data.len()),
        data[..5].to_vec(),
        None,
    );
    assert!(matches!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
        Err(Error::Network)
    ));
    worker.join().unwrap();
    assert_eq!(cache.status(&a).unwrap(), CacheState::Partial { bytes: 5 });
}
#[tokio::test]
async fn ultimo_bloque_sin_commit_se_recupera_sin_red() {
    let data = b"bytes ya descargados";
    let a = fixture(data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    private_write(&temp.path().join(format!("{}.part", a.sha256)), data);
    assert!(matches!(
        test_fetch(
            "http://127.0.0.1:1/no-network",
            &a,
            &cache,
            &CancellationToken::new(),
            |_| {}
        )
        .await,
        Ok(CacheState::Ready { .. })
    ));
}
#[tokio::test]
async fn firma_comentario_y_bytes_danados_nunca_se_publican() {
    let data = b"contenido autentico";
    for variant in 0..3 {
        let mut a = fixture(data);
        let mut actual = data.to_vec();
        match variant {
            0 => {
                actual[0] ^= 1;
            }
            1 => {
                a = fixture(b"otra firma distinta");
                a.bytes = data.len() as u64;
                a.sha256 = format!("{:x}", Sha256::digest(data));
            }
            _ => {
                let encoded = String::from_utf8(STANDARD.decode(&a.signature).unwrap())
                    .unwrap()
                    .replace("timestamp:1", "timestamp:2");
                a.signature = STANDARD.encode(encoded);
            }
        }
        let temp = private_temp();
        let cache = Cache::open(temp.path()).unwrap();
        let (url, worker) = serve(
            "200 OK",
            &format!("Content-Length: {}\r\n", actual.len()),
            actual,
            None,
        );
        assert!(matches!(
            test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
            Err(Error::Integrity)
        ));
        worker.join().unwrap();
        assert!(!temp.path().join(format!("{}.package", a.sha256)).exists());
    }
}
#[tokio::test]
async fn bloqueo_exclusivo_y_cancelacion_previa() {
    let a = fixture(b"x");
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    let lock = cache.lock(&a).unwrap();
    assert!(matches!(cache.status(&a), Err(Error::Busy)));
    drop(lock);
    let token = CancellationToken::new();
    token.cancel();
    assert!(matches!(
        test_fetch("http://127.0.0.1:1/no-network", &a, &cache, &token, |_| {}).await,
        Err(Error::Paused)
    ));
    assert_eq!(cache.status(&a).unwrap(), CacheState::Absent);
}
#[cfg(unix)]
#[test]
fn rechaza_directorios_publicos_symlinks_y_enlaces_duros() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let temp = private_temp();
    let a = fixture(b"x");
    let public = temp.path().join("public");
    fs::create_dir(&public).unwrap();
    fs::set_permissions(&public, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(Cache::open(&public), Err(Error::UnsafeCache)));
    let alias = temp.path().join("alias");
    symlink(temp.path(), &alias).unwrap();
    assert!(matches!(Cache::open(&alias), Err(Error::UnsafeCache)));
    let cache = Cache::open(temp.path()).unwrap();
    let target = temp.path().join("personal");
    private_write(&target, b"preservar");
    let part = temp.path().join(format!("{}.part", a.sha256));
    symlink(&target, &part).unwrap();
    assert!(matches!(cache.discard(&a), Err(Error::UnsafeCache)));
    fs::remove_file(&part).unwrap();
    fs::hard_link(&target, &part).unwrap();
    assert!(matches!(cache.discard(&a), Err(Error::UnsafeCache)));
    assert_eq!(fs::read(&target).unwrap(), b"preservar");
}

#[cfg(unix)]
#[tokio::test]
async fn el_cache_abierto_no_sigue_la_sustitucion_de_su_ruta() {
    use std::os::unix::fs::symlink;
    let temp = private_temp();
    let root = temp.path().join("cache");
    let moved = temp.path().join("moved");
    let victim = private_temp();
    let cache = Cache::open(&root).unwrap();
    fs::rename(&root, &moved).unwrap();
    symlink(victim.path(), &root).unwrap();
    let data = b"cache anclado al descriptor";
    let a = fixture(data);
    let (url, worker) = serve(
        "200 OK",
        &format!("Content-Length: {}\r\n", data.len()),
        data.to_vec(),
        None,
    );
    assert!(matches!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
        Ok(CacheState::Ready { .. })
    ));
    worker.join().unwrap();
    assert!(moved.join(format!("{}.package", a.sha256)).exists());
    assert_eq!(fs::read_dir(victim.path()).unwrap().count(), 0);
}

#[tokio::test]
async fn rechaza_cuerpo_mayor_al_limite_aunque_no_haya_content_length() {
    let data = b"paquete";
    let a = fixture(data);
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    let (url, worker) = serve(
        "200 OK",
        "",
        b"paquete con bytes adicionales".to_vec(),
        None,
    );
    assert!(matches!(
        test_fetch(&url, &a, &cache, &CancellationToken::new(), |_| {}).await,
        Err(Error::Http)
    ));
    worker.join().unwrap();
    assert!(!temp.path().join(format!("{}.package", a.sha256)).exists());
}

#[test]
fn deserializar_metadatos_no_les_otorga_confianza() {
    let original = fixture(b"payload");
    let mut json = serde_json::to_value(&original).unwrap();
    assert!(json.get("reviewed").is_none());
    let external: Artifact = serde_json::from_value(json.clone()).unwrap();
    let temp = private_temp();
    let cache = Cache::open(temp.path()).unwrap();
    assert!(matches!(cache.status(&external), Err(Error::Catalog)));
    json["reviewed"] = true.into();
    assert!(serde_json::from_value::<Artifact>(json).is_err());
}
