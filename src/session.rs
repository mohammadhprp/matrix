use crate::{
    app::{State, Tab},
    icons::*,
    ssh::{Destination, Service},
    terminal::Terminal,
    ui::*,
};
use rune::{El, Icon, Key, KeyEvent, TextStyle, col, el, row};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Connecting,
    Open,
    Failed,
}

pub struct Session {
    pub id: u64,
    pub host: Option<u64>,
    pub credential: Option<u64>,
    pub name: String,
    pub target: Option<Destination>,
    pub service: Service,
    pub panes: Vec<Terminal>,
    pub focused: usize,
    pub phase: Phase,
    pub progress: f32,
    pub logs: Vec<String>,
    pub show_logs: bool,
    vertical: bool,
    pending: Option<String>,
    os_probe_started: bool,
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
        if self.phase != Phase::Open {
            return false;
        }
        self.panes.get(self.focused).is_some_and(|p| p.key(event))
    }
    fn paste(&mut self, value: &str) {
        if self.phase != Phase::Open || self.panes.is_empty() {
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
        if service == Service::Sftp {
            self.sftp_connect_host(i);
            self.new_tab = false;
            self.switch(Tab::Sftp);
            return;
        }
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
        let index = self.sessions.len() - 1;
        self.start(index, None);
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
            self.session(target.label(), None, None, Some(target), Service::Ssh);
            let index = self.sessions.len() - 1;
            self.start(index, None);
        } else {
            self.notice = "Enter user@host or user@[IPv6]:port".into()
        }
    }
    pub fn local(&mut self) {
        self.session("Local".into(), None, None, None, Service::Local);
        let index = self.sessions.len() - 1;
        self.start(index, None);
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
            os_probe_started: false,
            phase: Phase::Connecting,
            progress: 0.,
            logs: vec![],
            show_logs: false,
        });
        self.next_session += 1;
        self.switch(Tab::Terminal(self.sessions.len() - 1));
    }
    pub fn start(&mut self, i: usize, split: Option<bool>) {
        if self.locked() || i >= self.sessions.len() {
            return;
        }
        let session = &mut self.sessions[i];
        let splitting =
            split.is_some() && !session.panes.is_empty() && session.phase == Phase::Open;
        if self.demo {
            if splitting {
                self.notice = "Split panes open in a live session".into();
                return;
            }
            let id = session.id;
            session.phase = Phase::Connecting;
            session.progress = 0.;
            session.logs = vec![
                "Simulated preview · no network connection".into(),
                "Resolving saved host…".into(),
            ];
            session.show_logs = false;
            session.pending = None;
            session.os_probe_started = false;
            self.track_progress(id, true);
            return;
        }
        let credential = self.sessions[i].credential;
        let sftp = self.sessions[i].service == Service::Sftp;
        let Some(mut cmd) = self.sessions[i]
            .service
            .command(self.sessions[i].target.as_ref())
        else {
            self.sessions[i].phase = Phase::Failed;
            self.sessions[i]
                .logs
                .push("Check destination or forwarding rule".into());
            self.notice = "Check destination or forwarding rule".into();
            return;
        };
        let auth = match crate::agent::Auth::prepare(&mut cmd, credential) {
            Ok(auth) => auth,
            Err(e) => {
                self.sessions[i].phase = Phase::Failed;
                self.sessions[i].logs.push(e.into());
                self.notice = e.into();
                return;
            }
        };
        let handle = self.handle.clone();
        let id = self.sessions[i].id;
        match Terminal::spawn(cmd, handle, auth, sftp) {
            Ok(term) => {
                let session = &mut self.sessions[i];
                session.pending = None;
                if splitting {
                    if let Some(vertical) = split {
                        session.vertical = vertical;
                        session.focused = session.panes.len();
                        session.panes.push(term);
                    }
                    self.notice.clear();
                    self.events.push(format!(
                        "{} · {} · Pane opened",
                        session.service.title(),
                        session.endpoint()
                    ));
                } else {
                    session.panes.clear();
                    session.panes.push(term);
                    session.focused = 0;
                    session.os_probe_started = false;
                    session.phase = Phase::Connecting;
                    session.progress = 0.;
                    session.show_logs = false;
                    session.logs = vec![
                        format!("Opening {} session…", session.service.title()),
                        format!("SSH {}", session.endpoint()),
                    ];
                    self.notice.clear();
                    self.events.push(format!(
                        "{} · {} · Process opened",
                        session.service.title(),
                        session.endpoint()
                    ));
                    self.track_progress(id, false);
                }
                if self.events.len() > 200 {
                    self.events.remove(0);
                }
            }
            Err(_) => {
                self.sessions[i].phase = Phase::Failed;
                self.sessions[i]
                    .logs
                    .push("Unable to open pseudo-terminal".into());
                self.notice = "Unable to open pseudo-terminal".into();
            }
        }
    }
    fn track_progress(&self, session_id: u64, simulated: bool) {
        let Some(handle) = self.handle.clone() else {
            return;
        };
        thread::spawn(move || {
            let started = Instant::now();
            // Milliseconds since `started` when the pty first produced output, plus one so zero means unseen.
            let output_at = Arc::new(std::sync::atomic::AtomicU64::new(0));
            loop {
                thread::sleep(Duration::from_millis(40));
                let done = Arc::new(AtomicBool::new(false));
                let flag = done.clone();
                let output_at = output_at.clone();
                let update_handle = handle.clone();
                let probe_handle = handle.clone();
                update_handle.update(move |s, _| {
                    let demo = s.demo;
                    let Some(session) = s.sessions.iter_mut().find(|v| v.id == session_id) else {
                        flag.store(true, Ordering::Release);
                        return;
                    };
                    if session.phase != Phase::Connecting {
                        flag.store(true, Ordering::Release);
                        return;
                    }
                    let elapsed = started.elapsed().as_secs_f32();
                    if simulated {
                        session.progress = (elapsed / 1.2).clamp(0., 1.);
                        if elapsed >= 1.2 {
                            session.progress = 1.;
                            session.phase = Phase::Open;
                            session.logs.push("Connected · Simulated preview".into());
                            flag.store(true, Ordering::Release);
                        }
                        return;
                    }
                    session.progress = (1.0 - (-elapsed / 2.4).exp()) * 0.92;
                    if elapsed > 3.0
                        && !session
                            .logs
                            .iter()
                            .any(|line| line == "Waiting for OpenSSH…")
                    {
                        session.logs.push("Waiting for OpenSSH…".into());
                    }
                    if elapsed > 8.0
                        && !session
                            .logs
                            .iter()
                            .any(|line| line == "Still waiting for the server or authentication")
                    {
                        session
                            .logs
                            .push("Still waiting for the server or authentication".into());
                    }
                    if elapsed > 90. {
                        session.phase = Phase::Failed;
                        session.progress = 1.;
                        session.logs.push("Connection timed out".into());
                        flag.store(true, Ordering::Release);
                        return;
                    }
                    let Some(term) = session.panes.get(session.focused) else {
                        session.phase = Phase::Failed;
                        session.logs.push("No session process".into());
                        flag.store(true, Ordering::Release);
                        return;
                    };
                    if let Some(code) = term.exit() {
                        session.phase = Phase::Failed;
                        session.progress = 1.;
                        session.logs.push(format!("OpenSSH exited · status {code}"));
                        flag.store(true, Ordering::Release);
                        return;
                    }
                    let mut probe = None;
                    if term.output_seen() {
                        let now = started.elapsed().as_millis() as u64;
                        let seen = output_at.load(Ordering::Acquire);
                        if seen == 0 {
                            // Give OpenSSH a short grace period: failed authentication prints an error and exits.
                            output_at.store(now + 1, Ordering::Release);
                            session.logs.push("Receiving terminal output…".into());
                        } else if now.saturating_sub(seen - 1) >= 180 {
                            session.phase = Phase::Open;
                            session.progress = 1.;
                            session.logs.push("Connection established".into());
                            if !demo
                                && !session.os_probe_started
                                && session.service == Service::Ssh
                                && let Some(host_id) = session.host
                                && let Some(target) = session.target.clone()
                            {
                                session.os_probe_started = true;
                                probe = Some((host_id, session.credential, target));
                            }
                            flag.store(true, Ordering::Release);
                        }
                    }
                    if let Some((host_id, credential, target)) = probe {
                        let probe_handle = probe_handle.clone();
                        thread::spawn(move || {
                            for delay in [0u64, 4, 10, 20] {
                                if delay > 0 {
                                    thread::sleep(Duration::from_secs(delay));
                                    if !detect_still_wanted(&probe_handle, session_id, host_id) {
                                        break;
                                    }
                                }
                                match crate::ssh::probe_os(&target, credential) {
                                    crate::ssh::OsProbe::Detected(os) => {
                                        let app = probe_handle.clone();
                                        app.update(move |s, _| s.apply_detected_os(host_id, os));
                                        break;
                                    }
                                    // First contact may still be waiting for the user to accept
                                    // OpenSSH's host key prompt in the main session; retry later.
                                    crate::ssh::OsProbe::HostKeyUnknown => {}
                                    crate::ssh::OsProbe::Failed => break,
                                }
                            }
                        });
                    }
                });
                if done.load(Ordering::Acquire) {
                    break;
                }
                if started.elapsed() > Duration::from_secs(95) {
                    break;
                }
            }
        });
    }
}

