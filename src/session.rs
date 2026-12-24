use crate::{
    app::{State, Tab},
    icons::*,
    ssh::{Destination, Service},
    terminal::Terminal,
    ui::*,
};
use rune::{El, Key, KeyEvent, col, row};

pub struct Session {
    pub id: u64,
    pub host: Option<u64>,
    pub credential: Option<u64>,
    pub name: String,
    pub target: Option<Destination>,
    pub service: Service,
    pub panes: Vec<Terminal>,
    focused: usize,
    vertical: bool,
    pending: Option<String>,
}

impl Session {
    pub fn review(&mut self, text: String) {
        self.pending = Some(text)
    }
    pub fn endpoint(&self) -> String {
        self.target
            .as_ref()
            .map_or_else(|| "Local shell".into(), Destination::label)
    }
    pub fn key(&mut self, event: &KeyEvent) -> bool {
        if self.pending.is_some() {
            if event.key == Key::Escape {
                self.pending = None
            }
            return !event.mods.cmd;
        }
        self.panes.get(self.focused).is_some_and(|p| p.key(event))
    }
    fn paste(&mut self, value: &str) {
        if self.panes.is_empty() {
            return;
        }
        if value.chars().any(|c| c.is_control()) || value.len() > 200 {
            self.pending = Some(value.into())
        } else {
            self.panes[self.focused].paste(value);
        }
    }
}

impl State {
    pub fn open_host(&mut self, i: usize, service: Service) {
        let host = &self.hosts[i];
        let target = Destination::from_host(host);
        let id = host.id;
        let credential = host.credential;
        if let Some(idx) = self.sessions.iter().position(|v| {
            v.host == Some(id) && v.service == service && v.target.as_ref() == Some(&target)
        }) {
            self.new_tab = false;
            self.switch(Tab::Terminal(idx));
            return;
        }
        self.recent.retain(|&j| j != i);
        self.recent.insert(0, i);
        self.session(
            host.name.clone(),
            Some(id),
            credential,
            Some(target),
            service,
        );
    }
    pub fn quick(&mut self) {
        let q = self.query.text.trim().to_owned();
        if q.is_empty() {
            return;
        }
        let hits = self.index.find(&q, self.group);
        if hits.len() == 1 {
            self.open_host(hits[0], Service::Ssh)
        } else if hits.len() > 1 {
            self.notice = "Choose a matching host".into()
        } else {
            self.direct(&q)
        }
    }
    pub fn direct(&mut self, q: &str) {
        if let Some(target) = Destination::parse(q) {
            self.session(target.label(), None, None, Some(target), Service::Ssh)
        } else {
            self.notice = "Enter user@host or user@[IPv6]:port".into()
        }
    }
    pub fn local(&mut self) {
        self.session("Local".into(), None, None, None, Service::Local);
        if !self.demo {
            self.start(self.sessions.len() - 1, None)
        }
    }
    fn session(
        &mut self,
        name: String,
        host: Option<u64>,
        credential: Option<u64>,
        target: Option<Destination>,
        service: Service,
    ) {
        self.notice.clear();
        self.new_tab = false;
        self.sessions.push(Session {
            id: self.next_session,
            host,
            credential,
            name,
            target,
            service,
            panes: vec![],
            focused: 0,
            vertical: false,
            pending: None,
        });
        self.next_session += 1;
        self.switch(Tab::Terminal(self.sessions.len() - 1));
    }
    pub fn start(&mut self, i: usize, split: Option<bool>) {
        if self.demo || self.locked() {
            return;
        }
        let credential = self.sessions[i].credential;
        let sftp = self.sessions[i].service == Service::Sftp;
        let Some(mut cmd) = self.sessions[i]
            .service
            .command(self.sessions[i].target.as_ref())
        else {
            self.notice = "Check destination or forwarding rule".into();
            return;
        };
        let auth = match crate::agent::Auth::prepare(&mut cmd, credential) {
            Ok(auth) => auth,
            Err(e) => {
                self.notice = e.into();
                return;
            }
        };
        let handle = self.handle.clone();
        match Terminal::spawn(cmd, handle, auth, sftp) {
            Ok(term) => {
                let session = &mut self.sessions[i];
                session.pending = None;
                if session.panes.is_empty() {
                    session.panes.push(term)
                } else if let Some(vertical) = split {
                    session.vertical = vertical;
                    session.focused = session.panes.len();
                    session.panes.push(term);
                } else {
                    session.panes[session.focused] = term
                }
                self.notice.clear();
                self.events.push(format!(
                    "{} · {} · Process opened",
                    session.service.title(),
                    session.endpoint()
                ));
                if self.events.len() > 200 {
                    self.events.remove(0);
                }
            }
            Err(_) => self.notice = "Unable to open pseudo-terminal".into(),
        }
    }
}

pub fn action(name: &str) -> El {
    row()
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .center()
        .px(10.)
        .h(30.)
        .radius(8.)
        .fill(color(GRAPHITE))
        .hover_fill(color(SLATE))
        .child(label(name))
}

