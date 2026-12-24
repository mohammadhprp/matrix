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
    pub port: u16,
    pub tags: String,
    pub name: String,
    pub address: String,
    pub user: String,
    pub os: String,
    pub group: Option<usize>,
}

impl Host {
    pub fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        [&self.name, &self.user, &self.address]
            .iter()
            .any(|v| v.to_lowercase().contains(&query))
    }
}

pub enum Editor {
    Group,
    Host(Option<usize>),
}

pub struct Draft {
    pub port: TextEdit,
    pub tags: TextEdit,
    pub group: Option<usize>,
    pub editor: Editor,
    pub name: TextEdit,
    pub address: TextEdit,
    pub user: TextEdit,
}

pub struct State {
    pub db: Option<crate::storage::Database>,
    pub notice: &'static str,
    pub passphrase: rune::SecretInput,
    pub new_tab: bool,
    pub finder: TextEdit,
    pub recent: Vec<usize>,
    pub settings: Option<rune::WindowHandle>,
    pub preferences: usize,
    pub font_size: u8,
    pub library: crate::library::Library,
    pub connecting: Vec<bool>,
    pub show_log: bool,
    pub logo: Pixels,
    pub tab: Tab,
    pub sessions: Vec<String>,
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
        let hosts = [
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
            port: 22,
            tags: String::new(),
            name: name.into(),
            user: user.into(),
            os: os.into(),
            group: Some(group),
            address: format!("192.0.2.{}", 10 + i),
        })
        .collect();
        Self {
            db: None,
            notice: "",
            passphrase: rune::SecretInput::empty(),
            new_tab: false,
            finder: TextEdit::new(""),
            recent: (0..11).collect(),
            preferences: 0,
            font_size: 14,
            settings: None,
            library: crate::library::Library::sample(),
            connecting: vec![],
            show_log: false,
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
        }
    }

    pub fn switch(&mut self, tab: Tab) {
        if tab == Tab::New {
            self.new_tab = true;
            self.finder = TextEdit::new("")
        }
        self.tab = tab;
        self.draft = None;
        self.split = None;
    }

    pub fn terminal(&mut self, name: String) {
        self.sessions.push(name);
        self.connecting.push(false);
        self.switch(Tab::Terminal(self.sessions.len() - 1));
    }

    pub fn close(&mut self, index: usize) {
        self.connecting.remove(index);
        self.sessions.remove(index);
        if let Tab::Terminal(active) = self.tab {
            if active == index {
                self.switch(Tab::Vaults)
            } else if active > index {
                self.tab = Tab::Terminal(active - 1)
            }
        }
    }

    pub fn preview(&mut self, name: String) {
        if name.trim().is_empty() {
            return;
        }
        if self.tab == Tab::New {
            self.new_tab = false
        }
        if let Some(i) = self.hosts.iter().position(|h| h.name == name) {
            self.recent.retain(|&j| j != i);
            self.recent.insert(0, i);
        }
        if let Some(i) = self.sessions.iter().position(|v| v == &name) {
            self.switch(Tab::Terminal(i));
            return;
        }
        self.terminal(name);
        self.connecting[self.sessions.len() - 1] = true;
        self.show_log = false;
    }

    pub fn edit(&mut self, editor: Editor) {
        let host = match editor {
            Editor::Host(Some(i)) => Some(&self.hosts[i]),
            _ => None,
        };
        self.draft = Some(Draft {
            group: host.map_or(self.group, |h| h.group),
            port: TextEdit::new(host.map_or(22, |h| h.port).to_string()),
            tags: TextEdit::new(host.map_or("", |h| &h.tags)),
            editor,
            name: TextEdit::new(host.map_or("", |h| &h.name)),
            address: TextEdit::new(host.map_or("", |h| &h.address)),
            user: TextEdit::new(host.map_or("", |h| &h.user)),
        });
    }

    pub fn save(&mut self) {
        let Some(d) = &self.draft else { return };
        let name = d.name.text.trim().to_string();
        if name.is_empty() {
            return;
        }
        match d.editor {
            Editor::Group => {
                self.groups.push(name);
                self.group = None;
            }
            Editor::Host(index) => {
                let Ok(port @ 1..) = d.port.text.parse::<u16>() else {
                    return;
                };
                let host = Host {
                    port,
                    tags: d.tags.text.trim().into(),
                    name,
                    user: d.user.text.trim().into(),
                    address: d.address.text.trim().into(),
                    group: d.group,
                    os: index.map_or_else(|| "SSH".into(), |i| self.hosts[i].os.clone()),
                };
                if let Some(i) = index {
                    self.hosts[i] = host
                } else {
                    self.hosts.push(host)
                }
            }
        }
        self.query = TextEdit::new("");
        self.draft = None;
        self.persist();
    }
}

pub fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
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
        Key::Enter if s.tab == Tab::New => crate::new_tab::first(s),
        Key::Command('1') => s.switch(Tab::Vaults),
        Key::Command('2') => s.switch(Tab::Sftp),
        Key::Command(c @ '3'..='9') if (c as usize - '3' as usize) < s.sessions.len() => {
            s.switch(Tab::Terminal(c as usize - '3' as usize))
        }
        Key::Escape if s.draft.is_some() => s.draft = None,
        Key::Enter if s.draft.is_some() => s.save(),
        Key::Enter if s.tab == Tab::Vaults && s.page == 0 && !s.query.text.trim().is_empty() => {
            s.preview(s.query.text.trim().into())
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
