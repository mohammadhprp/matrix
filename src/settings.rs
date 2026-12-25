use crate::{app::State, icons::*, ui::*};
use rune::{App, Cx, El, Key, MenuItem, SharedWindowSpec, WindowOptions, col, el, icon, row};

pub fn install(mut app: App<State>) -> App<State> {
    let window = app.shared_window(
        SharedWindowSpec::new("preferences", "Settings", (760., 500.), view)
            .options(WindowOptions::default().visible(false).resizable(false))
            .keep_running()
            .on_key(|s, event, tx| match event.key {
                Key::Escape | Key::Command('w') => {
                    s.passphrase = rune::SecretInput::empty();
                    tx.close_window();
                    true
                }
                Key::Command('q') => {
                    tx.quit();
                    true
                }
                _ => false,
            }),
    );
    app.handle().update(move |s, _| s.settings = Some(window));
    app.menu_item(MenuItem::about("About matrix", |s: &mut State, _| open(s, 6)).id("about"))
        .menu_item(
            MenuItem::new("Settings…", |s: &mut State, _| open(s, 0))
                .id("preferences")
                .key_equivalent("cmd+,".parse().unwrap()),
        )
}

pub fn open(s: &mut State, page: usize) {
    s.preferences = page;
    if let Some(window) = &s.settings {
        window.open();
        window.focus()
    }
}

fn line(name: &str, value: &str) -> El {
    row()
        .h(42.)
        .items_center()
        .px(12.)
        .radius(8.)
        .child(label(name))
        .child(space())
        .child(meta(value))
}
fn view(s: &State, _: &mut Cx<State>) -> El {
    let sections = [
        ("General", &SETTINGS),
        ("Vault", &VAULT),
        ("Terminal", &TERMINAL),
        ("SFTP", &FOLDER),
        ("Logs", &HISTORY),
        ("Shortcuts", &CODE),
        ("About", &HOST),
    ];
    let mut nav = col()
        .w(180.)
        .h_full()
        .px(10.)
        .py(12.)
        .gap(4.)
        .fill(color(PANEL));
    for (i, (name, glyph)) in sections.iter().copied().enumerate() {
        nav = nav.child(
            row()
                .h(36.)
                .items_center()
                .px(12.)
                .gap(10.)
                .radius(8.)
                .fill(color(if s.preferences == i { GRAPHITE } else { PANEL }))
                .hover_fill(color(GRAPHITE))
                .role("button")
                .label(name)
                .focusable(true)
                .child(icon(glyph, 16.).color(color(SILVER)))
                .child(label(name))
                .on_press(move |s: &mut State| s.preferences = i),
        )
    }
    let toggle = |name: &str, value: &str| {
        line(name, value)
            .role("button")
            .label(name.to_owned())
            .focusable(true)
            .hover_fill(color(GRAPHITE))
    };
    let card = col()
        .key(format!("settings-{}", s.preferences))
        .px(12.)
        .py(12.)
        .radius(14.)
        .border(1., color(SLATE))
        .fill(color(PANEL));
    let card = match s.preferences {
        0 => card
            .child(
                toggle("Host layout", if s.list { "List" } else { "Grid" })
                    .on_press(|s: &mut State| s.list = !s.list),
            )
            .child(
                toggle("Sidebar", if s.collapsed { "Hidden" } else { "Visible" })
                    .on_press(|s: &mut State| s.collapsed = !s.collapsed),
            )
            .child(line("Theme", "Dark"))
            .child(line("Preferences", "This session only")),
        1 => card
            .gap(8.)
            .child(line(
                "Local Vault",
                if s.db.as_ref().is_some_and(|db| db.protected()) {
                    "SQLite · Encrypted"
                } else if s.db.is_some() {
                    "SQLite · Unencrypted"
                } else {
                    "In memory"
                },
            ))
            .child(line("iCloud Drive", "Manual encrypted snapshots"))
            .child(
                toggle(
                    "Sync keys and identities",
                    if s.sync_credentials {
                        "On · encrypted"
                    } else {
                        "Local Keychain only"
                    },
                )
                .on_press(|s: &mut State| {
                    s.sync_credentials = !s.sync_credentials;
                    s.persist();
                }),
            )
            .child(
                rune::secret_input(&s.passphrase, rune::TextStyle::new(13., 400.))
                    .key("passphrase")
                    .label("Snapshot passphrase")
                    .h(36.)
                    .px(10.)
                    .radius(8.)
                    .fill(color(WELL))
                    .color(color(WHITE))
                    .placeholder(
                        "Vault or snapshot passphrase · 12+ characters",
                        color(SILVER),
                    )
                    .on_secret_edit(|s: &mut State| &mut s.passphrase),
            )
            .child(
                toggle(
                    if s.locked() {
                        "Unlock vault"
                    } else if s.db.as_ref().is_some_and(|d| d.protected()) {
                        "Lock vault and close sessions"
                    } else {
                        "Encrypt vault with passphrase"
                    },
                    "→",
                )
                .on_press(State::vault_action),
            )
            .child(
                toggle("Save snapshot to iCloud Drive", "↑")
                    .on_press(|s: &mut State| crate::sync::run(s, true)),
            )
            .child(
                toggle("Sync additions from latest snapshot", "↓")
                    .on_press(|s: &mut State| crate::sync::run(s, false)),
            )
            .child(meta("Keep your passphrase safe. It cannot be recovered."))
            .child(meta(&s.notice)),
        2 => card
            .child(line("Font", "OpenMono"))
            .child(
                row()
                    .h(42.)
                    .px(12.)
                    .items_center()
                    .gap(8.)
                    .child(label("Font size"))
                    .child(space())
                    .child(
                        button("Decrease", &MINUS)
                            .on_press(|s: &mut State| s.font_size = (s.font_size - 1).max(10)),
                    )
                    .child(label(&s.font_size.to_string()))
                    .child(
                        button("Increase", &PLUS)
                            .on_press(|s: &mut State| s.font_size = (s.font_size + 1).min(24)),
                    ),
            )
            .child(line("Cursor", "Block")),
        3 => card
            .child(line("Client", "OpenSSH SFTP"))
            .child(line("File transfers", "Interactive · put / get")),
        4 => card
            .child(line("Session history", "In memory only"))
            .child(line("Recording", "Off")),
        5 => card
            .child(line("Settings", "⌘,"))
            .child(line("Find", "⌘F"))
            .child(line("New host", "⌘N"))
            .child(line("Toggle sidebar", "⌘B"))
            .child(line("New tab", "⌘T / ⌘K"))
            .child(line("Close", "⌘W")),
        _ => card
            .child(
                row()
                    .gap(12.)
                    .items_center()
                    .child(el().size(64., 64.).pixels(&s.logo))
                    .child(title("matrix")),
            )
            .child(line("Version", env!("CARGO_PKG_VERSION")))
            .child(line("License", "MIT"))
            .child(line("Build", "Experimental")),
    };
    row().w_full().h_full().fill(color(BG)).child(nav).child(
        col()
            .grow(1.)
            .px(32.)
            .py(32.)
            .gap(20.)
            .child(title(sections[s.preferences].0))
            .child(card),
    )
}