fn detect_still_wanted(handle: &rune::AppHandle<State>, session_id: u64, host_id: u64) -> bool {
    let (tx, rx) = std::sync::mpsc::channel();
    let app = handle.clone();
    app.update(move |s, _| {
        let _ = tx.send(
            s.sessions
                .iter()
                .any(|v| v.id == session_id && v.phase == Phase::Open)
                && s.hosts.iter().any(|h| h.id == host_id && !h.os_detected),
        );
    });
    rx.recv_timeout(Duration::from_millis(500)).unwrap_or(false)
}

impl State {
    pub fn apply_detected_os(&mut self, host_id: u64, os: &'static str) {
        let Some(index) = self.hosts.iter().position(|h| h.id == host_id) else {
            return;
        };
        if self.hosts[index].os_detected {
            return;
        }
        let old_os = self.hosts[index].os.clone();
        let old_detected = self.hosts[index].os_detected;
        self.hosts[index].os = os.into();
        self.hosts[index].os_detected = true;
        if !self.persist() {
            self.hosts[index].os = old_os;
            self.hosts[index].os_detected = old_detected;
            return;
        }
        let name = self.hosts[index].name.clone();
        self.reindex();
        if let Some(d) = &mut self.draft
            && let crate::app::Editor::Host(Some(i)) = d.editor
            && self.hosts.get(i).is_some_and(|h| h.id == host_id)
            && !d.os_touched
        {
            d.os = os.into();
            d.detected = true;
        }
        if old_os != os {
            self.events.push(format!("OS detected · {name} · {os}"));
            if self.events.len() > 200 {
                self.events.remove(0);
            }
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

fn session_style(s: &State, session: &Session) -> (&'static Icon, u32) {
    if let Some(host) = session
        .host
        .and_then(|id| s.hosts.iter().find(|h| h.id == id))
    {
        crate::hosts::host_style(&host.os)
    } else if session.service == Service::Local {
        (&LOCAL, 0x214569)
    } else {
        (&HOST, 0x214569)
    }
}

fn host_tile(glyph: &'static Icon, tint: u32, size: f32) -> El {
    el().size(size, size)
        .center()
        .radius(10.)
        .fill(color(tint))
        .child(rune::icon(glyph, size * 0.55).color(color(WHITE)))
}

fn session_address(session: &Session) -> String {
    if let Some(target) = &session.target {
        match &session.service {
            Service::Ssh => format!("SSH {}", target.label()),
            Service::Sftp => format!("SFTP {}", target.label()),
            Service::Forward(rule) => format!("Tunnel · {rule}"),
            Service::Local => "Local shell".into(),
        }
    } else if session.service == Service::Local {
        "Local shell".into()
    } else {
        "SSH".into()
    }
}

fn progress_line(progress: f32) -> El {
    let fill = (320. * progress.clamp(0., 1.)).max(2.);
    row()
        .items_center()
        .gap(12.)
        .child(
            el().size(34., 34.)
                .center()
                .radius(17.)
                .fill(color(0x143b25))
                .child(rune::icon(&ROCKET, 16.).color(color(0x4ade80))),
        )
        .child(
            row()
                .w(320.)
                .h(4.)
                .radius(2.)
                .fill(color(IRON))
                .child(el().w(fill).h(4.).radius(2.).fill(color(0x4ade80))),
        )
        .child(
            el().size(34., 34.)
                .center()
                .radius(17.)
                .fill(color(0x1d2b21))
                .child(rune::icon(&TERMINAL, 16.).color(color(SILVER))),
        )
}

fn logs_panel(session: &Session) -> El {
    let mut panel = col()
        .key("session-logs")
        .w(460.)
        .px(12.)
        .py(10.)
        .gap(5.)
        .radius(10.)
        .fill(color(PANEL))
        .border(1., color(SLATE));
    if session.logs.is_empty() {
        panel = panel.child(meta("Waiting for session events…"));
    }
    for (i, line) in session.logs.iter().enumerate().rev().take(12) {
        panel = panel.child(
            meta(line)
                .key(format!("log-{i}"))
                .font(TextStyle::new(11., 400.).mono()),
        )
    }
    panel
}

fn host_header(s: &State, i: usize) -> El {
    let session = &s.sessions[i];
    let (glyph, tint) = session_style(s, session);
    row()
        .w(460.)
        .items_center()
        .gap(12.)
        .child(host_tile(glyph, tint, 40.))
        .child(
            col()
                .min_w(0.)
                .grow(1.)
                .gap(3.)
                .child(label(&session.name).font(TextStyle::new(15., 600.)))
                .child(meta(&session_address(session))),
        )
        .child(
            action(if session.show_logs {
                "Hide logs"
            } else {
                "Show logs"
            })
            .on_press(move |s: &mut State| s.sessions[i].show_logs = !s.sessions[i].show_logs),
        )
}

fn connecting(s: &State, i: usize) -> El {
    let session = &s.sessions[i];
    col()
        .key("connecting-view")
        .grow(1.)
        .center()
        .gap(26.)
        .child(host_header(s, i))
        .child(progress_line(session.progress))
        .children(session.show_logs.then(|| logs_panel(session)))
        .child(
            action("Cancel")
                .key("cancel-connect")
                .on_press(move |s: &mut State| s.close(i)),
        )
        .child(meta(if s.demo {
            "Simulated connection · demo data stays in memory"
        } else {
            "Connecting with OpenSSH · verification stays with OpenSSH"
        }))
}

fn failed(s: &State, i: usize) -> El {
    let session = &s.sessions[i];
    let last = session.logs.last().cloned().unwrap_or_default();
    col()
        .key("failed-view")
        .grow(1.)
        .center()
        .gap(20.)
        .child(host_header(s, i))
        .child(
            label("Connection failed")
                .font(TextStyle::new(15., 600.))
                .color(color(0xf87171)),
        )
        .children((!last.is_empty()).then(|| meta(&last)))
        .children(session.show_logs.then(|| logs_panel(session)))
        .child(
            row()
                .gap(10.)
                .items_center()
                .child(
                    primary()
                        .label("Reconnect")
                        .child(label("Reconnect").color(color(IRON)))
                        .on_press(move |s: &mut State| s.start(i, None)),
                )
                .children((!session.panes.is_empty()).then(|| {
                    action("View terminal")
                        .on_press(move |s: &mut State| s.sessions[i].phase = Phase::Open)
                }))
                .child(action("Cancel").on_press(move |s: &mut State| s.close(i))),
        )
}

pub fn view(s: &State, i: usize, (w, h): (f32, f32)) -> El {
    let session = &s.sessions[i];
    match session.phase {
        Phase::Connecting => return connecting(s, i),
        Phase::Failed => return failed(s, i),
        Phase::Open => {}
    }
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
            let name = s.sessions[i].name.clone();
            let host_id = s.sessions[i].host;
            let credential = s.sessions[i].credential;
            let Some(target) = s.sessions[i].target.clone() else {
                return;
            };
            s.sftp_connect_target(name, host_id, credential, target);
            s.new_tab = false;
            s.switch(Tab::Sftp);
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
