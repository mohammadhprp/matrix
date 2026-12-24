use crate::{app::State, storage::Vault};
use ring::{
    aead, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use std::{fs, io::Write, num::NonZeroU32};
use zeroize::Zeroizing;

const HEADER: &[u8] = b"matrix-v1";
type Result<T> = std::result::Result<T, String>;

pub fn key(password: &str, salt: &[u8]) -> aead::LessSafeKey {
    let mut bytes = Zeroizing::new([0; 32]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        salt,
        password.as_bytes(),
        bytes.as_mut(),
    );
    aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_256_GCM, bytes.as_ref()).unwrap())
}
fn encrypt(password: &str, mut bytes: Vec<u8>) -> Result<Vec<u8>> {
    let mut salt = [0; 28];
    SystemRandom::new()
        .fill(&mut salt)
        .map_err(|_| "Random source unavailable".to_string())?;
    let nonce = aead::Nonce::try_assume_unique_for_key(&salt[16..]).unwrap();
    key(password, &salt[..16])
        .seal_in_place_append_tag(nonce, aead::Aad::from(HEADER), &mut bytes)
        .map_err(|_| "Encryption failed".to_string())?;
    Ok([HEADER, &salt, &bytes].concat())
}
fn decrypt<'a>(password: &str, bytes: &'a mut [u8]) -> Result<&'a [u8]> {
    let invalid = || "Invalid snapshot or passphrase".to_string();
    if !bytes.starts_with(HEADER) || bytes.len() < HEADER.len() + 44 {
        return Err(invalid());
    }
    let (salt, data) = bytes[HEADER.len()..].split_at_mut(28);
    let nonce = aead::Nonce::try_assume_unique_for_key(&salt[16..]).unwrap();
    key(password, &salt[..16])
        .open_in_place(nonce, aead::Aad::from(HEADER), data)
        .map(|v| &*v)
        .map_err(|_| invalid())
}

fn restore(s: &mut State, mut vault: Vault) -> Result<()> {
    let secrets = std::mem::take(&mut vault.secrets);
    let mut written = Vec::new();
    if s.sync_credentials {
        for item in secrets {
            if crate::credentials::read(item.id).is_ok() {
                continue;
            }
            if let Err(e) = crate::credentials::write(item.id, &item.secret) {
                for id in written {
                    let _ = crate::credentials::remove(id);
                }
                return Err(e.to_string());
            }
            written.push(item.id);
        }
    }
    let merged = serde_json::to_vec(&vault).map_err(|_| "Invalid vault".to_string())?;
    if s.db.as_mut().unwrap().save(&merged).is_err() {
        for id in written {
            let _ = crate::credentials::remove(id);
        }
        return Err("Local save failed".into());
    }
    vault.apply(s);
    Ok(())
}

fn transfer(s: &mut State, password: &str, publish: bool) -> Result<String> {
    if password.chars().count() < 12 {
        return Err("Use a passphrase of at least 12 characters".into());
    }
    let root = std::env::home_dir()
        .unwrap()
        .join("Library/Mobile Documents/com~apple~CloudDocs");
    if !root.is_dir() {
        return Err("iCloud Drive unavailable".into());
    }
    let dir = root.join("matrix");
    let error = "Could not access iCloud Drive";
    let db = s.db.as_ref().ok_or("Open a local vault first")?;
    if db.locked() {
        return Err("Unlock the local vault first".into());
    }
    if dir.is_symlink() {
        return Err(error.into());
    }
    if publish {
        if db.revision == 0 {
            return Err("Vault is empty".into());
        }
        let bytes = encrypt(password, Vault::snapshot(s)?)?;
        fs::create_dir_all(&dir).map_err(|_| error.to_string())?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| error.to_string())?
            .as_nanos();
        let temp = dir.join(format!("{stamp}.part"));
        let mut file = fs::File::create_new(&temp).map_err(|_| error.to_string())?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| error.to_string())?;
        fs::rename(temp, dir.join(format!("{stamp}.matrix"))).map_err(|_| error.to_string())?;
        Ok("Encrypted snapshot saved to iCloud Drive".into())
    } else {
        if s.draft.is_some() || s.library.editor.is_some() || s.secret_editor.is_some() {
            return Err("Finish editing before syncing".into());
        }
        let path = fs::read_dir(dir)
            .map_err(|_| error.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "matrix") && !p.is_symlink())
            .max()
            .ok_or("No downloaded snapshots")?;
        if path.metadata().map_err(|_| error.to_string())?.len() > 16 * 1024 * 1024 {
            return Err("Snapshot too large".into());
        }
        let mut bytes = Zeroizing::new(fs::read(path).map_err(|_| error.to_string())?);
        let json = decrypt(password, &mut bytes)?;
        let remote = Vault::decode(json).map_err(|_| "Unsupported vault".to_string())?;
        let vault = Vault::decode(&Vault::encode(s))
            .map_err(|_| "Invalid local vault".to_string())?
            .merge(remote)
            .map_err(str::to_string)?;
        restore(s, vault)?;
        Ok("Merged additions from latest downloaded snapshot".into())
    }
}
pub fn run(s: &mut State, publish: bool) {
    let secret = std::mem::replace(&mut s.passphrase, rune::SecretInput::empty());
    s.notice = secret
        .expose_secret(|p| transfer(s, p, publish))
        .unwrap_or_else(|e| e);
}
#[test]
fn authenticated_round_trip() {
    let mut data = encrypt("test passphrase", b"sample".to_vec()).unwrap();
    let mut other = data.clone();
    assert_eq!(decrypt("test passphrase", &mut data).unwrap(), b"sample");
    assert!(decrypt("different phrase", &mut other).is_err());
}
