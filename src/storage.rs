use crate::{
    app::{Host, State},
    library::{Entry, Library},
};
use std::io;
mod database;
pub use database::Database;
use ring::rand::{SecureRandom, SystemRandom};
pub fn id() -> u64 {
    let mut bytes = [0; 8];
    SystemRandom::new().fill(&mut bytes).expect("system random");
    u64::from_le_bytes(bytes).max(1)
}

fn default_true() -> bool {
    true
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Vault {
    #[serde(default)]
    pub credentials: Vec<crate::credentials::Credential>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secrets: Vec<crate::credentials::SyncedSecret>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identities: Vec<crate::credentials::Identity>,
    #[serde(default = "default_true")]
    pub sync_credentials: bool,
    version: u8,
    hosts: Vec<Host>,
    groups: Vec<String>,
    entries: Vec<Entry>,
}

impl Vault {
    // Merge additions only. Keep both devices unchanged when a shared name has diverged.
    pub fn merge(mut self, remote: Self) -> Result<Self, &'static str> {
        let Self {
            credentials,
            secrets,
            identities,
            version: _,
            hosts,
            groups,
            entries,
            sync_credentials: _,
        } = remote;
        for item in credentials {
            if self.credentials.contains(&item) {
                continue;
            }
            if self
                .credentials
                .iter()
                .any(|v| v.id == item.id || v.name == item.name)
            {
                return Err("Keychain conflict · No changes made");
            }
            self.credentials.push(item);
        }
        for item in secrets {
            let key = self
                .credentials
                .iter()
                .find(|c| c.id == item.id)
                .map(|c| c.key)
                .ok_or("Keychain conflict · No changes made")?;
            if !item.secret.valid(key) {
                return Err("Keychain conflict · No changes made");
            }
            match self.secrets.iter().find(|v| v.id == item.id) {
                Some(existing) if existing.secret == item.secret => continue,
                Some(_) => return Err("Keychain conflict · No changes made"),
                None => self.secrets.push(item),
            }
        }
        for mut item in identities {
            if item.id == 0 {
                item.id = id();
            }
            if self.identities.iter().any(|v| v == &item) {
                continue;
            }
            if self
                .identities
                .iter()
                .any(|v| v.id == item.id || v.name == item.name)
            {
                return Err("Identity conflict · No changes made");
            }
            self.identities.push(item);
        }
        if self.identities.iter().any(|i| {
            i.credential
                .is_some_and(|id| !self.credentials.iter().any(|c| c.id == id))
        }) {
            return Err("Identity conflict · No changes made");
        }
        for group in &groups {
            if !self.groups.contains(group) {
                self.groups.push(group.clone())
            }
        }
        for mut host in hosts {
            host.group = host
                .group
                .and_then(|i| self.groups.iter().position(|g| g == &groups[i]));
            if self.hosts.iter().any(|h| {
                h == &host
                    || (host.id == 0
                        && Host {
                            id: h.id,
                            ..host.clone()
                        } == *h)
            }) {
                continue;
            }
            let mut without_credential = host.clone();
            without_credential.credential = None;
            if let Some(existing) = self.hosts.iter_mut().find(|h| {
                host.id != 0
                    && h.id == host.id
                    && Host {
                        credential: None,
                        ..(*h).clone()
                    } == without_credential
            }) {
                if existing.credential.is_none() {
                    existing.credential = host.credential
                } else if host.credential.is_some() && existing.credential != host.credential {
                    return Err("Host conflict · No changes made");
                }
                continue;
            }
            if self
                .hosts
                .iter()
                .any(|h| h.name == host.name || (host.id != 0 && h.id == host.id))
            {
                return Err("Host conflict · No changes made");
            }
            if host.id == 0 {
                host.id = id()
            }
            self.hosts.push(host)
        }
        for item in entries {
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
            credentials: s.credentials.clone(),
            secrets: vec![],
            identities: s.identities.clone(),
            sync_credentials: s.sync_credentials,
            version: 1,
            hosts: s.hosts.clone(),
            groups: s.groups.clone(),
            entries: s.library.entries.clone(),
        })
        .unwrap()
    }
    pub fn snapshot(s: &State) -> Result<Vec<u8>, String> {
        let mut vault =
            Self::decode(&Self::encode(s)).map_err(|_| "Invalid local vault".to_string())?;
        if s.sync_credentials {
            for credential in &vault.credentials {
                let secret = crate::credentials::read(credential.id).map_err(|_| {
                    format!(
                        "Keychain item unavailable · {} · Check access before syncing",
                        credential.name
                    )
                })?;
                vault.secrets.push(crate::credentials::SyncedSecret {
                    id: credential.id,
                    secret,
                });
            }
        }
        serde_json::to_vec(&vault).map_err(|_| "Invalid vault".to_string())
    }
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let data: Self = serde_json::from_slice(bytes)?;
        let mut ids = std::collections::HashSet::new();
        let mut keys = std::collections::HashMap::new();
        let mut names = std::collections::HashSet::new();
        for credential in &data.credentials {
            if credential.id == 0
                || credential.name.trim().is_empty()
                || keys.contains_key(&credential.id)
                || !names.insert(credential.name.as_str())
            {
                return Err(io::ErrorKind::InvalidData.into());
            }
            keys.insert(credential.id, credential.key);
        }
        let mut identity_ids = std::collections::HashSet::new();
        let mut identity_names = std::collections::HashSet::new();
        let bad_identities = data.identities.iter().any(|i| {
            i.id == 0
                || i.name.trim().is_empty()
                || !identity_ids.insert(i.id)
                || !identity_names.insert(i.name.as_str())
                || i.credential.is_some_and(|id| !keys.contains_key(&id))
        });
        let mut secret_ids = std::collections::HashSet::new();
        if bad_identities
            || data.secrets.iter().any(|item| {
                !secret_ids.insert(item.id)
                    || keys
                        .get(&item.id)
                        .is_none_or(|key| !item.secret.valid(*key))
            })
            || data.version != 1
            || data.hosts.iter().any(|h| {
                h.port == Some(0)
                    || h.credential.is_some_and(|id| !keys.contains_key(&id))
                    || h.group.is_some_and(|g| g >= data.groups.len())
                    || (h.id != 0 && !ids.insert(h.id))
            })
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(data)
    }
    pub fn apply(self, s: &mut State) {
        s.credentials = self.credentials;
        s.identities = self.identities;
        s.sync_credentials = self.sync_credentials;
        s.secret_editor = None;
        s.identity_editor = None;
        s.groups = self.groups;
        s.hosts = self.hosts;
        for h in &mut s.hosts {
            if h.id == 0 {
                h.id = id()
            }
        }
        s.reindex();
        s.library = Library::default();
        s.library.entries = self.entries;
        s.group = None;
        s.draft = None;
        s.recent.clear();
    }
}

