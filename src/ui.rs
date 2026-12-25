use crate::{
    app::{State, Tab},
    hosts,
    icons::*,
};
use rune::{Color, Cx, El, Icon, TextStyle, col, el, icon, row, text};

pub fn color(hex: u32) -> Color {
    Color::srgb(hex)
}
// A restrained cool-charcoal hierarchy keeps the chrome legible without
// competing with the terminal or the colored operating-system tiles.
pub const BG: u32 = 0x13161c;
pub const TERMINAL_BG: u32 = 0x0b0d11;
pub const SIDEBAR_WIDTH: f32 = 188.;
pub const TOPBAR_HEIGHT: f32 = 46.;
pub const NOTICE_HEIGHT: f32 = 32.;
pub const LIVE: u32 = 0x4ade80;
pub const CAUTION: u32 = 0xfbbf24;
pub const ERROR: u32 = 0xf87171;
pub const PANEL: u32 = 0x191d24;
pub const WELL: u32 = 0x212631;
pub const GRAPHITE: u32 = 0x292f3b;
pub const SLATE: u32 = 0x323945;
pub const BORDER: u32 = 0x3e4756;
pub const IRON: u32 = 0x505764;
pub const SMOKE: u32 = 0x818a99;
pub const SILVER: u32 = 0xa8b0bf;
pub const MIST: u32 = 0xe0e5ed;
pub const WHITE: u32 = 0xf3f5fa;

pub fn badge(value: &str) -> El {
    row()
        .h(20.)
        .px(6.)
        .center()
        .radius(6.)
        .fill(color(GRAPHITE))
        .child(meta(value).color(color(MIST)))
}

pub fn primary() -> El {
    row()
        .role("button")
        .focusable(true)
        .h(32.)
        .px(12.)
        .gap(8.)
        .center()
        .radius(8.)
        .fill(color(MIST))
        .hover_fill(color(WHITE))
}

pub fn label(value: &str) -> El {
    text(value.to_owned())
        .font(TextStyle::new(13., 500.))
        .color(color(WHITE))
        .truncate()
}
pub fn meta(value: &str) -> El {
    label(value)
        .font(TextStyle::new(12., 400.))
        .color(color(SILVER))
}
pub fn status_dot(tint: u32) -> El {
    el().size(7., 7.).radius(4.).fill(color(tint))
}
pub fn title(value: &str) -> El {
    label(value).font(TextStyle::new(14., 600.))
}
pub fn space() -> El {
    el().grow(1.)
}
pub fn button(name: &str, glyph: &'static Icon) -> El {
    row()
        .role("button")
        .label(name.to_owned())
        .help(name.to_owned())
        .focusable(true)
        .size(28., 28.)
        .center()
        .radius(8.)
        .hover_fill(color(GRAPHITE))
        .child(icon(glyph, 16.).color(color(SILVER)))
}

const NAV: [(&str, &Icon); 6] = [
    ("Hosts", &HOST),
    ("Keychain", &KEY),
    ("Port Forwarding", &PORT),
    ("Snippets", &CODE),
    ("Known Hosts", &KNOWN),
    ("Logs", &HISTORY),
];

fn sidebar(s: &State) -> El {
    let mut panel = col()
        .w(SIDEBAR_WIDTH)
        .h_full()
        .fill(color(PANEL))
        .px(10.)
        .py(14.)
        .gap(5.)
        .border_sides([0., 1., 0., 0.], color(SLATE))
        .child(
            row()
                .h(26.)
                .px(8.)
                .items_center()
                .child(meta("VAULT").font(TextStyle::new(10., 600.)))
                .child(space())
                .child(
                    meta(if s.demo { "Preview" } else { "Local" }).font(TextStyle::new(10., 400.)),
                ),
        );
    for (i, (name, glyph)) in NAV.into_iter().enumerate() {
        let selected = i == s.page;
        panel = panel.child(
            row()
                .h(38.)
                .items_center()
                .gap(11.)
                .px(10.)
                .radius(8.)
                .role("button")
                .label(name)
                .focusable(true)
                .fill(color(if selected { GRAPHITE } else { PANEL }))
                .hover_fill(color(if selected { GRAPHITE } else { WELL }))
                .child(icon(glyph, 16.).color(color(if selected { WHITE } else { SILVER })))
                .child(label(name).min_w(0.).grow(1.).color(color(if selected {
                    WHITE
                } else {
                    SILVER
                })))
                .children(selected.then(|| el().size(3., 16.).radius(2.).fill(color(LIVE))))
                .on_press(move |s: &mut State| {
                    s.page = i;
                    s.secret_editor = None;
                    s.library.navigate();
                    s.draft = None;
                    if i == 4 {
                        s.refresh_known_hosts();
                    }
                }),
        );
    }
    panel.child(space()).child(
        row()
            .key("vault-settings")
            .h(38.)
            .px(10.)
            .gap(10.)
            .items_center()
            .radius(8.)
            .role("button")
            .label("Settings")
            .focusable(true)
            .hover_fill(color(GRAPHITE))
            .child(icon(&SETTINGS, 16.).color(color(SILVER)))
            .child(label("Settings").color(color(MIST)).grow(1.))
            .child(meta("⌘,"))
            .on_press(|s: &mut State| crate::settings::open(s, 0)),
    )
}

