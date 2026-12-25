use rune::{Key, KeyEvent, Pixels, TextEdit, TrayIcon, Tx};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    New,
    Vaults,
    Sftp,
    Terminal(usize),
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Host {
    #[serde(default)]
    pub credential: Option<u64>,
    #[serde(default)]
    pub id: u64,
    pub port: Option<u16>,
    pub tags: String,
    pub name: String,
    pub address: String,
    pub user: String,
    pub os: String,
    #[serde(default)]
    pub os_detected: bool,
    pub group: Option<usize>,
}

pub enum Editor {
    Group,
    Host(Option<usize>),
}

pub struct Draft {
    pub deleting: bool,
    pub credential: Option<u64>,
    pub picking: Option<bool>,
    pub group_open: bool,
    pub os: String,
    pub os_touched: bool,
    pub detected: bool,
    pub os_open: bool,
    pub port: TextEdit,
    pub tags: Vec<String>,
    pub tag_input: TextEdit,
    pub group: Option<usize>,
    pub editor: Editor,
    pub name: TextEdit,
    pub address: TextEdit,
    pub user: TextEdit,
}

pub fn split_tags(raw: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for part in raw.split([',', ';']) {
        let tag = part.trim();
        if !tag.is_empty()
            && !tags
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(tag))
        {
            tags.push(tag.into())
        }
    }
    tags
}

pub fn join_tags(tags: &[String]) -> String {
    tags.join(", ")
}

impl Draft {
    pub fn add_tag(&mut self, raw: &str) {
        for tag in split_tags(raw) {
            if !self
                .tags
                .iter()
                .any(|existing| existing.eq_ignore_ascii_case(&tag))
            {
                self.tags.push(tag)
            }
        }
    }
    pub fn commit_tag(&mut self) {
        let raw = std::mem::take(&mut self.tag_input.text);
        self.add_tag(&raw)
    }
}

pub struct State {
    pub credentials: Vec<crate::credentials::Credential>,
    pub identities: Vec<crate::credentials::Identity>,
    pub identity_editor: Option<crate::credentials::IdentityDraft>,
    pub sftp: crate::sftp::Sftp,
    pub sync_credentials: bool,
    pub secret_editor: Option<crate::credentials::Editor>,
    pub index: crate::search::Index,
    pub selected: i32,
    pub handle: Option<rune::AppHandle<State>>,
    pub next_session: u64,
    pub events: Vec<String>,
    pub demo: bool,
    pub db: Option<crate::storage::Database>,
    pub notice: String,
    pub passphrase: rune::SecretInput,
    pub new_tab: bool,
    pub finder: TextEdit,
    pub recent: Vec<usize>,
    pub settings: Option<rune::WindowHandle>,
    pub preferences: usize,
    pub font_size: u8,
    pub library: crate::library::Library,
    pub logo: Pixels,
    pub tab: Tab,
    pub sessions: Vec<crate::session::Session>,
    pub collapsed: bool,
    pub page: usize,
    pub list: bool,
    pub query: TextEdit,
    pub groups: Vec<String>,
    pub group: Option<usize>,
    pub hosts: Vec<Host>,
    pub draft: Option<Draft>,
    pub split: Option<bool>,
}

