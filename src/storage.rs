use crate::{
    app::{Host, State},
    library::{Entry, Library},
};
use std::{
    fs,
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::PathBuf,
    process::{Command, Stdio},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Vault {
    version: u8,
    hosts: Vec<Host>,
    groups: Vec<String>,
    entries: Vec<Entry>,
}

impl Vault {
    // Merge additions only. Keep both devices unchanged when a shared name has diverged.
    pub fn merge(mut self, remote: Self) -> Result<Self, &'static str> {
        for group in &remote.groups {
            if !self.groups.contains(group) {
                self.groups.push(group.clone())
            }
        }
        for mut host in remote.hosts {
            host.group = host
                .group
                .and_then(|i| self.groups.iter().position(|g| g == &remote.groups[i]));
            if self.hosts.contains(&host) {
                continue;
            }
            if self.hosts.iter().any(|h| h.name == host.name) {
                return Err("Host conflict · No changes made");
            }
            self.hosts.push(host)
        }
        for item in remote.entries {
            if self.entries.contains(&item) {
                continue;
            }
            if self
                .entries
                .iter()
                .any(|e| e.section == item.section && e.name == item.name)
            {
                return Err("Library conflict · No changes made");
            }
            self.entries.push(item)
        }
        Ok(self)
    }
    pub fn encode(s: &State) -> Vec<u8> {
        serde_json::to_vec(&Self {
            version: 1,
            hosts: s.hosts.clone(),
            groups: s.groups.clone(),
            entries: s.library.entries.clone(),
        })
        .unwrap()
    }
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let data: Self = serde_json::from_slice(bytes)?;
        if data.version != 1
            || data
                .hosts
                .iter()
                .any(|h| h.port == 0 || h.group.is_some_and(|g| g >= data.groups.len()))
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(data)
    }
    pub fn apply(self, s: &mut State) {
        s.groups = self.groups;
        s.hosts = self.hosts;
        s.library = Library::default();
        s.library.entries = self.entries;
        s.group = None;
        s.draft = None;
        s.recent.clear();
    }
}

pub struct Database {
    path: PathBuf,
    pub revision: u64,
}

impl Database {
    // macOS ships sqlite3. Keep data off argv and ignore user startup commands.
    fn query(&self, sql: &str) -> io::Result<Vec<u8>> {
        let mut child = Command::new("/usr/bin/sqlite3")
            .args(["-batch", "-bail", "-init", "/dev/null"])
            .arg(&self.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let result = child.stdin.take().unwrap().write_all(sql.as_bytes());
        let output = child.wait_with_output()?;
        result?;
        if !output.status.success() {
            return Err(io::Error::other("SQLite failed"));
        }
        Ok(output.stdout)
    }
    fn open(dir: PathBuf) -> io::Result<(Self, Option<Vault>)> {
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(&dir)?;
        if dir.is_symlink() || dir.metadata()?.permissions().mode() & 0o077 != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let path = dir.join("vault.sqlite3");
        if path.is_symlink() {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let mut db = Self { path, revision: 0 };
        let out=db.query("CREATE TABLE IF NOT EXISTS vault(id INTEGER PRIMARY KEY CHECK(id=1), revision INTEGER NOT NULL, data TEXT NOT NULL);
        SELECT revision || char(10) || data FROM vault WHERE id=1;")?;
        fs::set_permissions(&db.path, fs::Permissions::from_mode(0o600))?;
        if out.is_empty() {
            return Ok((db, None));
        }
        let text = std::str::from_utf8(&out).map_err(io::Error::other)?;
        let (rev, json) = text.split_once('\n').ok_or(io::ErrorKind::InvalidData)?;
        db.revision = rev.parse().map_err(io::Error::other)?;
        Ok((db, Some(Vault::decode(json.as_bytes())?)))
    }
    pub fn save(&mut self, bytes: &[u8]) -> io::Result<()> {
        let json = std::str::from_utf8(bytes)
            .map_err(io::Error::other)?
            .replace('\'', "''");
        let rev = self.revision;
        let out=self.query(&format!("BEGIN IMMEDIATE;
            INSERT INTO vault SELECT 1,{rev}+1,'{json}' WHERE {rev}=0 OR EXISTS(SELECT 1 FROM vault WHERE revision={rev})
            ON CONFLICT(id) DO UPDATE SET revision=excluded.revision,data=excluded.data WHERE vault.revision={rev};
            SELECT changes(); COMMIT;"))?;
        if out != b"1\n" {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        self.revision += 1;
        Ok(())
    }
}

impl State {
    pub fn launch() -> Self {
        let mut s = Self::new();
        if std::env::args().any(|a| a == "--demo") {
            return s;
        }
        Vault {
            version: 1,
            hosts: vec![],
            groups: vec![],
            entries: vec![],
        }
        .apply(&mut s);
        match Database::open(
            std::env::home_dir()
                .unwrap()
                .join("Library/Application Support/matrix"),
        ) {
            Ok((db, data)) => {
                s.db = Some(db);
                if let Some(data) = data {
                    data.apply(&mut s)
                }
            }
            Err(_) => s.notice = "Vault unavailable · Changes won’t be saved",
        }
        s
    }
    pub fn persist(&mut self) {
        if self.db.is_none() {
            return;
        }
        let bytes = Vault::encode(self);
        self.notice = if self.db.as_mut().unwrap().save(&bytes).is_ok() {
            ""
        } else {
            "Unsaved changes · Check disk or another open copy"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_remaps_groups_and_refuses_conflicts() {
        let s = State::new();
        let sample = || Vault::decode(&Vault::encode(&s)).unwrap();
        let mut local = sample();
        local.hosts.clear();
        local.groups.reverse();
        let merged = local.merge(sample()).unwrap().merge(sample()).unwrap();
        assert_eq!(merged.hosts.len(), s.hosts.len());
        assert_eq!(merged.groups[merged.hosts[0].group.unwrap()], "Production");
        let mut conflict = sample();
        conflict.hosts[0].port = 2222;
        assert!(merged.merge(conflict).is_err());
    }
    #[test]
    fn stale_writes_are_rejected() {
        let dir = std::env::temp_dir().join(format!("matrix-test-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let (mut a, _) = Database::open(dir.clone()).unwrap();
        let (mut b, _) = Database::open(dir.clone()).unwrap();
        let mut s = State::new();
        s.groups[0] = "dev's lab".into();
        let bytes = Vault::encode(&s);
        a.save(&bytes).unwrap();
        assert!(b.save(&bytes).is_err());
        a.save(&bytes).unwrap();
        let (_, v) = Database::open(dir.clone()).unwrap();
        assert_eq!(v.unwrap().groups[0], "dev's lab");
        fs::remove_dir_all(dir).unwrap();
    }
}
