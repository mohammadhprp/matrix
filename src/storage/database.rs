use super::Vault;
use ring::{
    aead,
    rand::{SecureRandom, SystemRandom},
};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::PathBuf,
};

pub struct Database {
    conn: Connection,
    salt: Option<[u8; 16]>,
    key: Option<aead::LessSafeKey>,
    pub revision: u64,
}

impl Database {
    pub fn protected(&self) -> bool {
        self.salt.is_some()
    }
    pub fn locked(&self) -> bool {
        self.protected() && self.key.is_none()
    }
    pub fn lock(&mut self) {
        self.key = None
    }
    fn read(&self) -> io::Result<Option<(u64, Vec<u8>)>> {
        self.conn
            .query_row(
                "SELECT revision,CAST(data AS BLOB) FROM vault WHERE id=1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(io::Error::other)
    }
    pub fn open(dir: PathBuf) -> io::Result<(Self, Option<Vault>)> {
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(&dir)?;
        let path = dir.join("vault.sqlite3");
        if dir.is_symlink()
            || dir.metadata()?.permissions().mode() & 0o077 != 0
            || path.is_symlink()
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let conn = Connection::open(&path).map_err(io::Error::other)?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        conn.execute_batch("PRAGMA secure_delete=ON;PRAGMA trusted_schema=OFF;CREATE TABLE IF NOT EXISTS vault(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL,data BLOB NOT NULL);").map_err(io::Error::other)?;
        conn.busy_timeout(std::time::Duration::from_millis(150))
            .map_err(io::Error::other)?;
        let mut db = Self {
            conn,
            salt: None,
            key: None,
            revision: 0,
        };
        let Some((rev, data)) = db.read()? else {
            return Ok((db, None));
        };
        db.revision = rev;
        if data.starts_with(b"MXDB1") {
            db.salt = Some(
                data.get(5..21)
                    .ok_or(io::ErrorKind::InvalidData)?
                    .try_into()
                    .unwrap(),
            );
            return Ok((db, None));
        }
        Ok((db, Some(Vault::decode(&data)?)))
    }
    pub fn unlock(&mut self, password: &str) -> io::Result<Vault> {
        let salt = self.salt.ok_or(io::ErrorKind::InvalidData)?;
        let (rev, data) = self.read()?.ok_or(io::ErrorKind::NotFound)?;
        let mut data = zeroize::Zeroizing::new(data);
        if data.len() < 49 || !data.starts_with(b"MXDB1") || data[5..21] != salt {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let key = crate::sync::key(password, &salt);
        let nonce = aead::Nonce::try_assume_unique_for_key(&data[21..33]).unwrap();
        let plain = key
            .open_in_place(nonce, aead::Aad::from(rev.to_be_bytes()), &mut data[33..])
            .map_err(|_| io::ErrorKind::InvalidData)?;
        let vault = Vault::decode(plain)?;
        self.revision = rev;
        self.key = Some(key);
        Ok(vault)
    }
    pub fn protect(&mut self, password: &str, bytes: &[u8]) -> io::Result<()> {
        if self.protected() || password.chars().count() < 12 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut salt = [0; 16];
        SystemRandom::new()
            .fill(&mut salt)
            .map_err(|_| io::ErrorKind::Other)?;
        self.salt = Some(salt);
        self.key = Some(crate::sync::key(password, &salt));
        if let Err(e) = self.save(bytes) {
            self.key = None;
            self.salt = None;
            return Err(e);
        }
        Ok(())
    }
    pub fn save(&mut self, bytes: &[u8]) -> io::Result<()> {
        let rev = self.revision;
        let sealed;
        let payload = if let Some(salt) = self.salt {
            let key = self.key.as_ref().ok_or(io::ErrorKind::PermissionDenied)?;
            let mut iv = [0; 12];
            SystemRandom::new()
                .fill(&mut iv)
                .map_err(|_| io::ErrorKind::Other)?;
            let mut data = bytes.to_vec();
            key.seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(iv),
                aead::Aad::from((rev + 1).to_be_bytes()),
                &mut data,
            )
            .map_err(|_| io::ErrorKind::InvalidData)?;
            sealed = [b"MXDB1".as_slice(), &salt, &iv, &data].concat();
            sealed.as_slice()
        } else {
            bytes
        };
        let changes=self.conn.execute("INSERT INTO vault SELECT 1,?1+1,?2 WHERE ?1=0 OR EXISTS(SELECT 1 FROM vault WHERE revision=?1)
            ON CONFLICT(id) DO UPDATE SET revision=excluded.revision,data=excluded.data WHERE vault.revision=?1",params![rev,payload]).map_err(io::Error::other)?;
        if changes != 1 {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        self.revision += 1;
        Ok(())
    }
}
