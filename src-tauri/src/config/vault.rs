//! Files that hold what the user wrote, said or indexed are encrypted on disk.
//!
//! AES-256-GCM, with a random key kept in the system credential store (Windows Credential
//! Manager). This protects copies of the files: another Windows account, a backup, a disk
//! taken out. It does not protect against a program running as the same user.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};

use super::secrets;

const MAGIC: &[u8] = b"OCVAULT1";
const KEY_NAME: &str = "data_key";

type Key = [u8; 32];

fn cipher(key: &Key) -> Result<LessSafeKey, String> {
    UnboundKey::new(&AES_256_GCM, key)
        .map(LessSafeKey::new)
        .map_err(|_| "Chave de cifra inválida".to_string())
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut out = [0u8; N];
    SystemRandom::new()
        .fill(&mut out)
        .map_err(|_| "O sistema não gerou números aleatórios".to_string())?;
    Ok(out)
}

fn seal(key: &Key, plain: &[u8]) -> Result<Vec<u8>, String> {
    let nonce: [u8; NONCE_LEN] = random()?;
    let mut body = plain.to_vec();
    cipher(key)?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(MAGIC),
            &mut body,
        )
        .map_err(|_| "Não foi possível cifrar os dados".to_string())?;
    Ok([MAGIC, &nonce, &body].concat())
}

fn open(key: &Key, sealed: &[u8]) -> Result<Vec<u8>, String> {
    let damaged = || "O ficheiro está danificado ou foi cifrado noutro PC".to_string();
    let rest = sealed.strip_prefix(MAGIC).ok_or_else(damaged)?;
    let (nonce, body) = rest.split_at_checked(NONCE_LEN).ok_or_else(damaged)?;
    let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| damaged())?;
    let mut body = body.to_vec();
    cipher(key)?
        .open_in_place(nonce, Aad::from(MAGIC), &mut body)
        .map(|plain| plain.to_vec())
        .map_err(|_| damaged())
}

fn read_or_create_key() -> Result<Key, String> {
    // Only "not there" may lead to a new key: a passing failure must not replace the real one,
    // which would make every file unreadable.
    if let Some(stored) = secrets::read_secret(KEY_NAME)? {
        return B64
            .decode(stored.trim())
            .ok()
            .and_then(|k| k.try_into().ok())
            .ok_or_else(|| "A chave que protege os dados está danificada".to_string());
    }
    let key: Key = random()?;
    let encoded = B64.encode(key);
    secrets::store_api_key(KEY_NAME, &encoded)?;
    if secrets::read_secret(KEY_NAME)?.as_deref() != Some(encoded.as_str()) {
        return Err("O sistema não guardou a chave que protege os dados".to_string());
    }
    Ok(key)
}

/// `Ok(None)` where there is no credential store (development on Linux): files stay in plain text.
fn data_key() -> Result<Option<Key>, String> {
    static KEY: OnceLock<Result<Option<Key>, String>> = OnceLock::new();
    KEY.get_or_init(|| {
        if cfg!(any(target_os = "windows", target_os = "macos")) {
            read_or_create_key().map(Some)
        } else {
            Ok(None)
        }
    })
    .clone()
}

/// Writes through a temporary file, so a crash never leaves half a file.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)
        .and_then(|()| fs::rename(&tmp, path))
        .map_err(|e| format!("Não foi possível guardar {}: {e}", path.display()))
}

fn save_with(key: Option<&Key>, path: &Path, plain: &[u8]) -> Result<(), String> {
    match key {
        Some(key) => write_atomic(path, &seal(key, plain)?),
        None => write_atomic(path, plain),
    }
}

pub fn save(path: &Path, plain: &[u8]) -> Result<(), String> {
    save_with(data_key()?.as_ref(), path, plain)
}