impl State {
    pub fn new() -> Self {
        let pic = TrayIcon::from_png_resized(include_bytes!("../assets/logo.png"), 96).unwrap();
        let hosts: Vec<_> = [
            ("api-01", "deploy", "Ubuntu", 0),
            ("db-primary", "postgres", "Debian", 0),
            ("web-01", "deploy", "Ubuntu", 0),
            ("gateway", "admin", "Debian", 0),
            ("api-staging", "dev", "Ubuntu", 1),
            ("build-runner", "ci", "macOS", 1),
            ("redis-dev", "dev", "Debian", 1),
            ("mac-mini", "alex", "macOS", 2),
            ("home-server", "alex", "Ubuntu", 2),
            ("metrics", "ops", "Debian", 3),
            ("archive", "backup", "SSH", 3),
            ("lab-node", "dev", "SSH", 4),
            ("worker", "ci", "Ubuntu", 5),
            ("cache", "ci", "Debian", 5),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, user, os, group))| Host {
            credential: match i {
                0 | 2 => Some(1),
                1 => Some(3),
                7 => Some(2),
                _ => None,
            },
            id: i as u64 + 1,
            port: Some(22),
            tags: String::new(),
            name: name.into(),
            user: user.into(),
            os: os.into(),
            os_detected: true,
            group: Some(group),
            address: format!("192.0.2.{}", 10 + i),
        })
        .collect();
        let mut state = Self {
            credentials: vec![
                crate::credentials::Credential {
                    id: 1,
                    name: "Deploy key".into(),
                    user: "deploy".into(),
                    key: true,
                    key_type: "ED25519".into(),
                },
                crate::credentials::Credential {
                    id: 2,
                    name: "Personal key".into(),
                    user: "alex".into(),
                    key: true,
                    key_type: "ED25519".into(),
                },
                crate::credentials::Credential {
                    id: 3,
                    name: "Staging password".into(),
                    user: "dev".into(),
                    key: false,
                    key_type: String::new(),
                },
            ],
            identities: vec![
                crate::credentials::Identity {
                    id: 1,
                    name: "Work".into(),
                    user: "deploy".into(),
                    credential: Some(1),
                },
                crate::credentials::Identity {
                    id: 2,
                    name: "Personal".into(),
                    user: "alex".into(),
                    credential: Some(2),
                },
                crate::credentials::Identity {
                    id: 3,
                    name: "Staging".into(),
                    user: "dev".into(),
                    credential: Some(3),
                },
            ],
            identity_editor: None,
            sftp: crate::sftp::Sftp::demo_local(),
            sync_credentials: true,
            secret_editor: None,
            index: Default::default(),
            selected: -1,
            handle: None,
            next_session: 1,
            events: vec![],
            demo: true,
            db: None,
            notice: String::new(),
            passphrase: rune::SecretInput::empty(),
            new_tab: false,
            finder: TextEdit::new(""),
            recent: (0..11).collect(),
            preferences: 0,
            font_size: 14,
            settings: None,
            library: crate::library::Library::sample(),
            logo: Pixels::from_rgba(pic.width, pic.height, pic.rgba),
            tab: Tab::Vaults,
            sessions: vec![],
            collapsed: false,
            page: 0,
            list: false,
            query: TextEdit::new(""),
            groups: [
                "Production",
                "Staging",
                "Personal",
                "Operations",
                "Lab",
                "Build",
            ]
            .map(String::from)
            .into(),
            group: None,
            hosts,
            draft: None,
            split: None,
        };
        state.reindex();
        state
    }

    pub fn reindex(&mut self) {
        self.index = crate::search::Index::new(&self.hosts, &self.groups)
    }

    pub fn switch(&mut self, tab: Tab) {
        if tab == Tab::New {
            self.selected = -1;
            self.new_tab = true;
            self.finder = TextEdit::new("")
        }
        self.tab = tab;
        self.secret_editor = None;
        self.identity_editor = None;
        self.draft = None;
        self.split = None;
    }

    pub fn close(&mut self, index: usize) {
        self.sessions.remove(index);
        if let Tab::Terminal(active) = self.tab {
            if active == index {
                self.switch(Tab::Vaults)
            } else if active > index {
                self.tab = Tab::Terminal(active - 1)
            }
        }
    }

    pub fn edit(&mut self, editor: Editor) {
        let host = match editor {
            Editor::Host(Some(i)) => Some(&self.hosts[i]),
            _ => None,
        };
        self.secret_editor = None;
        self.identity_editor = None;
        self.draft = Some(Draft {
            deleting: false,
            credential: host.and_then(|h| h.credential),
            picking: None,
            group_open: false,
            os: host.map_or_else(
                || "Ubuntu".into(),
                |h| {
                    if h.os.trim().is_empty() || h.os.eq_ignore_ascii_case("ssh") {
                        "Ubuntu".into()
                    } else {
                        h.os.clone()
                    }
                },
            ),
            os_open: false,
            os_touched: false,
            detected: host.is_some_and(|h| h.os_detected),
            group: host.map_or(self.group, |h| h.group),
            port: TextEdit::new(
                host.and_then(|h| h.port)
                    .map_or_else(String::new, |v| v.to_string()),
            ),
            tags: host.map_or_else(Vec::new, |h| split_tags(&h.tags)),
            tag_input: TextEdit::new(""),
            editor,
            name: TextEdit::new(host.map_or("", |h| &h.name)),
            address: TextEdit::new(host.map_or("", |h| &h.address)),
            user: TextEdit::new(host.map_or("", |h| &h.user)),
        });
    }

    /// Remove only a saved host record, never its credentials or a remote file.
    /// The editor requires an explicit second press before applying the change.
    pub fn remove_saved_host(&mut self) {
        if self.locked() {
            return;
        }
        let Some(draft) = &mut self.draft else {
            return;
        };
        let Editor::Host(Some(index)) = draft.editor else {
            return;
        };
        let Some(host) = self.hosts.get(index) else {
            return;
        };
        if self.sessions.iter().any(|s| s.host == Some(host.id)) || self.sftp.host == Some(host.id)
        {
            self.notice = "Close this host’s tabs and disconnect SFTP before removing it".into();
            return;
        }
        if !draft.deleting {
            draft.deleting = true;
            return;
        }
        let host = self.hosts.remove(index);
        if !self.persist() {
            self.hosts.insert(index, host);
            return;
        }
        self.recent.retain(|i| *i != index);
        for i in &mut self.recent {
            if *i > index {
                *i -= 1;
            }
        }
        self.reindex();
        self.selected = -1;
        self.draft = None;
        self.notice = "Saved host removed · Credentials kept".into();
    }

    pub fn save(&mut self) {
        let Some(d) = &self.draft else { return };
        if d.deleting {
            return;
        }
        let mut name = d.name.text.trim().to_string();
        if name.is_empty() && matches!(d.editor, Editor::Host(_)) {
            name = d.address.text.trim().into()
        }
        if name.is_empty() {
            self.notice = "Enter a name or address".into();
            return;
        }
        let before = self.hosts.clone();
        let old_group = self.group;
        let count = self.groups.len();
        match d.editor {
            Editor::Group => {
                self.groups.push(name);
                self.group = None;
            }
            Editor::Host(index) => {
                let port = if d.port.text.trim().is_empty() {
                    None
                } else if let Ok(p @ 1..) = d.port.text.trim().parse() {
                    Some(p)
                } else {
                    self.notice = "Invalid port".into();
                    return;
                };
                if !self.demo && !crate::ssh::valid(d.address.text.trim(), d.user.text.trim()) {
                    self.notice = "Check address and username".into();
                    return;
                }
                let mut tags = d.tags.clone();
                let pending = d.tag_input.text.trim();
                if !pending.is_empty()
                    && !tags
                        .iter()
                        .any(|existing| existing.eq_ignore_ascii_case(pending))
                {
                    tags.push(pending.into())
                }
                let os = if d.os.trim().is_empty() {
                    "Ubuntu".into()
                } else {
                    d.os.clone()
                };
                let os_detected = d.os_touched
                    || index.is_some_and(|i| self.hosts[i].os == os && self.hosts[i].os_detected);
                let host = Host {
                    credential: d.credential,
                    id: index.map_or_else(crate::storage::id, |i| self.hosts[i].id),
                    port,
                    tags: join_tags(&tags),
                    name,
                    user: d.user.text.trim().into(),
                    address: d.address.text.trim().into(),
                    group: d.group,
                    os,
                    os_detected,
                };
                if let Some(i) = index {
                    self.hosts[i] = host
                } else {
                    self.hosts.push(host)
                }
            }
        }
        if !self.persist() {
            self.hosts = before;
            self.group = old_group;
            self.groups.truncate(count);
            return;
        }
        self.reindex();
        self.query = TextEdit::new("");
        self.draft = None;
    }
}

