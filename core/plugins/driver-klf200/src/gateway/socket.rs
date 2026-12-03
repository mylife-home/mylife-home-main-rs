//! The TLS transport, section 4.1: one connection carrying SLIP packed frames.

use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::ring;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use super::frame::{Frame, FrameError};
use super::slip::{Decoder, SlipError, encode};

/// Sized to hold several frames per read without being worth growing.
const READ_BUFFER: usize = 1024;

#[derive(Debug, Error)]
pub enum SocketError {
    #[error("'{0}' is not a host and port")]
    BadAddress(String),

    #[error("'{0}' cannot be used as a TLS server name")]
    BadServerName(String),

    #[error("could not reach the gateway: {0}")]
    Connect(#[source] std::io::Error),

    #[error("TLS handshake failed: {0}")]
    Handshake(#[source] std::io::Error),

    #[error("connection lost: {0}")]
    Io(#[source] std::io::Error),

    #[error("the gateway closed the connection")]
    Closed,

    #[error(transparent)]
    Slip(#[from] SlipError),

    #[error(transparent)]
    Frame(#[from] FrameError),
}

/// Accepts the certificate the gateway presents.
///
/// The gateway signs its own certificate and that certificate has expired, so
/// no chain of trust and no validity window can be checked against it. TLS is
/// still what carries the password of section 5, so the connection is
/// encrypted even though the peer is unauthenticated.
#[derive(Debug)]
struct AcceptGatewayCertificate;

impl ServerCertVerifier for AcceptGatewayCertificate {
    fn verify_server_cert(
        &self,
        _end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        ring::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

/// A connection to the gateway, reading and writing whole frames.
pub struct Socket {
    stream: TlsStream<TcpStream>,
    decoder: Decoder,
    buffer: Box<[u8; READ_BUFFER]>,
}

impl Socket {
    /// Connects to `address`, given as `host:port`.
    pub async fn connect(address: &str) -> Result<Self, SocketError> {
        let (host, _) = address
            .rsplit_once(':')
            .ok_or_else(|| SocketError::BadAddress(String::from(address)))?;

        let name = ServerName::try_from(String::from(host))
            .map_err(|_| SocketError::BadServerName(String::from(host)))?;

        let tcp = TcpStream::connect(address)
            .await
            .map_err(SocketError::Connect)?;

        // The gateway speaks TLS 1.2 with ECDHE and AES-GCM. rustls offers
        // nothing else, so the default suites are already the usable ones.
        let config = ClientConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("the ring provider supports the default protocol versions")
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(AcceptGatewayCertificate))
            .with_no_client_auth();

        let stream = TlsConnector::from(Arc::new(config))
            .connect(name, tcp)
            .await
            .map_err(SocketError::Handshake)?;

        Ok(Self {
            stream,
            decoder: Decoder::default(),
            buffer: Box::new([0; READ_BUFFER]),
        })
    }

    /// Packs a frame and writes it.
    pub async fn send(&mut self, frame: &Frame) -> Result<(), SocketError> {
        self.stream
            .write_all(&encode(&frame.write()))
            .await
            .map_err(SocketError::Io)
    }

    /// Waits for the next whole frame.
    pub async fn receive(&mut self) -> Result<Frame, SocketError> {
        loop {
            if let Some(raw) = self.decoder.next_frame() {
                return Ok(Frame::read(&raw)?);
            }

            let read = self
                .stream
                .read(self.buffer.as_mut_slice())
                .await
                .map_err(SocketError::Io)?;

            if read == 0 {
                return Err(SocketError::Closed);
            }

            self.decoder.push(&self.buffer[..read])?;
        }
    }
}