/// Reads and parses a file, encrypted or in the plain text of older versions, which is
/// encrypted right away. A file that cannot be read is set aside, never overwritten.
fn load_with<T>(
    key: Result<Option<Key>, String>,
    path: &Path,
    parse: impl Fn(&[u8]) -> Result<T, String>,
) -> Option<T> {
    let raw = fs::read(path).ok()?;
    let sealed = raw.starts_with(MAGIC);
    let key = match key {
        Ok(key) => key,
        Err(e) if sealed => {
            // Saving fails too while the key is missing, so the file stays as it is.
            tracing::error!(error = %e, "data key unavailable; {} not loaded", path.display());
            return None;
        }
        Err(_) => None,
    };
    let result = match (&key, sealed) {
        (Some(key), true) => open(key, &raw).and_then(|plain| parse(&plain)),
        (None, true) => Err("sem chave".to_string()),
        (_, false) => parse(&raw),
    };
    match result {
        Ok(value) => {
            if !sealed && key.is_some() {
                if let Err(e) = save_with(key.as_ref(), path, &raw) {
                    tracing::warn!(error = %e, "could not encrypt {}", path.display());
                }
            }
            Some(value)
        }
        Err(e) => {
            let aside = path.with_extension("json.corrupt");
            let _ = fs::rename(path, &aside);
            tracing::warn!(error = %e, "{} unreadable; kept as .corrupt", path.display());
            None
        }
    }
}

pub fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    load_with(data_key(), path, |raw| {
        serde_json::from_slice(raw).map_err(|e| e.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const KEY: Key = [7; 32];

    struct TempFile(PathBuf);
    impl TempFile {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("oc-vault-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Self(dir.join("dados.json"))
        }
        fn load(&self, key: Result<Option<Key>, String>) -> Option<Vec<String>> {
            load_with(key, &self.0, |raw| {
                serde_json::from_slice(raw).map_err(|e| e.to_string())
            })
        }
    }
    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0.parent().unwrap());
        }
    }

    #[test]
    fn nothing_readable_reaches_the_disk() {
        let file = TempFile::new("seal");
        save_with(Some(&KEY), &file.0, br#"["segredo do cliente"]"#).unwrap();
        let raw = fs::read(&file.0).unwrap();
        assert!(!raw.windows(7).any(|w| w == b"segredo"));
        assert_eq!(file.load(Ok(Some(KEY))).unwrap(), ["segredo do cliente"]);
        assert_ne!(seal(&KEY, b"x").unwrap(), seal(&KEY, b"x").unwrap());
    }

    #[test]
    fn a_plain_file_of_an_older_version_is_encrypted_when_opened() {
        let file = TempFile::new("migrate");
        fs::write(&file.0, r#"["nota antiga"]"#).unwrap();
        assert_eq!(file.load(Ok(Some(KEY))).unwrap(), ["nota antiga"]);
        assert!(fs::read(&file.0).unwrap().starts_with(MAGIC));
        assert_eq!(file.load(Ok(Some(KEY))).unwrap(), ["nota antiga"]);
    }

    #[test]
    fn a_wrong_key_or_a_changed_file_keeps_the_original() {
        let file = TempFile::new("wrong");
        save_with(Some(&KEY), &file.0, br#"["x"]"#).unwrap();
        let sealed = fs::read(&file.0).unwrap();
        assert!(file.load(Ok(Some([8; 32]))).is_none());
        assert_eq!(
            fs::read(file.0.with_extension("json.corrupt")).unwrap(),
            sealed
        );

        let mut changed = sealed.clone();
        *changed.last_mut().unwrap() ^= 1;
        assert!(open(&KEY, &changed).is_err());
        assert!(open(&KEY, &sealed[..12]).is_err());
    }

    #[test]
    fn an_unavailable_key_leaves_the_file_in_place() {
        let file = TempFile::new("nokey");
        save_with(Some(&KEY), &file.0, br#"["x"]"#).unwrap();
        assert!(file.load(Err("indisponível".into())).is_none());
        assert_eq!(file.load(Ok(Some(KEY))).unwrap(), ["x"]);
    }
}
