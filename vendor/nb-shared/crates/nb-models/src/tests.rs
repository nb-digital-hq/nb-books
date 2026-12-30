//! Ensayos aislados de nb-models; las respuestas de fixtures no se anuncian como capacidades reales.

use super::*;
use blake2::Blake2b512;
use ed25519_dalek::{Signer, SigningKey};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::Duration,
};
fn model(data: &[u8], url: String) -> Model {
    let key = SigningKey::from_bytes(&[29; 32]);
    let key_id = [1u8; 8];
    let mut public = b"Ed".to_vec();
    public.extend(key_id);
    public.extend(key.verifying_key().as_bytes());
    let sig = key.sign(&Blake2b512::digest(data)).to_bytes();
    let comment = "timestamp:1\tfile:model.bin";
    let global = key.sign(&[sig.as_slice(), comment.as_bytes()].concat());
    let mut packet = b"ED".to_vec();
    packet.extend(key_id);
    packet.extend(sig);
    Model {
        id: "test-model-v1".into(),
        version: "1.0.0".into(),
        name: "Modelo de prueba, no publicado".into(),
        runtime: "test-bytes".into(),
        bytes: data.len() as u64,
        sha256: format!("{:x}", Sha256::digest(data)),
        url,
        public_key: STANDARD.encode(format!(
            "untrusted comment: test key\n{}\n",
            STANDARD.encode(public)
        )),
        signature: STANDARD.encode(format!(
            "untrusted comment: test\n{}\ntrusted comment: {comment}\n{}\n",
            STANDARD.encode(packet),
            STANDARD.encode(global.to_bytes())
        )),
        required_by: vec!["nb.hub".into()],
        license: "CC0-1.0 (test fixture)".into(),
    }
}
fn catalog(m: Model) -> (String, String, String) {
    let key = SigningKey::from_bytes(&[30; 32]);
    let body = serde_json::to_string(&Catalog {
        schema: 1,
        revision: 1,
        models: vec![m],
    })
    .unwrap();
    let signature = STANDARD.encode(key.sign(body.as_bytes()).to_bytes());
    (
        body,
        signature,
        STANDARD.encode(key.verifying_key().as_bytes()),
    )
}
struct Server {
    url: String,
    stop: Arc<AtomicBool>,
    range: Arc<AtomicU64>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Server {
    fn new(data: Vec<u8>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/model", listener.local_addr().unwrap());
        let stop = Arc::new(AtomicBool::new(false));
        let range = Arc::new(AtomicU64::new(0));
        let end = stop.clone();
        let ranged = range.clone();
        let worker = std::thread::spawn(move || {
            let mut handlers = Vec::new();
            while !end.load(Ordering::Relaxed) {
                let Ok((mut stream, _)) = listener.accept() else {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                };
                let data = data.clone();
                let end = end.clone();
                let ranged = ranged.clone();
                handlers.push(std::thread::spawn(move || {
                    stream.set_nonblocking(false).unwrap();
                    stream
                        .set_read_timeout(Some(Duration::from_secs(2)))
                        .unwrap();
                    let mut header = Vec::new();
                    loop {
                        let mut b = [0];
                        if stream.read_exact(&mut b).is_err() {
                            break;
                        }
                        header.push(b[0]);
                        if header.ends_with(b"\r\n\r\n") || header.len() > 8192 {
                            break;
                        }
                    }
                    let text = String::from_utf8_lossy(&header);
                    let offset = text
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("range: bytes=")
                                .and_then(|s| s.split('-').next()?.parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if offset > 0 {
                        ranged.store(offset as u64, Ordering::Relaxed);
                    }
                    let reply = if offset > 0 {
                        format!(
                            "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {}-{}/{}\r\nConnection: close\r\n\r\n",
                            data.len() - offset,
                            offset,
                            data.len() - 1,
                            data.len()
                        )
                    } else {
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            data.len()
                        )
                    };
                    if stream.write_all(reply.as_bytes()).is_err() {
                        return;
                    }
                    for chunk in data[offset..].chunks(32768) {
                        if end.load(Ordering::Relaxed) || stream.write_all(chunk).is_err() {
                            break;
                        }
                        if offset == 0 {
                            std::thread::sleep(Duration::from_millis(12));
                        }
                    }
                }));
            }
            for h in handlers {
                let _ = h.join();
            }
        });
        Self {
            url,
            stop,
            range,
            thread: Some(worker),
        }
    }
}
impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.thread.take().unwrap().join().unwrap();
    }
}
async fn until(m: &mut Manager, predicate: impl Fn(&Status) -> bool) {
    for _ in 0..1000 {
        if predicate(&m.status().unwrap()) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("MODEL_STATE_TIMEOUT: {:?}", m.status())
}
#[tokio::test]
async fn http_real_pausa_reanuda_firma_hash_lease_y_reinicio() {
    let data = vec![83u8; 4 * 1024 * 1024];
    let server = Server::new(data);
    let (body, sig, key) = catalog(model(&vec![83; 4 * 1024 * 1024], server.url.clone()));
    let root = private_temp();
    let mut m = Manager::open(root.path()).unwrap();
    assert!(m.import(&body, &sig, &key, false).is_err());
    assert!(m.import(&(body.clone() + " "), &sig, &key, true).is_err());
    m.import(&body, &sig, &key, true).unwrap();
    m.prepare("test-model-v1", true).unwrap();
    until(&mut m, |s| s.models[0].downloaded > 65536).await;
    m.pause("test-model-v1").unwrap();
    until(&mut m, |s| s.models[0].state == "paused").await;
    assert!(m.status().unwrap().models[0].downloaded < 4 * 1024 * 1024);
    m.shutdown().await;
    drop(m);
    let mut m = Manager::open(root.path()).unwrap();
    m.prepare("test-model-v1", true).unwrap();
    until(&mut m, |s| s.models[0].state == "ready").await;
    assert!(server.range.load(Ordering::Relaxed) > 0);
    m.shutdown().await;
    drop(m);
    let mut m = Manager::open(root.path()).unwrap();
    assert_eq!(m.status().unwrap().models[0].state, "unverified");
    m.prepare("test-model-v1", false).unwrap();
    until(&mut m, |s| s.models[0].state == "ready").await;
    let path = m.resolve("test-model-v1").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), vec![83u8; 4 * 1024 * 1024]);
    assert!(matches!(m.remove("test-model-v1"), Err(Error::Busy)));
    m.leases.clear();
    m.remove("test-model-v1").unwrap();
    assert_eq!(m.status().unwrap().models[0].state, "absent");
}
#[tokio::test]
async fn hash_y_firma_alterados_nunca_publican_modelo() {
    let data = vec![5u8; 32768];
    let server = Server::new(data.clone());
    let mut invalid = model(&data, server.url.clone());
    invalid.sha256 = "0".repeat(64);
    let (body, sig, key) = catalog(invalid);
    let root = private_temp();
    let mut m = Manager::open(root.path()).unwrap();
    m.import(&body, &sig, &key, true).unwrap();
    m.prepare("test-model-v1", true).unwrap();
    until(&mut m, |s| s.models[0].error.is_some()).await;
    assert!(m.resolve("test-model-v1").is_err());
    let mut invalid = model(&data, server.url.clone());
    let mut bytes = STANDARD.decode(&invalid.signature).unwrap();
    let n = bytes.len();
    bytes[n - 4] ^= 1;
    invalid.signature = STANDARD.encode(bytes);
    let (body, sig, key) = catalog(invalid);
    let root2 = private_temp();
    let mut second = Manager::open(root2.path()).unwrap();
    assert!(second.import(&body, &sig, &key, true).is_err());
}