fn tab(s: &State, kind: Tab, name: &str, glyph: &'static Icon) -> El {
    let active = s.tab == kind;
    let (glyph, tint) = if let Tab::Terminal(i) = kind {
        if let Some(session) = s.sessions.get(i) {
            match session.phase {
                crate::session::Phase::Connecting => (&LOADER, SILVER),
                crate::session::Phase::Open if s.demo || session.connected() => {
                    (&TERMINAL, 0x4ade80)
                }
                crate::session::Phase::Open => (&TERMINAL, SILVER),
                crate::session::Phase::Failed => (&WARN, 0xf87171),
            }
        } else {
            (glyph, SILVER)
        }
    } else {
        (glyph, SILVER)
    };
    let mut item = row()
        .h(32.)
        .items_center()
        .gap(7.)
        .px(10.)
        .radius(8.)
        .fill(color(if active { GRAPHITE } else { PANEL }))
        .border(1., color(if active { BORDER } else { PANEL }))
        .hover_fill(color(GRAPHITE))
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .child(icon(glyph, 15.).color(color(tint)))
        .child(
            label(name)
                .max_w(142.)
                .color(color(if active { WHITE } else { SILVER })),
        )
        .on_press(move |s: &mut State| s.switch(kind));
    if let Tab::Terminal(i) = kind {
        item = item.child(
            button("Close tab", &CLOSE)
                .size(18., 18.)
                .on_press(move |s: &mut State| s.close(i)),
        );
    }
    item
}

fn bar(s: &State, inset: f32) -> El {
    let mut tabs = row()
        .min_w(0.)
        .shrink()
        .scroll_x()
        .gap(4.)
        .items_center()
        .child(tab(s, Tab::Vaults, "Vaults", &VAULT).key("vaults-tab"))
        .child(tab(s, Tab::Sftp, "SFTP", &FOLDER).key("sftp-tab"));
    for (i, session) in s.sessions.iter().enumerate() {
        tabs = tabs.child(
            tab(s, Tab::Terminal(i), &session.name, &TERMINAL)
                .key(format!("session-{}", session.id))
                .help(session.endpoint()),
        );
    }
    if s.new_tab {
        tabs = tabs.child(
            row()
                .key("new-tab")
                .items_center()
                .h(30.)
                .w(182.)
                .px(8.)
                .gap(8.)
                .radius(8.)
                .fill(color(if s.tab == Tab::New { GRAPHITE } else { WELL }))
                .child(button("Close new tab", &CLOSE).on_press(|s: &mut State| {
                    s.new_tab = false;
                    if s.tab == Tab::New {
                        s.switch(Tab::Vaults)
                    }
                }))
                .child(
                    label("New Tab")
                        .grow(1.)
                        .on_press(|s: &mut State| s.switch(Tab::New)),
                ),
        );
    }
    row()
        .h(TOPBAR_HEIGHT)
        .pl(inset + 12.)
        .pr(16.)
        .gap(8.)
        .items_center()
        .fill(color(PANEL))
        .border_sides([0., 0., 1., 0.], color(SLATE))
        .child(
            button("Toggle sidebar", &SIDEBAR).on_press(|s: &mut State| {
                if s.tab != Tab::Vaults {
                    s.switch(Tab::Vaults);
                    s.collapsed = false
                } else {
                    s.collapsed = !s.collapsed
                }
            }),
        )
        .child(tabs)
        .child(
            button("New tab", &PLUS).on_press(|s: &mut State, tx: &mut rune::Tx| {
                s.switch(Tab::New);
                tx.focus("finder", true)
            }),
        )
        .child(space().h_full().min_w(20.).window_drag())
        .child(badge(if s.demo {
            "Demo mode"
        } else if s.db.as_ref().is_some_and(|db| db.protected()) {
            "Encrypted vault"
        } else if s.db.is_some() {
            "Local vault"
        } else {
            "Vault offline"
        }))
}