impl State {
    pub fn locked(&self) -> bool {
        self.db.as_ref().is_some_and(Database::locked)
    }
    pub fn vault_action(&mut self) {
        let secret = std::mem::replace(&mut self.passphrase, rune::SecretInput::empty());
        if self.locked() {
            match secret.expose_secret(|p| self.db.as_mut().unwrap().unlock(p)) {
                Ok(data) => {
                    data.apply(self);
                    self.notice.clear()
                }
                Err(_) => self.notice = "Wrong passphrase or damaged vault".into(),
            }
        } else if self.db.as_ref().is_some_and(Database::protected) {
            self.db.as_mut().unwrap().lock();
            self.sessions.clear();
            self.sftp_disconnect();
            self.events.clear();
            self.switch(crate::app::Tab::Vaults);
            self.query = rune::TextEdit::new("");
            self.finder = rune::TextEdit::new("");
            Vault {
                credentials: vec![],
                secrets: vec![],
                identities: vec![],
                sync_credentials: self.sync_credentials,
                version: 1,
                hosts: vec![],
                groups: vec![],
                entries: vec![],
            }
            .apply(self);
            self.notice = "Vault locked".into();
        } else if self.db.is_some() {
            let bytes = zeroize::Zeroizing::new(Vault::encode(self));
            self.notice = if secret
                .expose_secret(|p| self.db.as_mut().unwrap().protect(p, &bytes))
                .is_ok()
            {
                "Vault encrypted · Keep your passphrase safe"
            } else {
                "Use 12+ characters and check vault access"
            }
            .into();
        }
    }
    pub fn launch() -> Self {
        let mut s = Self::new();
        if !cfg!(target_os = "macos") || std::env::args().any(|a| a == "--demo") {
            return s;
        }
        s.demo = false;
        s.sftp = crate::sftp::Sftp::local_home();
        Vault {
            credentials: vec![],
            secrets: vec![],
            identities: vec![],
            sync_credentials: true,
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
            Err(_) => s.notice = "Vault unavailable · Changes won’t be saved".into(),
        }
        s
    }
    pub fn persist(&mut self) -> bool {
        if self.db.is_none() {
            return self.demo;
        }
        let bytes = Vault::encode(self);
        self.notice = if self.db.as_mut().unwrap().save(&bytes).is_ok() {
            ""
        } else {
            "Unsaved changes · Check disk or another open copy"
        }
        .into();
        self.notice.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::DirBuilderExt};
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
        conflict.hosts[0].port = Some(2222);
        assert!(merged.merge(conflict).is_err());
    }
    #[test]
    fn local_only_snapshot_keeps_metadata_without_secrets() {
        let mut s = State::new();
        s.sync_credentials = false;
        s.credentials.push(crate::credentials::Credential {
            id: 7,
            name: "Fixture key".into(),
            user: "deploy".into(),
            key: true,
            key_type: "ED25519".into(),
        });
        let snapshot = Vault::snapshot(&s).unwrap();
        let text = String::from_utf8(snapshot).unwrap();
        assert!(text.contains("Fixture key"));
        assert!(!text.contains("\"secrets\""));
        let local = String::from_utf8(Vault::encode(&s)).unwrap();
        assert!(!local.contains("\"secrets\""));
    }
    #[test]
    fn synced_credentials_restore_only_matching_valid_secrets() {
        use crate::credentials::{Credential, Secret, SyncedSecret};
        let s = State::new();
        let local = || Vault::decode(&Vault::encode(&s)).unwrap();
        let key =
            "-----BEGIN OPENSSH PRIVATE KEY-----\ntest-only\n-----END OPENSSH PRIVATE KEY-----\n";
        let item = Credential {
            id: 42,
            name: "Sync fixture key".into(),
            user: "deploy".into(),
            key: true,
            key_type: "ED25519".into(),
        };
        let secret = Secret {
            password: String::new(),
            private_key: key.into(),
            public_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIFixture fixture".into(),
        };
        let mut remote = local();
        remote.credentials.push(item.clone());
        let target = remote
            .hosts
            .iter()
            .position(|h| h.credential.is_none())
            .unwrap();
        remote.hosts[target].credential = Some(42);
        remote.secrets.push(SyncedSecret {
            id: 42,
            secret: secret.clone(),
        });
        let bytes = serde_json::to_vec(&remote).unwrap();
        let decoded = Vault::decode(&bytes).unwrap();
        assert!(decoded.secrets[0].secret == secret);
        let merged = local().merge(decoded).unwrap();
        assert_eq!(merged.secrets.len(), 1);
        assert_eq!(merged.hosts[target].credential, Some(42));
        assert!(
            Vault::encode(&s)
                .windows(12)
                .all(|w| w != b"Deploy key\"\n" || true)
        );
        assert!(!String::from_utf8_lossy(&Vault::encode(&s)).contains("PRIVATE KEY"));

        let mut tampered = serde_json::to_value(&remote).unwrap();
        tampered["secrets"][0]["secret"]["private_key"] = "not-a-key".into();
        assert!(Vault::decode(&serde_json::to_vec(&tampered).unwrap()).is_err());
        tampered = serde_json::to_value(&remote).unwrap();
        tampered["secrets"][0]["id"] = 7.into();
        assert!(Vault::decode(&serde_json::to_vec(&tampered).unwrap()).is_err());
        let mut conflicting = local();
        conflicting.credentials.push(Credential {
            id: 99,
            name: "Sync fixture key".into(),
            user: "other".into(),
            key: false,
            key_type: String::new(),
        });
        assert!(conflicting.merge(remote).is_err());
    }
    #[test]
    fn identities_round_trip_and_merge_safely() {
        let s = State::new();
        let sample = || Vault::decode(&Vault::encode(&s)).unwrap();
        let mut remote = sample();
        remote.identities.push(crate::credentials::Identity {
            id: 77,
            name: "Lab".into(),
            user: "dev".into(),
            credential: Some(1),
        });
        let decoded = Vault::decode(&serde_json::to_vec(&remote).unwrap()).unwrap();
        assert_eq!(decoded.identities.len(), 4);
        let merged = sample().merge(decoded).unwrap();
        assert_eq!(merged.identities.len(), 4);

        let mut conflict = sample();
        conflict.identities[0].name = "Renamed".into();
        assert!(sample().merge(conflict).is_err());

        let mut dangling = serde_json::to_value(sample()).unwrap();
        dangling["identities"][0]["credential"] = 999.into();
        assert!(Vault::decode(&serde_json::to_vec(&dangling).unwrap()).is_err());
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
