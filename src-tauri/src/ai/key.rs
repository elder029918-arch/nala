//! Clave de Groq cifrada con DPAPI (solo tu usuario de Windows puede descifrarla).
use std::fs;
use std::path::{Path, PathBuf};

const FILE: &str = "groq.key";

pub fn path(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

#[cfg(windows)]
pub(crate) mod dpapi {
    use windows::core::w;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    fn take(blob: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        unsafe {
            let out = std::slice::from_raw_parts(blob.pbData, blob.cbData as usize).to_vec();
            LocalFree(Some(HLOCAL(blob.pbData.cast())));
            out
        }
    }

    pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB { cbData: plain.len() as u32, pbData: plain.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe { CryptProtectData(&input, w!("Nala"), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()? };
        Some(take(out))
    }

    pub fn unprotect(cipher: &[u8]) -> Option<Vec<u8>> {
        let input = CRYPT_INTEGER_BLOB { cbData: cipher.len() as u32, pbData: cipher.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB::default();
        unsafe { CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out).ok()? };
        Some(take(out))
    }
}

/// Recorta espacios y saltos de línea; vacía → None.
pub fn clean(key: &str) -> Option<String> {
    let k = key.trim();
    (!k.is_empty()).then(|| k.to_string())
}

pub fn save(dir: &Path, key: &str) -> Result<(), String> {
    let key = clean(key).ok_or("La clave está vacía")?;
    #[cfg(windows)]
    let bytes = dpapi::protect(key.as_bytes()).ok_or("No se pudo cifrar la clave")?;
    #[cfg(not(windows))]
    let bytes = key.into_bytes();
    fs::create_dir_all(dir).map_err(|_| "No se pudo guardar la clave")?;
    fs::write(path(dir), bytes).map_err(|_| "No se pudo guardar la clave".to_string())
}

pub fn load(dir: &Path) -> Option<String> {
    let bytes = fs::read(path(dir)).ok()?;
    #[cfg(windows)]
    let bytes = dpapi::unprotect(&bytes)?;
    String::from_utf8(bytes).ok()
}

pub fn clear(dir: &Path) {
    let _ = fs::remove_file(path(dir));
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn key_is_trimmed_encrypted_and_restored() {
        let d = tempdir().unwrap();
        save(d.path(), "  gsk_prueba123\n").unwrap();
        let raw = fs::read(path(d.path())).unwrap();
        #[cfg(windows)]
        assert!(!raw.windows(13).any(|w| w == b"gsk_prueba123"), "la clave no debe quedar en claro");
        let _ = raw;
        assert_eq!(load(d.path()).as_deref(), Some("gsk_prueba123"));
        clear(d.path());
        assert!(load(d.path()).is_none());
    }

    #[test]
    fn empty_key_rejected() {
        let d = tempdir().unwrap();
        assert!(save(d.path(), "  \n").is_err());
        assert!(!path(d.path()).exists());
    }
}
