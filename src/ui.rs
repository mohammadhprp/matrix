use crate::{
    app::{State, Tab},
    hosts,
    icons::*,
};
use rune::{Color, Cx, El, Icon, TextStyle, col, el, icon, row, text};

pub fn color(hex: u32) -> Color {
    Color::srgb(hex)
}
pub const BG: u32 = 0x141414;
pub const PANEL: u32 = 0x1f1f1f;
pub const HOVER: u32 = 0x292929;
pub const BORDER: u32 = 0x343434;
pub const SILVER: u32 = 0xaeaeae;
pub const WHITE: u32 = 0xeeeeee;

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
        .radius(6.)
        .hover_fill(color(BORDER))
        .child(icon(glyph, 16.).color(color(SILVER)))
}
pub fn dot(active: bool) -> El {
    el().size(7., 7.)
        .radius(4.)
        .fill(color(if active { 0x4ade80 } else { 0x4b4b4b }))
}

const NAV: [(&str, &Icon); 8] = [
    ("Hosts", &HOST),
    ("Keychain", &KEY),
    ("Port Forwarding", &PORT),
    ("Snippets", &CODE),
    ("Known Hosts", &KNOWN),
    ("Connection History", &HISTORY),
    ("Settings", &SETTINGS),
    ("Lock Vault", &LOCK),
];

fn sidebar(s: &State) -> El {
    let mut panel = col()
        .w(200.)
        .h_full()
        .fill(color(PANEL))
        .px(10.)
        .py(10.)
        .gap(3.)
        .border_sides([0., 1., 0., 0.], color(BORDER))
        .child(
            row()
                .h(54.)
                .items_center()
                .gap(10.)
                .px(8.)
                .child(el().size(34., 34.).pixels(&s.logo))
                .child(
                    col()
                        .gap(2.)
                        .child(title("Matrix"))
                        .child(meta("Local Vault")),
                ),
        )
        .child(el().h(8.));
    for (i, (name, glyph)) in NAV.into_iter().enumerate() {
        if i == 6 {
            panel = panel.child(space())
        }
        let selected = i == s.page;
        panel = panel.child(
            row()
                .h(34.)
                .items_center()
                .gap(10.)
                .px(10.)
                .radius(7.)
                .role("button")
                .label(name)
                .focusable(true)
                .fill(color(if selected { BORDER } else { PANEL }))
                .hover_fill(color(if selected { BORDER } else { HOVER }))
                .child(icon(glyph, 16.).color(color(if selected { WHITE } else { SILVER })))
                .child(label(name))
                .on_press(move |s: &mut State| {
                    s.page = i;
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
        .px(10.)
        .radius(7.)
        .fill(color(if active { BORDER } else { PANEL }))
        .hover_fill(color(BORDER))
        .role("button")
        .label(name.to_owned())
        .focusable(true)
        .child(if matches!(kind, Tab::Terminal(_)) {
            dot(true)
        } else {
            icon(glyph, 15.).color(color(SILVER))
        })
        .child(
            label(name)
                .max_w(130.)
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
        .child(tab(s, Tab::Vaults, "Vaults", &VAULT))
        .child(tab(s, Tab::Sftp, "SFTP", &FOLDER));
    for (i, name) in s.sessions.iter().enumerate() {
        tabs = tabs.child(tab(s, Tab::Terminal(i), name, &TERMINAL));
    }
    row()
        .h(46.)
        .pl(inset + 10.)
        .pr(14.)
        .gap(8.)
        .items_center()
        .fill(color(PANEL))
        .border_sides([0., 0., 1., 0.], color(BORDER))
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
            button("New terminal tab", &PLUS).on_press(|s: &mut State| s.terminal("Local".into())),
        )
        .child(space().h_full().min_w(20.).window_drag())
        .child(meta("Layout preview"))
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
            .fill(color(0x0a0a0a))
            .child(meta("Terminal preview · No shell connected"))
            .child(
                row()
                    .items_center()
                    .gap(8.)
                    .child(label(&format!("{name} ~ %")).font(TextStyle::new(14., 400.).mono()))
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

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let width = cx.window_size().0;
    let body = match s.tab {
        Tab::Vaults => {
            let available = width - if s.collapsed { 0. } else { 200. };
            let (name, glyph) = NAV[s.page];
            row()
                .key("vaults")
                .grow(1.)
                .min_h(0.)
                .children((!s.collapsed).then(|| sidebar(s).key("sidebar")))
                .child(if s.page == 0 {
                    hosts::dashboard(s, available).key("dashboard")
                } else {
                    placeholder(
                        name,
                        glyph,
                        if s.page == 7 {
                            "No vault to lock in this preview."
                        } else {
                            "Coming in a future release."
                        },
                    )
                })
        }
        Tab::Sftp => row()
            .key("sftp")
            .grow(1.)
            .child(placeholder("Local files", &FOLDER, "File browsing preview"))
            .child(el().w(1.).fill(color(BORDER)))
            .child(placeholder("Remote files", &HOST, "No server connected")),
        Tab::Terminal(i) => terminal(s, &s.sessions[i]).key(format!("terminal-{i}")),
    };
    col()
        .w_full()
        .h_full()
        .fill(color(BG))
        .child(bar(s, cx.titlebar_inset()))
        .child(body)
}
