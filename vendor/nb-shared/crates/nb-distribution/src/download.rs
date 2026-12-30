//! Distribución autenticada y almacenes por usuario, separados de datos y migraciones de las apps.

use crate::{Artifact, Cache, CacheState, Error, Result};
use reqwest::{Client, StatusCode, Url, header};
use serde::Serialize;
use std::{
    io::{Seek, SeekFrom, Write},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
/// Bytes recibidos y total autenticado del artefacto en preparación.
pub struct Progress {
    pub bytes: u64,
    pub total: u64,
}
/// Transporte explícito; nunca se crea ni se usa al abrir el hub o el host local.
pub struct Downloader {
    client: Client,
}
fn trusted_url(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port_or_known_default() == Some(443)
        && matches!(
            url.host_str(),
            Some(
                "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            )
        )
}
impl Downloader {
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(30))
            .timeout(Duration::from_secs(900))
            .user_agent("NB-Hub/0.1")
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() >= 5 || !trusted_url(attempt.url()) {
                    attempt.stop()
                } else {
                    attempt.follow()
                }
            }))
            .build()
            .map_err(|_| Error::Network)?;
        Ok(Self { client })
    }

    /// Consulta explícita: no se ejecuta al iniciar el host ni al cargar la UI.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub async fn sound_catalog(&self) -> Result<crate::OwnerCatalog> {
        self.owner_catalog("nb.sound").await
    }

    /// El catálogo firmado de una aplicación conocida, desde su ruta fijada.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub async fn owner_catalog(&self, app: &str) -> Result<crate::OwnerCatalog> {
        let spec = crate::apps::spec(app).ok_or(Error::Metadata)?;
        let url = spec.catalog_url;
        let proof_url = format!("{url}.sig");
        let (body, proof) = tokio::try_join!(
            self.small(url, crate::metadata::MAX_PAYLOAD),
            self.small(&proof_url, crate::metadata::MAX_PROOF)
        )?;
        let proof = std::str::from_utf8(&proof).map_err(|_| Error::Metadata)?;
        let catalog = crate::verify_owner_catalog(spec.id, &body, proof)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| Error::Metadata)?
            .as_secs();
        catalog.current_catalog(now)?;
        Ok(catalog)
    }

    async fn small(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        let mut response = self
            .client
            .get(url)
            .header(header::ACCEPT_ENCODING, "identity")
            .timeout(Duration::from_secs(15))
            .send()
            .await
            .map_err(|_| Error::Network)?;
        if response.status() != StatusCode::OK
            || response.headers().contains_key(header::CONTENT_RANGE)
            || response
                .headers()
                .get(header::CONTENT_ENCODING)
                .is_some_and(|v| v != "identity")
            || response.content_length().is_some_and(|n| n > limit as u64)
        {
            return Err(Error::Http);
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| Error::Network)? {
            if body.len().saturating_add(chunk.len()) > limit {
                return Err(Error::Http);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
    /// Solo prepara un contenido verificado; la app sigue sin estar instalada.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub async fn prepare(
        &self,
        artifact: &Artifact,
        cache: &Cache,
        cancel: &CancellationToken,
        progress: impl FnMut(Progress),
    ) -> Result<CacheState> {
        let url = artifact.url();
        if !trusted_url(&Url::parse(&url).map_err(|_| Error::Catalog)?) {
            return Err(Error::Catalog);
        }
        self.fetch(&url, artifact, cache, cancel, progress).await
    }
    /// URL autenticada por el catálogo de modelos. HTTPS sin redirecciones; HTTP
    /// de loopback solo mediante consentimiento explícito en compilaciones de desarrollo.
    ///
    /// # Errors
    ///
    /// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
    pub async fn prepare_model(
        &self,
        url: &str,
        artifact: &Artifact,
        cache: &Cache,
        cancel: &CancellationToken,
        progress: impl FnMut(Progress),
        development_loopback: bool,
    ) -> Result<CacheState> {
        // La verificación offline no necesita autorizar de nuevo un transporte HTTP.
        // No se abre la red cuando los bytes completos ya están presentes.
        if !artifact.shared_model {
            return Err(Error::Catalog);
        }
        {
            let locked = cache.lock(artifact)?;
            match locked.status_control(Some(cancel))? {
                ready @ CacheState::Ready { .. } => return Ok(ready),
                CacheState::Corrupt => return Err(Error::Integrity),
                _ => {}
            }
        }
        let parsed = Url::parse(url).map_err(|_| Error::Catalog)?;
        let loopback = cfg!(debug_assertions)
            && development_loopback
            && parsed.scheme() == "http"
            && matches!(parsed.host_str(), Some("127.0.0.1" | "[::1]"));
        if !artifact.shared_model
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.fragment().is_some()
            || (parsed.scheme() != "https" && !loopback)
        {
            return Err(Error::Catalog);
        }
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(30))
            .timeout(Duration::from_secs(3600))
            .build()
            .map_err(|_| Error::Network)?;
        Self { client }
            .fetch(url, artifact, cache, cancel, progress)
            .await
    }
    async fn fetch(
        &self,
        url: &str,
        artifact: &Artifact,
        cache: &Cache,
        cancel: &CancellationToken,
        mut progress: impl FnMut(Progress),
    ) -> Result<CacheState> {
        let lock = cache.lock(artifact)?;
        let mut offset = match lock.status_control(Some(cancel))? {
            ready @ CacheState::Ready { .. } => return Ok(ready),
            CacheState::Corrupt => return Err(Error::Integrity),
            CacheState::Partial { bytes } => bytes,
            CacheState::Absent => 0,
        };
        if cancel.is_cancelled() {
            return Err(Error::Paused);
        }
        let mut file = lock.writer()?;
        // Caída después del último bloque y antes del commit: no hace falta red.
        if offset == artifact.bytes {
            lock.publish_control(&mut file, Some(cancel))?;
            return Ok(CacheState::Ready { bytes: offset });
        }
        let mut request = self
            .client
            .get(url)
            .header(header::ACCEPT_ENCODING, "identity");
        if offset > 0 {
            request = request.header(header::RANGE, format!("bytes={offset}-"));
        }
        let mut response = tokio::select! {
            biased;
            _ = cancel.cancelled() => return Err(Error::Paused),
            result = request.send() => result.map_err(|_| Error::Network)?,
        };
        // Validar primero: ningún 3xx/4xx/5xx o rango distinto destruye el parcial.
        let (start, length) = validate_response(&response, offset, artifact.bytes)?;
        if start == 0 {
            file.set_len(0).map_err(|_| Error::Io)?;
            offset = 0;
        }
        file.seek(SeekFrom::Start(offset)).map_err(|_| Error::Io)?;
        progress(Progress {
            bytes: offset,
            total: artifact.bytes,
        });
        let mut received = 0u64;
        loop {
            let chunk = tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    lock.checkpoint(&file)?;
                    return Err(Error::Paused);
                },
                result = response.chunk() => result.map_err(|_| Error::Network)?,
            };
            let Some(chunk) = chunk else {
                break;
            };
            let count = chunk.len() as u64;
            if received + count > length || offset + count > artifact.bytes {
                return Err(Error::Http);
            }
            file.write_all(&chunk).map_err(|_| Error::Io)?;
            received += count;
            offset += count;
            progress(Progress {
                bytes: offset,
                total: artifact.bytes,
            });
        }
        lock.checkpoint(&file)?;
        if received != length || offset != artifact.bytes {
            return Err(Error::Network);
        }
        // Publicación solo tras tamaño, SHA-256 y ambas firmas minisign.
        lock.publish_control(&mut file, Some(cancel))?;
        Ok(CacheState::Ready { bytes: offset })
    }
}
fn validate_response(response: &reqwest::Response, offset: u64, total: u64) -> Result<(u64, u64)> {
    let headers = response.headers();
    if headers
        .get(header::CONTENT_ENCODING)
        .is_some_and(|v| v != "identity")
    {
        return Err(Error::Http);
    }
    let (start, length) = match response.status() {
        StatusCode::OK if !headers.contains_key(header::CONTENT_RANGE) => (0, total),
        StatusCode::PARTIAL_CONTENT if offset > 0 => {
            let range = headers
                .get(header::CONTENT_RANGE)
                .and_then(|v| v.to_str().ok())
                .ok_or(Error::Http)?;
            let (start, end, actual_total) = parse_range(range).ok_or(Error::Http)?;
            if start != offset || end != total - 1 || actual_total != total {
                return Err(Error::Http);
            }
            (start, total - start)
        }
        _ => return Err(Error::Http),
    };
    if let Some(length_header) = headers.get(header::CONTENT_LENGTH)
        && length_header
            .to_str()
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            != Some(length)
    {
        return Err(Error::Http);
    }
    Ok((start, length))
}
fn parse_range(value: &str) -> Option<(u64, u64, u64)> {
    let (range, total) = value.strip_prefix("bytes ")?.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start: u64 = start.parse().ok()?;
    let end: u64 = end.parse().ok()?;
    let total: u64 = total.parse().ok()?;
    (start <= end && end < total).then_some((start, end, total))
}