pub fn view(s: &State, i: usize, (w, h): (f32, f32)) -> El {
    let session = &s.sessions[i];
    let Some(active) = session.panes.get(session.focused) else {
        return col()
            .grow(1.)
            .center()
            .gap(16.)
            .child(title(&session.name))
            .child(label(&session.endpoint()))
            .child(meta(
                "Uses local OpenSSH settings. Verify new host fingerprints independently.",
            ))
            .children(if let Service::Forward(rule) = &session.service {
                Some(label(rule))
            } else {
                None
            })
            .child(
                row()
                    .gap(10.)
                    .items_center()
                    .child(action("Cancel").on_press(move |s: &mut State| s.close(i)))
                    .children((session.service == Service::Ssh).then(|| {
                        action("Open in Terminal")
                            .key("external")
                            .on_press(move |s: &mut State| {
                                s.notice = if s.sessions[i]
                                    .target
                                    .as_ref()
                                    .is_some_and(Destination::external)
                                {
                                    "Opened in Terminal"
                                } else {
                                    "Terminal handoff failed"
                                }
                                .into()
                            })
                    }))
                    .child(
                        primary()
                            .label("Connect")
                            .child(label("Connect").color(color(IRON)))
                            .on_press(move |s: &mut State| s.start(i, None)),
                    ),
            );
    };
    let status = active
        .exit()
        .map_or_else(|| "Session open".to_string(), |n| format!("Exited · {n}"));
    let mut toolbar = row()
        .h(42.)
        .items_center()
        .gap(6.)
        .px(10.)
        .fill(color(PANEL))
        .child(badge(session.service.title()))
        .child(label(&session.endpoint()).min_w(0.).shrink())
        .child(meta(&status))
        .child(space());
    if active.exit().is_some() {
        toolbar = toolbar.child(
            action("Reconnect")
                .key("retry")
                .on_press(move |s: &mut State| s.start(i, None)),
        );
    }
    if session.service == Service::Ssh {
        toolbar = toolbar.child(action("SFTP").key("files").on_press(move |s: &mut State| {
            let a = &s.sessions[i];
            s.session(
                format!("SFTP · {}", a.name),
                a.host,
                a.credential,
                a.target.clone(),
                Service::Sftp,
            )
        }));
    }
    toolbar = toolbar
        .child(button("Scroll up", &UP).on_press(move |s: &mut State| {
            let v = &s.sessions[i];
            v.panes[v.focused].scroll(15)
        }))
        .child(button("Scroll down", &DOWN).on_press(move |s: &mut State| {
            let v = &s.sessions[i];
            v.panes[v.focused].scroll(-15)
        }));
    if session.panes.len() == 1 && !matches!(session.service, Service::Forward(_)) {
        for (vertical, name, glyph) in [
            (false, "Split vertically", &SPLIT),
            (true, "Split horizontally", &STACK),
        ] {
            toolbar = toolbar.child(
                button(name, glyph)
                    .key(name)
                    .on_press(move |s: &mut State| s.start(i, Some(vertical))),
            )
        }
    } else if session.panes.len() > 1 {
        toolbar = toolbar.child(
            button("Close focused pane", &CLOSE)
                .key("close-pane")
                .on_press(move |s: &mut State| {
                    let v = &mut s.sessions[i];
                    v.panes.remove(v.focused);
                    v.focused = 0;
                    v.pending = None;
                }),
        )
    }
    let mut body = col().grow(1.).min_h(0.).child(toolbar);
    let mut height = h - 88.;
    if let Some(paste) = &session.pending {
        height -= 42.;
        body = body.child(
            row()
                .key("review")
                .h(42.)
                .gap(10.)
                .items_center()
                .px(10.)
                .child(label("Review paste"))
                .child(
                    meta(&paste.escape_debug().take(200).collect::<String>())
                        .min_w(0.)
                        .grow(1.),
                )
                .child(action("Cancel").on_press(move |s: &mut State| s.sessions[i].pending = None))
                .child(action("Paste").on_press(move |s: &mut State| {
                    let v = &mut s.sessions[i];
                    if let Some(value) = v.pending.take()
                        && !v.panes[v.focused].paste(&value)
                    {
                        s.notice = "Unsupported paste or input queue full".into()
                    }
                })),
        )
    }
    if session.service == Service::Sftp {
        height -= 28.;
        body = body.child(
            meta("   ls · lls · cd · lcd · get remote_file · put local_file · help · bye").h(28.),
        )
    }
    let mut panes = if session.vertical { col() } else { row() };
    let count = session.panes.len() as f32;
    for (j, p) in session.panes.iter().enumerate() {
        let (width, height) = if session.vertical {
            (w, height / count)
        } else {
            (w / count, height)
        };
        panes = panes.child(
            p.view(width, height, s.font_size as f32, session.focused == j)
                .key(format!("pane-{j}"))
                .size(width, height)
                .on_press(move |s: &mut State| {
                    let v = &mut s.sessions[i];
                    if v.pending.is_none() {
                        v.focused = j
                    }
                }),
        )
    }
    body.child(panes.key("panes").min_h(0.).grow(1.))
}

pub fn paste(s: &mut State, value: &str) {
    if let Tab::Terminal(i) = s.tab {
        s.sessions[i].paste(value)
    }
}
