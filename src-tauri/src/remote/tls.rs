//! Certificado propio para HTTPS en la red local. El navegador del móvil solo deja usar el
//! micrófono en páginas seguras; el certificado no lo firma nadie, así que la primera vez avisa.
//! La clave privada se guarda cifrada con DPAPI.
use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

const CERT: &str = "remote-cert.der";
const KEY: &str = "remote-key.bin";

fn generate() -> Option<(Vec<u8>, Vec<u8>)> {
    let ck = rcgen::generate_simple_self_signed(vec!["nala.local".to_string()]).ok()?;
    Some((ck.cert.der().to_vec(), ck.signing_key.serialize_der()))
}

/// Lee el certificado guardado o crea uno nuevo (válido para siempre en este PC).
pub fn load_or_create(dir: &Path) -> Option<(Vec<u8>, Vec<u8>)> {
    let saved = std::fs::read(dir.join(CERT)).ok().zip(std::fs::read(dir.join(KEY)).ok().and_then(|k| unprotect(&k)));
    if let Some(pair) = saved {
        return Some(pair);
    }
    let (cert, key) = generate()?;
    let _ = std::fs::write(dir.join(CERT), &cert);
    if let Some(k) = protect(&key) {
        let _ = std::fs::write(dir.join(KEY), k);
    }
    Some((cert, key))
}

/// Huella SHA-256 (hex) de un certificado: la app del móvil confía solo en ese.
pub fn fingerprint_of(cert: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(cert).iter().map(|b| format!("{b:02x}")).collect()
}

/// Huella del certificado guardado, si ya existe.
pub fn fingerprint(dir: &Path) -> Option<String> {
    std::fs::read(dir.join(CERT)).ok().map(|c| fingerprint_of(&c))
}

pub fn server_config(cert: Vec<u8>, key: Vec<u8>) -> Option<Arc<rustls::ServerConfig>> {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let cfg = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .ok()?
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(cert)], PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key)))
        .ok()?;
    Some(Arc::new(cfg))
}

#[cfg(windows)]
fn protect(b: &[u8]) -> Option<Vec<u8>> {
    crate::ai::key::dpapi::protect(b)
}

#[cfg(windows)]
fn unprotect(b: &[u8]) -> Option<Vec<u8>> {
    crate::ai::key::dpapi::unprotect(b)
}

#[cfg(not(windows))]
fn protect(b: &[u8]) -> Option<Vec<u8>> {
    Some(b.to_vec())
}

#[cfg(not(windows))]
fn unprotect(b: &[u8]) -> Option<Vec<u8>> {
    Some(b.to_vec())
}

/// Solo para las pruebas: un certificado nuevo, sin guardar.
#[cfg(test)]
pub fn test_config() -> Arc<rustls::ServerConfig> {
    let (c, k) = generate().unwrap();
    server_config(c, k).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_is_saved_and_reused() {
        let dir = std::env::temp_dir().join(format!("nala-tls-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let first = load_or_create(&dir).unwrap();
        let again = load_or_create(&dir).unwrap();
        assert_eq!(first, again);
        assert!(server_config(first.0, first.1).is_some());
        // La clave no queda en claro en el disco.
        assert_ne!(std::fs::read(dir.join(KEY)).unwrap(), again.1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fingerprint_is_sha256_of_the_saved_certificate() {
        // SHA-256 de "abc", conocido.
        assert_eq!(fingerprint_of(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let dir = std::env::temp_dir().join(format!("nala-fp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(fingerprint(&dir), None);
        let (cert, _) = load_or_create(&dir).unwrap();
        assert_eq!(fingerprint(&dir), Some(fingerprint_of(&cert)));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