pub fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if s.locked() {
        return match event.key {
            Key::Enter => {
                s.vault_action();
                true
            }
            Key::Command('q') => {
                tx.quit();
                true
            }
            _ => false,
        };
    }
    if let Tab::Terminal(i) = s.tab
        && s.sessions[i].key(event)
    {
        return true;
    }
    match event.key {
        Key::Command('q') => tx.quit(),
        Key::Command('w') | Key::Escape if s.tab == Tab::New => {
            s.new_tab = false;
            s.switch(Tab::Vaults)
        }
        Key::Command('w') => {
            if let Tab::Terminal(i) = s.tab {
                s.close(i)
            } else {
                tx.close_window()
            }
        }
        Key::Command('b') => s.collapsed = !s.collapsed,
        Key::Command('t' | 'k') => {
            s.switch(Tab::New);
            tx.focus("finder", true)
        }
        Key::Up | Key::Down if s.tab == Tab::New => {
            crate::new_tab::navigate(s, if event.key == Key::Up { -1 } else { 1 })
        }
        Key::Enter if s.tab == Tab::New => crate::new_tab::first(s),
        Key::Command('1') => s.switch(Tab::Vaults),
        Key::Command('2') => s.switch(Tab::Sftp),
        Key::Command(c @ '3'..='9') if (c as usize - '3' as usize) < s.sessions.len() => {
            s.switch(Tab::Terminal(c as usize - '3' as usize))
        }
        Key::Escape if s.secret_editor.is_some() => s.secret_editor = None,
        Key::Enter if s.secret_editor.is_some() => crate::credentials::save(s),
        Key::Escape if s.identity_editor.is_some() => s.identity_editor = None,
        Key::Enter if s.identity_editor.is_some() && s.draft.is_none() => {
            crate::credentials::identity_save(s)
        }
        Key::Escape
            if s.draft
                .as_ref()
                .is_some_and(|d| d.picking.is_some() || d.group_open || d.os_open) =>
        {
            if let Some(d) = &mut s.draft {
                d.picking = None;
                d.group_open = false;
                d.os_open = false;
            }
        }
        Key::Escape if s.draft.as_ref().is_some_and(|d| d.deleting) => {
            s.draft.as_mut().unwrap().deleting = false;
        }
        Key::Escape if s.draft.is_some() => s.draft = None,
        Key::Enter
            if s.draft
                .as_ref()
                .is_some_and(|d| !d.tag_input.text.trim().is_empty()) =>
        {
            if let Some(d) = &mut s.draft {
                d.commit_tag()
            }
        }
        Key::Enter if s.draft.is_some() => s.save(),
        Key::Enter if s.tab == Tab::Vaults && s.page == 0 && !s.query.text.trim().is_empty() => {
            s.quick()
        }
        Key::Escape if s.library.editor.is_some() => s.library.editor = None,
        Key::Command('f') if s.tab == Tab::Vaults && s.page != 0 && s.page != 5 => {
            s.library.search = true;
            tx.focus("library-search", true)
        }
        _ if s.tab != Tab::Vaults || s.page != 0 || s.draft.is_some() => return false,
        Key::Command('f') => tx.focus("search", true),
        Key::Command('n') => s.edit(Editor::Host(None)),
        Key::Escape if !s.query.text.is_empty() => s.query = TextEdit::new(""),
        Key::Escape => s.group = None,
        _ => return false,
    }
    true
}
