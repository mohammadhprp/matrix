use rune::{Key, KeyEvent, Pixels, TextEdit, TrayIcon, Tx};

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Vaults,
    Sftp,
    Terminal(usize),
}

pub struct Host {
    pub name: String,
    pub address: String,
    pub user: String,
    pub os: &'static str,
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
    pub editor: Editor,
    pub name: TextEdit,
    pub address: TextEdit,
    pub user: TextEdit,
}

pub struct State {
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
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, user, os, group))| Host {
            name: name.into(),
            user: user.into(),
            os,
            group: Some(group),
            address: format!("192.0.2.{}", 10 + i),
        })
        .collect();
        Self {
            logo: Pixels::from_rgba(pic.width, pic.height, pic.rgba),
            tab: Tab::Vaults,
            sessions: vec!["api-01".into(), "mac-mini".into()],
            collapsed: false,
            page: 0,
            list: false,
            query: TextEdit::new(""),
            groups: vec!["Production".into(), "Staging".into(), "Personal".into()],
            group: None,
            hosts,
            draft: None,
            split: None,
        }
    }

    pub fn switch(&mut self, tab: Tab) {
        self.tab = tab;
        self.draft = None;
        self.split = None;
    }

    pub fn terminal(&mut self, name: String) {
        self.sessions.push(name);
        self.switch(Tab::Terminal(self.sessions.len() - 1));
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
        self.draft = Some(Draft {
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
                let host = Host {
                    name,
                    user: d.user.text.trim().into(),
                    address: d.address.text.trim().into(),
                    group: index.map_or(self.group, |i| self.hosts[i].group),
                    os: index.map_or("SSH", |i| self.hosts[i].os),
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
    }
}

pub fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    match event.key {
        Key::Command('q') => tx.quit(),
        Key::Command('w') => {
            if let Tab::Terminal(i) = s.tab {
                s.close(i)
            } else {
                tx.close_window()
            }
        }
        Key::Command('b') => s.collapsed = !s.collapsed,
        Key::Command('t') => s.terminal("Local".into()),
        Key::Command('1') => s.switch(Tab::Vaults),
        Key::Command('2') => s.switch(Tab::Sftp),
        Key::Command(c @ '3'..='9') if (c as usize - '3' as usize) < s.sessions.len() => {
            s.switch(Tab::Terminal(c as usize - '3' as usize))
        }
        Key::Escape if s.draft.is_some() => s.draft = None,
        Key::Enter if s.draft.is_some() => s.save(),
        _ if s.tab != Tab::Vaults || s.page != 0 || s.draft.is_some() => return false,
        Key::Command('f') => tx.focus("search", true),
        Key::Command('n') => s.edit(Editor::Host(None)),
        Key::Escape if !s.query.text.is_empty() => s.query = TextEdit::new(""),
        Key::Escape => s.group = None,
        _ => return false,
    }
    true
}