fn terminal(s: &State, i: usize, name: &str) -> El {
    let pane = || {
        col()
            .grow(1.)
            .min_w(0.)
            .min_h(0.)
            .px(16.)
            .py(16.)
            .gap(12.)
            .fill(color(TERMINAL_BG))
            .child(meta("Terminal preview · No shell connected"))
            .child(
                row()
                    .items_center()
                    .gap(8.)
                    .child(
                        label(&format!("{name} ~ %"))
                            .font(TextStyle::new(s.font_size as f32, 400.).mono()),
                    )
                    .child(el().size(8., 16.).fill(color(0x00ff66))),
            )
    };
    let mut panes = if s.split == Some(true) { col() } else { row() };
    panes = panes.grow(1.).gap(1.).fill(color(BORDER)).child(pane());
    if s.split.is_some() {
        panes = panes.child(pane())
    }
    col()
        .grow(1.)
        .child(
            row()
                .h(38.)
                .px(12.)
                .items_center()
                .gap(8.)
                .fill(color(PANEL))
                .border_sides([0., 0., 1., 0.], color(SLATE))
                .child(icon(&TERMINAL, 16.).color(color(SILVER)))
                .child(label(name))
                .child(meta("Simulated session"))
                .child(space())
                .child(button("Open SFTP", &FOLDER).on_press(move |s: &mut State| {
                    let Some(id) = s.sessions.get(i).and_then(|v| v.host) else {
                        return;
                    };
                    let Some(index) = s.hosts.iter().position(|h| h.id == id) else {
                        return;
                    };
                    s.sftp_connect_host(index);
                    s.new_tab = false;
                    s.switch(Tab::Sftp);
                }))
                .child(
                    button("Split vertically", &SPLIT)
                        .on_press(|s: &mut State| s.split = Some(false)),
                )
                .child(
                    button("Split horizontally", &STACK)
                        .on_press(|s: &mut State| s.split = Some(true)),
                )
                .children(s.split.map(|_| {
                    button("Remove split", &CLOSE).on_press(|s: &mut State| s.split = None)
                })),
        )
        .child(panes)
}

pub fn destinations(s: &State, service: crate::ssh::Service) -> El {
    let mut list = col()
        .grow(1.)
        .px(32.)
        .py(24.)
        .gap(10.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        })
        .child(title(&format!("{} · Choose a host", service.title())));
    if s.hosts.is_empty() {
        list = list.child(meta("Add a host in Vaults first."))
    }
    for (i, h) in s.hosts.iter().enumerate() {
        let target = service.clone();
        list = list.child(
            hosts::card(&h.name)
                .key(format!("destination-{}", h.id))
                .child(icon(&HOST, 18.).color(color(SILVER)))
                .child(label(&h.name))
                .child(meta(&crate::ssh::Destination::from_host(h).label()))
                .on_press(move |s: &mut State| s.open_host(i, target.clone())),
        )
    }
    list
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    if s.locked() {
        return col()
            .key("locked")
            .w_full()
            .h_full()
            .fill(color(BG))
            .center()
            .gap(16.)
            .child(icon(&LOCK, 32.).color(color(SILVER)))
            .child(title("Unlock matrix"))
            .child(
                rune::secret_input(&s.passphrase, TextStyle::new(14., 400.))
                    .key("unlock")
                    .label("Vault passphrase")
                    .placeholder("Vault passphrase", color(SILVER))
                    .w(320.)
                    .h(38.)
                    .px(12.)
                    .radius(8.)
                    .fill(color(WELL))
                    .color(color(WHITE))
                    .on_secret_edit(|s: &mut State| &mut s.passphrase),
            )
            .child(crate::session::action("Unlock").on_press(State::vault_action))
            .child(meta(&s.notice));
    }
    let (width, height) = cx.window_size();
    let notice_height = if s.notice.is_empty() {
        0.
    } else {
        NOTICE_HEIGHT
    };
    let viewport = (width, height - notice_height);
    let body = match s.tab {
        Tab::New => crate::new_tab::view(s),
        Tab::Vaults => {
            let available = width - if s.collapsed { 0. } else { SIDEBAR_WIDTH };
            row()
                .key("vaults")
                .grow(1.)
                .min_h(0.)
                .children((!s.collapsed).then(|| sidebar(s).key("sidebar")))
                .child(if s.page == 0 {
                    hosts::dashboard(s, available).key("dashboard")
                } else {
                    crate::library::view(s, available).key(format!("page-{}", s.page))
                })
        }
        Tab::Sftp => crate::sftp::view(s, viewport).key("sftp"),
        Tab::Terminal(i)
            if s.demo
                && s.sessions
                    .get(i)
                    .is_some_and(|v| v.phase == crate::session::Phase::Open) =>
        {
            terminal(s, i, &s.sessions[i].name).key(format!("terminal-{i}"))
        }
        Tab::Terminal(i) => crate::session::view(s, i, viewport).key(format!(
            "terminal-{}-{}",
            s.sessions.get(i).map_or(0, |v| v.id),
            s.sessions.get(i).map_or(0, |v| v.panes.len())
        )),
    };
    col()
        .w_full()
        .h_full()
        .fill(color(BG))
        .child(bar(s, cx.titlebar_inset()))
        .child(body)
        .children((!s.notice.is_empty()).then(|| {
            row()
                .key("notice-bar")
                .h(NOTICE_HEIGHT)
                .px(12.)
                .items_center()
                .gap(10.)
                .fill(color(PANEL))
                .border_sides([1., 0., 0., 0.], color(SLATE))
                .child(icon(&HOST, 14.).color(color(SILVER)))
                .child(meta(&s.notice).min_w(0.).grow(1.).help(s.notice.clone()))
                .child(
                    button("Dismiss notice", &CLOSE)
                        .size(24., 24.)
                        .on_press(|s: &mut State| s.notice.clear()),
                )
        }))
        .on_paste(|s: &mut State, v, _| crate::session::paste(s, v))
}