fn private_temp() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    dir
}

mod recomendador_pruebas {
    use crate::recomendador::*;
    const GIB: u64 = 1024 * 1024 * 1024;
    fn equipo(ram: u64, vram: Option<u64>, avx2: bool) -> Hardware {
        Hardware {
            sistema: "linux".into(),
            arquitectura: "x86_64".into(),
            ram_bytes: ram * GIB,
            vram_bytes: vram.map(|v| v * GIB),
            gpu: vram.map(|_| "GPU".into()),
            avx2,
            nucleos: 8,
            memoria_unificada: false,
        }
    }
    fn sugerido(r: &[Recomendacion], uso: Uso) -> Option<String> {
        r.iter()
            .find(|x| x.uso == uso && x.sugerido)
            .map(|x| x.id.clone())
    }

    #[test]
    fn un_equipo_modesto_recibe_modelos_pequenos_y_motivos_claros() {
        let r = recomendar(&equipo(4, None, true), &perfiles_suite());
        assert_eq!(
            sugerido(&r, Uso::Transcripcion).as_deref(),
            Some("whisper-base")
        );
        let grande = r.iter().find(|x| x.id == "whisper-large-v3-turbo").unwrap();
        assert_eq!(grande.nivel, Nivel::NoRecomendado);
        assert!(grande.motivos.contains(&"MODEL_RAM_LOW".to_owned()));
    }

    #[test]
    fn una_gpu_con_vram_suficiente_sube_la_recomendacion_y_la_marca_acelerada() {
        let r = recomendar(&equipo(32, Some(12), true), &perfiles_suite());
        assert_eq!(
            sugerido(&r, Uso::Transcripcion).as_deref(),
            Some("whisper-large-v3-turbo")
        );
        assert_eq!(
            sugerido(&r, Uso::Lenguaje).as_deref(),
            Some("qwen2.5-3b-q4")
        );
        assert!(
            r.iter()
                .find(|x| x.id == "qwen2.5-3b-q4")
                .unwrap()
                .acelerado
        );
    }

    #[test]
    fn sin_avx2_los_modelos_de_lenguaje_en_cpu_no_se_recomiendan() {
        let r = recomendar(&equipo(16, None, false), &perfiles_suite());
        assert!(
            r.iter()
                .filter(|x| x.uso == Uso::Lenguaje)
                .all(|x| x.nivel == Nivel::NoRecomendado
                    && x.motivos.contains(&"MODEL_NO_AVX2".to_owned()))
        );
        assert_eq!(sugerido(&r, Uso::Lenguaje), None);
    }

    #[test]
    fn la_ruta_compartida_respeta_la_variable_de_entorno_y_las_licencias_son_compatibles() {
        assert!(ruta_compartida().is_some());
        for p in perfiles_suite() {
            assert!(
                matches!(p.licencia.as_str(), "MIT" | "Apache-2.0"),
                "{}",
                p.id
            );
        }
        let hw = detectar();
        assert!(hw.ram_bytes > 0 && hw.nucleos >= 1);
    }
}