#[cfg(test)]
///
/// # Errors
///
/// Devuelve el error tipado de catálogo, integridad, E/S o exclusión sin confirmar contenido no verificado.
///
/// # Panics
///
/// Las aserciones internas requieren las invariantes documentadas del estado; no deben usarse para validar entradas externas.
pub(crate) async fn test_fetch(
    url: &str,
    artifact: &Artifact,
    cache: &Cache,
    cancel: &CancellationToken,
    progress: impl FnMut(Progress),
) -> Result<CacheState> {
    Downloader {
        client: Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap(),
    }
    .fetch(url, artifact, cache, cancel, progress)
    .await
}
#[cfg(test)]
mod policy_tests {
    use super::*;
    use crate::tests::serve;

    fn metadata_client() -> Downloader {
        Downloader {
            client: Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap(),
        }
    }

    #[tokio::test]
    async fn los_metadatos_se_acotan_con_y_sin_longitud_declarada() {
        for headers in ["Content-Length: 4097\r\n", ""] {
            let (url, worker) = serve("200 OK", headers, vec![b'x'; 4097], None);
            assert!(matches!(
                metadata_client().small(&url, 4096).await,
                Err(Error::Http)
            ));
            worker.join().unwrap();
        }
    }

    #[tokio::test]
    async fn una_redireccion_rango_o_codificacion_no_se_presenta_como_catalogo() {
        for (status, headers) in [
            (
                "302 Found",
                "Content-Length: 0\r\nLocation: http://127.0.0.1/else\r\n",
            ),
            ("404 Not Found", "Content-Length: 0\r\n"),
            (
                "206 Partial Content",
                "Content-Length: 0\r\nContent-Range: bytes 0-0/1\r\n",
            ),
            ("200 OK", "Content-Length: 0\r\nContent-Encoding: gzip\r\n"),
        ] {
            let (url, worker) = serve(status, headers, vec![], None);
            assert!(matches!(
                metadata_client().small(&url, 4096).await,
                Err(Error::Http)
            ));
            worker.join().unwrap();
        }
    }

