use crate::{
    app::{State, Tab},
    hosts,
    icons::*,
};
use rune::{Color, Cx, El, Icon, TextStyle, col, el, icon, row, text};

pub fn color(hex: u32) -> Color {
    Color::srgb(hex)
}
pub const BG: u32 = 0x040506;
pub const PANEL: u32 = 0x07080a;
pub const WELL: u32 = 0x111214;
pub const GRAPHITE: u32 = 0x1b1c1e;
pub const SLATE: u32 = 0x2f3031;
pub const BORDER: u32 = 0x363739;
pub const IRON: u32 = 0x454647;
pub const SMOKE: u32 = 0x6a6b6c;
pub const SILVER: u32 = 0x9c9c9d;
pub const MIST: u32 = 0xe6e6e6;
pub const WHITE: u32 = 0xffffff;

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
pub fn dot(active: bool) -> El {
    el().size(7., 7.)
        .radius(4.)
        .fill(color(if active { 0x4ade80 } else { SMOKE }))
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
        .w(168.)
        .h_full()
        .fill(color(PANEL))
        .px(8.)
        .py(12.)
        .gap(6.)
        .border_sides([0., 1., 0., 0.], color(SLATE));
    for (i, (name, glyph)) in NAV.into_iter().enumerate() {
        let selected = i == s.page;
        panel = panel.child(
            row()
                .h(34.)
                .items_center()
                .gap(10.)
                .px(8.)
                .radius(8.)
                .role("button")
                .label(name)
                .focusable(true)
                .fill(color(if selected { GRAPHITE } else { PANEL }))
                .hover_fill(color(if selected { GRAPHITE } else { WELL }))
                .child(icon(glyph, 16.).color(color(if selected { WHITE } else { SILVER })))
                .child(label(name).color(color(if selected { WHITE } else { MIST })))
                .on_press(move |s: &mut State| {
                    s.page = i;
                    s.library.navigate();
                    s.draft = None;
                }),
        );
    }
    panel
}

fn tab(s: &State, kind: Tab, name: &str, glyph: &'static Icon) -> El {
    let active = s.tab == kind;
    let mut item = row()
        .h(30.)
        .items_center()
        .gap(8.)
        .px(12.)
        .radius(8.)
        .fill(color(if active && matches!(kind, Tab::Terminal(_)) {
            0x153326
        } else if active {
            GRAPHITE
        } else {
            WELL
        }))
        .border(1., color(if active { BORDER } else { PANEL }))
        .hover_fill(color(GRAPHITE))
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .child(if matches!(kind, Tab::Terminal(_)) {
            dot(true)
        } else {
            icon(glyph, 15.).color(color(SILVER))
        })
        .child(label(name).max_w(130.).color(color(
            if active && matches!(kind, Tab::Terminal(_)) {
                0x4ade80
            } else if active {
                WHITE
            } else {
                SILVER
            },
        )))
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
    for (i, name) in s.sessions.iter().enumerate() {
        tabs = tabs.child(tab(s, Tab::Terminal(i), name, &TERMINAL).key(format!("session-{i}")));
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
        .h(46.)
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
        .child(badge(if !s.notice.is_empty() {
            s.notice
        } else if s.db.is_some() {
            "Local vault"
        } else {
            "Layout preview"
        }))
}

fn terminal(s: &State, name: &str) -> El {
    let pane = || {
        col()
            .grow(1.)
            .min_w(0.)
            .min_h(0.)
            .px(16.)
            .py(16.)
            .gap(12.)
            .fill(color(BG))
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
                .gap(6.)
                .child(label(name))
                .child(space())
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

fn placeholder(name: &str, glyph: &'static Icon, description: &str) -> El {
    col()
        .key(name.to_owned())
        .grow(1.)
        .center()
        .gap(10.)
        .child(icon(glyph, 28.).color(color(SILVER)))
        .child(title(name))
        .child(meta(description))
}

fn connection(s: &State, i: usize) -> El {
    let name = &s.sessions[i];
    let endpoint = s.hosts.iter().find(|h| h.name == *name).map_or_else(
        || name.clone(),
        |h| format!("SSH {}@{}:{}", h.user, h.address, h.port),
    );
    let action = |name: &str| {
        row()
            .role("button")
            .label(name.to_owned())
            .focusable(true)
            .center()
            .px(12.)
            .h(32.)
            .radius(8.)
            .fill(color(GRAPHITE))
            .hover_fill(color(SLATE))
            .child(label(name))
    };
    col().grow(1.).items_center().pt(88.).child(
        col()
            .w(380.)
            .gap(20.)
            .child(
                row()
                    .items_center()
                    .gap(12.)
                    .child(crate::hosts::tile(&HOST, 0x214569))
                    .child(
                        col()
                            .grow(1.)
                            .min_w(0.)
                            .gap(4.)
                            .child(label(name))
                            .child(meta(&endpoint)),
                    )
                    .child(
                        action(if s.show_log { "Hide logs" } else { "Show logs" })
                            .on_press(|s: &mut State| s.show_log = !s.show_log),
                    ),
            )
            .child(
                row()
                    .items_center()
                    .child(icon(&PORT, 24.).color(color(0x4ade80)))
                    .child(space().h(2.).fill(color(BORDER)))
                    .child(icon(&TERMINAL, 22.).color(color(SILVER))),
            )
            .children(s.show_log.then(|| {
                meta(if s.db.is_some() {
                    "SSH prompts and output appear in Terminal."
                } else {
                    "Preview only · No network connection was opened."
                })
            }))
            .child(
                row()
                    .child(action("Close").on_press(move |s: &mut State| s.close(i)))
                    .child(space())
                    .children(s.db.is_some().then(|| {
                        action("SSH in Terminal")
                            .key("ssh")
                            .on_press(move |s: &mut State| crate::ssh::launch(s, i))
                    }))
                    .child(
                        action("Preview terminal")
                            .on_press(move |s: &mut State| s.connecting[i] = false),
                    ),
            ),
    )
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let width = cx.window_size().0;
    let body = match s.tab {
        Tab::New => crate::new_tab::view(s),
        Tab::Vaults => {
            let available = width - if s.collapsed { 0. } else { 168. };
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
        Tab::Sftp => row()
            .key("sftp")
            .grow(1.)
            .child(placeholder("Local files", &FOLDER, "File browsing preview"))
            .child(el().w(1.).fill(color(BORDER)))
            .child(placeholder("Remote files", &HOST, "No server connected")),
        Tab::Terminal(i) if s.connecting[i] => connection(s, i).key(format!("connection-{i}")),
        Tab::Terminal(i) => terminal(s, &s.sessions[i]).key(format!("terminal-{i}")),
    };
    col()
        .w_full()
        .h_full()
        .fill(color(BG))
        .child(bar(s, cx.titlebar_inset()))
        .child(body)
}
