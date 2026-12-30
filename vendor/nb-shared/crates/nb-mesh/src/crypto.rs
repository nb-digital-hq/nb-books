//! TLS 1.3 con prueba de posesión Ed25519 y anclaje a clave pública, sin CA pública/TOFU silencioso.
use crate::{Error, Result, hex};
use rcgen::{CertificateParams, KeyPair, PKCS_ED25519};
use rustls::{
    DigitallySignedStruct, DistinguishedName, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
    server::danger::{ClientCertVerified, ClientCertVerifier},
};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use zeroize::Zeroizing;
/// Clave Ed25519 y certificado TLS del nodo, con material privado de memoria borrable.
pub struct Identity {
    pub fingerprint: String,
    pub cert: CertificateDer<'static>,
    secret: Zeroizing<Vec<u8>>,
}
impl Identity {
    /// Construye la identidad TLS a partir de PKCS8 validado, sin cambiar su clave pública.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn new(secret: Zeroizing<Vec<u8>>) -> Result<Self> {
        let pk = PrivatePkcs8KeyDer::from(secret.to_vec());
        let pair =
            KeyPair::from_pkcs8_der_and_sign_algo(&pk, &PKCS_ED25519).map_err(|_| Error::Crypto)?;
        let fingerprint = hex(&Sha256::digest(pair.public_key_raw()));
        let mut params =
            CertificateParams::new(vec!["nb-mesh.local".into()]).map_err(|_| Error::Crypto)?;
        params.distinguished_name = rcgen::DistinguishedName::new();
        params
            .distinguished_name
            .push(rcgen::DnType::CommonName, "NB Mesh");
        let cert = params
            .self_signed(&pair)
            .map_err(|_| Error::Crypto)?
            .der()
            .clone();
        Ok(Self {
            fingerprint,
            cert,
            secret,
        })
    }
    fn key(&self) -> PrivateKeyDer<'static> {
        PrivatePkcs8KeyDer::from(self.secret.to_vec()).into()
    }
    /// Configura TLS 1.3 con comprobación real de firma del cliente y ALPN propio.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn server(&self) -> Result<Arc<rustls::ServerConfig>> {
        let mut config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_| Error::Crypto)?
        .with_client_cert_verifier(Arc::new(ClientProof))
        .with_single_cert(vec![self.cert.clone()], self.key())
        .map_err(|_| Error::Crypto)?;
        config.alpn_protocols = vec![b"nb-mesh/1".to_vec()];
        config.max_early_data_size = 0;
        Ok(Arc::new(config))
    }
    /// Fija la clave pública esperada y verifica la firma del servidor en el handshake.
    ///
    /// # Errors
    ///
    /// Falla ante identidad, consentimiento, vigencia, transporte o persistencia que no permitan autorizar la operación.
    pub fn client(&self, expected: String) -> Result<Arc<rustls::ClientConfig>> {
        let mut config = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|_| Error::Crypto)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(ServerPin(expected)))
        .with_client_auth_cert(vec![self.cert.clone()], self.key())
        .map_err(|_| Error::Crypto)?;
        config.alpn_protocols = vec![b"nb-mesh/1".to_vec()];
        config.enable_early_data = false;
        Ok(Arc::new(config))
    }
}
/// Extrae la huella de la clave Ed25519 de un único certificado válido.
///
/// # Errors
///
/// Rechaza certificado múltiple, estructura o clave que no corresponden al contrato Ed25519.
pub fn certificate_id(cert: &CertificateDer<'_>) -> std::result::Result<String, rustls::Error> {
    let (remaining, parsed) = x509_parser::parse_x509_certificate(cert.as_ref())
        .map_err(|_| rustls::Error::InvalidCertificate(rustls::CertificateError::BadEncoding))?;
    let key = parsed.public_key();
    if !remaining.is_empty()
        || key.algorithm.algorithm.to_id_string() != "1.3.101.112"
        || key.subject_public_key.unused_bits != 0
        || key.subject_public_key.data.len() != 32
    {
        return Err(rustls::Error::InvalidCertificate(
            rustls::CertificateError::BadEncoding,
        ));
    }
    Ok(hex(&Sha256::digest(key.subject_public_key.data.as_ref())))
}
fn signature(
    message: &[u8],
    cert: &CertificateDer<'_>,
    dss: &DigitallySignedStruct,
) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
    if dss.scheme != SignatureScheme::ED25519 {
        return Err(rustls::Error::General("MESH_SIGNATURE_ALGORITHM".into()));
    }
    rustls::crypto::verify_tls13_signature(
        message,
        cert,
        dss,
        &rustls::crypto::ring::default_provider().signature_verification_algorithms,
    )
}
#[derive(Debug)]
struct ServerPin(String);
impl ServerCertVerifier for ServerPin {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        if !intermediates.is_empty() || certificate_id(cert)? != self.0 {
            return Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::ApplicationVerificationFailure,
            ));
        }
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("MESH_TLS13_REQUIRED".into()))
    }
    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        signature(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
}
#[derive(Debug)]
struct ClientProof;
impl ClientCertVerifier for ClientProof {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    fn verify_client_cert(
        &self,
        cert: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _: UnixTime,
    ) -> std::result::Result<ClientCertVerified, rustls::Error> {
        if !intermediates.is_empty() {
            return Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::BadEncoding,
            ));
        }
        certificate_id(cert)?;
        Ok(ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        Err(rustls::Error::General("MESH_TLS13_REQUIRED".into()))
    }
    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        signature(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ED25519]
    }
}