    #[tokio::test]
    async fn un_cuerpo_truncado_no_se_confirma_y_uno_completo_conserva_sus_bytes() {
        let (url, worker) = serve("200 OK", "Content-Length: 9\r\n", b"short".to_vec(), None);
        assert!(matches!(
            metadata_client().small(&url, 4096).await,
            Err(Error::Network)
        ));
        worker.join().unwrap();
        let body = b"{\"schema\":1}";
        let (url, worker) = serve("200 OK", "", body.to_vec(), None);
        assert_eq!(metadata_client().small(&url, 4096).await.unwrap(), body);
        worker.join().unwrap();
    }
    #[test]
    fn destinos_de_red_y_rangos_son_estrictos() {
        for url in [
            "http://github.com/x",
            "https://github.com.evil/x",
            "https://u:p@github.com/x",
            "https://github.com:444/x",
            "https://localhost/x",
        ] {
            assert!(!trusted_url(&Url::parse(url).unwrap()));
        }
        assert!(trusted_url(
            &Url::parse("https://release-assets.githubusercontent.com/x").unwrap()
        ));
        for range in [
            "bytes */8",
            "bytes 3-2/8",
            "bytes 1-8/8",
            "bytes -1-2/8",
            "bytes 0-2/*",
        ] {
            assert!(parse_range(range).is_none());
        }
        assert_eq!(parse_range("bytes 2-7/8"), Some((2, 7, 8)));
    }
}
