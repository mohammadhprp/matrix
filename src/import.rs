//! Import literal aliases from the active OpenSSH user config. OpenSSH remains
//! the authority for user, port, identity, proxy and Include resolution.
use crate::app::{Host, State};
use std::io::Read;

const MAX_CONFIG: u64 = 1024 * 1024;

fn aliases(config: &str) -> Vec<String> {
    let mut aliases: Vec<String> = vec![];
    for line in config.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some(sep) = line.find(|c: char| c.is_whitespace() || c == '=') else {
            continue;
        };
        if !line[..sep].eq_ignore_ascii_case("host") {
            continue;
        }
        let patterns: Vec<_> = line[sep..]
            .trim_start_matches(|c: char| c.is_whitespace() || c == '=')
            .split_whitespace()
            .collect();
        // Negative patterns and wildcard blocks aren't concrete saved hosts.
        if patterns.iter().any(|name| name.starts_with('!')) {
            continue;
        }
        for name in patterns {
            let name = if name.starts_with('"') || name.ends_with('"') {
                let Some(name) = name.strip_prefix('"').and_then(|n| n.strip_suffix('"')) else {
                    continue;
                };
                name
            } else {
                name
            };
            if crate::ssh::valid(name, "") && !aliases.iter().any(|a| a.eq_ignore_ascii_case(name))
            {
                aliases.push(name.to_string());
            }
        }
    }
    aliases
}

fn new_hosts(s: &State, names: &[String]) -> Vec<Host> {
    names
        .iter()
        .filter(|name| {
            !s.hosts.iter().any(|host| {
                host.address.eq_ignore_ascii_case(name) || host.name.eq_ignore_ascii_case(name)
            })
        })
        .map(|name| Host {
            id: crate::storage::id(),
            name: name.clone(),
            address: name.clone(),
            user: String::new(),
            port: None,
            credential: None,
            tags: "ssh-config".into(),
            group: s.group,
            os: "Generic".into(),
            os_detected: false,
        })
        .collect()
}

impl State {
    pub fn import_ssh_aliases(&mut self) {
        if self.locked() || self.draft.is_some() || self.secret_editor.is_some() {
            self.notice = "Finish editing and unlock the vault before importing".into();
            return;
        }
        if self.demo {
            self.notice = "SSH config import is available in the live macOS app".into();
            return;
        }
        let result = (|| {
            let home = std::env::home_dir().ok_or("Home folder unavailable")?;
            let file = std::fs::File::open(home.join(".ssh/config"))
                .map_err(|_| "Cannot read ~/.ssh/config")?;
            if !file
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_CONFIG)
            {
                return Err("Choose an OpenSSH config no larger than 1 MB");
            }
            let mut config = zeroize::Zeroizing::new(String::new());
            file.take(MAX_CONFIG + 1)
                .read_to_string(&mut config)
                .map_err(|_| "Invalid SSH config")?;
            if config.len() as u64 > MAX_CONFIG {
                return Err("SSH config exceeds 1 MB");
            }
            Ok(aliases(&config))
        })();
        let names = match result {
            Ok(names) => names,
            Err(e) => {
                self.notice = e.into();
                return;
            }
        };
        let added = new_hosts(self, &names);
        let count = added.len();
        if count == 0 {
            self.notice = "No new literal SSH aliases found".into();
            return;
        }
        let previous = self.hosts.len();
        self.hosts.extend(added);
        if !self.persist() {
            self.hosts.truncate(previous);
            return;
        }
        self.reindex();
        self.query = rune::TextEdit::new("");
        self.notice = format!("Imported {count} SSH aliases · Existing hosts unchanged");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_literal_aliases_only_and_never_resolves_or_copies_secrets() {
        let config = r#"
          Host * 
            IdentityFile ~/.ssh/private
          Host stage stage-db # comment
            HostName 192.0.2.10
            User deploy
            Port 2222
            ProxyJump bastion
          HOST=STAGE
          Host "bastion"
          Host prod* !prod-old
          Match exec "fixture"
          Include *.conf
        "#;
        let names = aliases(config);
        assert_eq!(names, ["stage", "stage-db", "bastion"]);
        let mut state = State::new();
        let hosts = new_hosts(&state, &names);
        assert_eq!(hosts.len(), 3);
        assert!(hosts.iter().all(|h| h.credential.is_none()
            && h.port.is_none()
            && h.user.is_empty()
            && h.name == h.address));
        state.hosts.extend(hosts);
        assert!(new_hosts(&state, &names).is_empty());
    }
}
