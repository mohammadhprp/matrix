use crate::{
    app::State,
    hosts::{action, card, grid, tile},
    icons::*,
    ui::*,
};
use rune::{Align, El, Icon, ScrollSpec, TextEdit, TextStyle, col, el, row, text_input};

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    pub section: String,
    pub name: String,
    detail: String,
}

pub struct Editor {
    index: Option<usize>,
    section: &'static str,
    name: TextEdit,
    detail: TextEdit,
}

#[derive(Default)]
pub struct Library {
    forward: Option<String>,
    pub entries: Vec<Entry>,
    package: Option<&'static str>,
    pub editor: Option<Editor>,
    pub search: bool,
    pub(crate) query: TextEdit,
    pub(crate) known_hosts: crate::known_hosts::KnownHosts,
    reverse: bool,
    saved: [bool; 8],
    only_saved: bool,
}

const PACKAGES: [&str; 4] = ["Operations", "Containers", "Networking", "System"];

impl Library {
    pub fn sample() -> Self {
        let mut data = Self::default();
        for (section, name, detail) in [
            ("Keys", "Deployment", "Type ED25519"),
            ("Keys", "Build runner", "Type ED25519"),
            ("Keys", "Personal laptop", "Type ED25519"),
            ("Keys", "Staging", "Type ED25519"),
            ("Keys", "Backup", "Type ED25519"),
            ("Identities", "Work", "Auth key"),
            ("Identities", "Personal", "Auth key"),
            (
                "Port Forwarding",
                "Development proxy",
                "SOCKS on port 8080 via gateway",
            ),
            (
                "Port Forwarding",
                "Database",
                "Local:5433 → db-primary:5432",
            ),
            ("Port Forwarding", "Cache", "Local:6380 → redis-dev:6379"),
            ("Port Forwarding", "Metrics", "Local:9090 → metrics:9090"),
            (
                "Port Forwarding",
                "Staging web",
                "Local:8000 → api-staging:80",
            ),
            (
                "Port Forwarding",
                "Lab proxy",
                "SOCKS on port 8081 via lab-node",
            ),
            ("Operations", "Disk usage", "df -h"),
            ("Operations", "System uptime", "uptime"),
            ("Operations", "Current directory", "pwd"),
            ("Containers", "Running containers", "docker ps"),
            ("Containers", "List images", "docker images"),
            ("Networking", "Local interfaces", "ifconfig"),
            ("Networking", "Host name", "hostname"),
            ("System", "System version", "uname -a"),
            ("System", "Current user", "whoami"),
            ("Shell History", "Current directory", "pwd"),
            ("Shell History", "System uptime", "uptime"),
        ] {
            data.entries.push(Entry {
                section: section.into(),
                name: name.into(),
                detail: detail.into(),
            })
        }
        for n in 10..=30 {
            data.entries.push(Entry {
                section: "Known Hosts".into(),
                name: format!("192.0.2.{n}"),
                detail: "ED25519".into(),
            })
        }
        data
    }
    pub fn navigate(&mut self) {
        self.forward = None;
        self.package = None;
        self.editor = None;
        self.search = false;
        self.query = TextEdit::new("");
        self.reverse = false;
    }
    fn edit(&mut self, section: &'static str, index: Option<usize>) {
        let item = index.map(|i| &self.entries[i]);
        self.editor = Some(Editor {
            index,
            section,
            name: TextEdit::new(item.map_or("", |v| &v.name)),
            detail: TextEdit::new(item.map_or("", |v| &v.detail)),
        });
    }
    fn save(&mut self) {
        let Some(d) = &self.editor else { return };
        if d.name.text.trim().is_empty() {
            return;
        }
        let item = Entry {
            section: d.section.into(),
            name: d.name.text.trim().into(),
            detail: d.detail.text.trim().into(),
        };
        if let Some(i) = d.index {
            self.entries[i] = item
        } else {
            self.entries.push(item)
        }
        if PACKAGES.contains(&d.section) {
            self.package = Some(d.section)
        }
        self.query = TextEdit::new("");
    }
}

fn toolbar(s: &State, width: f32) -> El {
    let data = &s.library;
    let (name, section) = match s.page {
        1 => ("Key label", "Keys"),
        2 => ("New forwarding", "Port Forwarding"),
        3 => (
            "New snippet",
            data.package
                .filter(|v| PACKAGES.contains(v))
                .unwrap_or(PACKAGES[0]),
        ),
        _ => ("Add address", "Known Hosts"),
    };
    let mut bar = row()
        .h(54.)
        .px(12.)
        .items_center()
        .gap(8.)
        .fill(color(PANEL))
        .border_sides([0., 0., 1., 0.], color(SLATE));
    if data.search {
        bar = bar.child(
            text_input(&data.query, TextStyle::new(13., 400.))
                .key("library-search")
                .label("Filter items")
                .single_line()
                .align_y(Align::Center)
                .h(32.)
                .grow(1.)
                .min_w(0.)
                .px(10.)
                .fill(color(WELL))
                .color(color(WHITE))
                .placeholder("Filter items…", color(SILVER))
                .radius(8.)
                .on_edit(|s: &mut State| &mut s.library.query),
        );
    } else {
        bar = bar.child(
            action(name, &PLUS, width < 340., false)
                .on_press(move |s: &mut State| s.library.edit(section, None)),
        );
        if s.page == 3 && s.demo {
            bar = bar.child(
                action("Shell History", &HISTORY, width < 550., false)
                    .on_press(|s: &mut State| s.library.package = Some("Shell History")),
            )
        }
        bar = bar.child(space());
    }
    bar.child(
        button("Search", if data.search { &CLOSE } else { &SEARCH }).on_press(|s: &mut State| {
            s.library.search = !s.library.search;
            s.library.query = TextEdit::new("")
        }),
    )
    .child(
        button("Toggle layout", if s.list { &LIST } else { &GRID })
            .on_press(|s: &mut State| s.list = !s.list),
    )
    .child(
        button("Reverse order", &DOWN)
            .on_press(|s: &mut State| s.library.reverse = !s.library.reverse),
    )
}

fn editor(d: &Editor) -> El {
    let input = |text: &TextEdit, name: &'static str, get: fn(&mut Editor) -> &mut TextEdit| {
        col().gap(6.).child(meta(name)).child(
            text_input(text, TextStyle::new(13., 400.))
                .key(name)
                .label(name)
                .h(34.)
                .single_line()
                .align_y(Align::Center)
                .px(10.)
                .radius(8.)
                .fill(color(WELL))
                .border(1., color(BORDER))
                .color(color(WHITE))
                .on_edit(move |s: &mut State| get(s.library.editor.as_mut().unwrap())),
        )
    };
    let detail = match d.section {
        "Keys" => "Key type",
        "Identities" => "Identity label",
        "Port Forwarding" => "Route",
        "Known Hosts" => "Key type",
        _ => "Command",
    };
    col()
        .w(260.)
        .px(16.)
        .py(16.)
        .gap(16.)
        .fill(color(PANEL))
        .border_sides([0., 0., 0., 1.], color(SLATE))
        .child(
            row()
                .items_center()
                .child(title(d.section))
                .child(space())
                .child(button("Close", &CLOSE).on_press(|s: &mut State| s.library.editor = None)),
        )
        .child(input(
            &d.name,
            if d.section == "Known Hosts" {
                "Address"
            } else {
                "Name"
            },
            |d| &mut d.name,
        ))
        .child(input(&d.detail, detail, |d| &mut d.detail))
        .child(meta(match d.section {
            "Known Hosts" => "Address only · OpenSSH verifies keys",
            "Keys" | "Identities" => "Label only · Add credential in Keychain",
            _ => "Keep secrets out of these fields.",
        }))
        .children((d.section == "Port Forwarding").then(|| {
            col()
                .key("routes")
                .gap(6.)
                .child(meta("Local: L:8080:web:80"))
                .child(meta("Remote: R:8080:localhost:80"))
                .child(meta("SOCKS: D:1080"))
                .child(
                    crate::session::action("Choose host…").on_press(|s: &mut State| {
                        let raw = s
                            .library
                            .editor
                            .as_ref()
                            .unwrap()
                            .detail
                            .text
                            .trim()
                            .to_owned();
                        if crate::ssh::route(&raw).is_some() {
                            s.library.forward = Some(raw)
                        } else {
                            s.notice = "Enter a local, remote or SOCKS route".into()
                        }
                    }),
                )
        }))
        .children(PACKAGES.contains(&d.section).then(|| {
            crate::session::action("Insert into last shell…")
                .key("insert")
                .on_press(|s: &mut State| {
                    let text = s.library.editor.as_ref().unwrap().detail.text.clone();
                    if let Some(i) = s.sessions.iter().rposition(|v| {
                        matches!(
                            v.service,
                            crate::ssh::Service::Ssh | crate::ssh::Service::Local
                        ) && !v.panes.is_empty()
                    }) {
                        s.sessions[i].review(text);
                        s.switch(crate::app::Tab::Terminal(i))
                    } else {
                        s.notice = "Open a shell first".into()
                    }
                })
        }))
        .child(space())
        .child(
            primary()
                .label("Save")
                .child(label("Save").color(color(IRON)))
                .on_press(|s: &mut State| {
                    if s.library
                        .editor
                        .as_ref()
                        .is_none_or(|d| d.name.text.trim().is_empty())
                    {
                        s.notice = "Enter a name".into();
                        return;
                    }
                    let old = s.library.entries.clone();
                    s.library.save();
                    if s.persist() {
                        s.library.editor = None
                    } else {
                        s.library.entries = old
                    }
                }),
        )
}

fn logs(s: &State) -> El {
    if !s.demo {
        let mut list = col()
            .grow(1.)
            .px(24.)
            .py(20.)
            .gap(12.)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(
                row()
                    .items_center()
                    .child(title("Session events"))
                    .child(space())
                    .child(
                        crate::session::action("Clear").on_press(|s: &mut State| s.events.clear()),
                    ),
            )
            .child(meta(
                "This launch only · Terminal contents are never recorded.",
            ));
        for (i, event) in s.events.iter().enumerate().rev() {
            list = list.child(label(event).key(format!("event-{i}")))
        }
        return list;
    }
    let mut body = col()
        .min_w(0.)
        .grow(1.)
        .px(16.)
        .gap(4.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            row()
                .h(52.)
                .items_center()
                .px(16.)
                .child(
                    action("Date", &DOWN, false, false)
                        .w(126.)
                        .on_press(|s: &mut State| s.library.reverse = !s.library.reverse),
                )
                .child(label("User").w(180.))
                .child(label("Host").grow(1.))
                .child(
                    action(
                        if s.library.only_saved { "All" } else { "Saved" },
                        &BOOKMARK,
                        false,
                        false,
                    )
                    .on_press(|s: &mut State| s.library.only_saved = !s.library.only_saved),
                ),
        );
    let mut any = false;
    for j in 0..8 {
        let i = if s.library.reverse { 7 - j } else { j };
        let saved = s.library.saved[i];
        if s.library.only_saved && !saved {
            continue;
        }
        any = true;
        let h = &s.hosts[i];
        body = body.child(
            row()
                .key(format!("log-{i}"))
                .px(16.)
                .h(56.)
                .radius(8.)
                .fill(color(WELL))
                .items_center()
                .child(
                    col()
                        .w(126.)
                        .gap(3.)
                        .child(label(&format!("Dec {}, 2026", 18 - i)))
                        .child(meta("10:15 – 10:28")),
                )
                .child(
                    col()
                        .w(180.)
                        .gap(3.)
                        .child(label("alex@example.org"))
                        .child(meta("Local device")),
                )
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(3.)
                        .child(label(&h.name))
                        .child(meta(&format!("ssh, {}", h.user))),
                )
                .child(
                    button(if saved { "Unsave" } else { "Save log" }, &BOOKMARK)
                        .fill(color(if saved { 0x225838 } else { GRAPHITE }))
                        .on_press(move |s: &mut State| s.library.saved[i] = !saved),
                ),
        );
    }
    if !any {
        body = body.child(meta("No saved logs"))
    }
    body
}

pub fn view(s: &State, width: f32) -> El {
    if s.page == 1 {
        return crate::credentials::view(s, width);
    }
    if s.page == 4 && !s.demo {
        return crate::known_hosts::view(s);
    }
    if s.page == 5 {
        return logs(s);
    }
    let data = &s.library;
    if let Some(raw) = &data.forward {
        return col()
            .grow(1.)
            .child(
                crate::session::action("Back to rule")
                    .on_press(|s: &mut State| s.library.forward = None),
            )
            .child(crate::ui::destinations(
                s,
                crate::ssh::Service::Forward(raw.clone()),
            ));
    }
    let available = width - if data.editor.is_some() { 260. } else { 0. };
    let content = available - 48.;
    let cols = if s.list {
        1
    } else {
        crate::core::columns(content)
    };
    let mut body = col()
        .key("entries")
        .min_h(0.)
        .grow(1.)
        .px(24.)
        .py(20.)
        .gap(14.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let sections: &[(&str, &'static Icon)] = match s.page {
        1 => &[("Keys", &KEY), ("Identities", &VAULT)],
        2 => &[("Port Forwarding", &PORT)],
        3 => {
            if let Some(package) = data.package {
                body = body.child(
                    row()
                        .items_center()
                        .gap(12.)
                        .child(
                            action("All snippets", &FOLDER, false, false)
                                .on_press(|s: &mut State| s.library.navigate()),
                        )
                        .child(meta(package)),
                );
                &[(package, &CODE)]
            } else {
                &[("Packages", &FOLDER)]
            }
        }
        _ => &[("Known Hosts", &KNOWN)],
    };
    let query = data.query.text.trim().to_lowercase();
    for &(section, glyph) in sections {
        let mut cards = Vec::new();
        if section == "Packages" {
            for package in PACKAGES {
                let count = data.entries.iter().filter(|v| v.section == package).count();
                if !package.to_lowercase().contains(&query) {
                    continue;
                }
                cards.push(
                    card(package)
                        .key(package)
                        .child(tile(glyph, 0x214569))
                        .child(
                            col()
                                .gap(3.)
                                .child(label(package))
                                .child(meta(&format!("{count} snippets"))),
                        )
                        .on_press(move |s: &mut State| {
                            s.library.navigate();
                            s.library.package = Some(package)
                        }),
                )
            }
        } else {
            for (i, item) in data
                .entries
                .iter()
                .enumerate()
                .filter(|(_, v)| v.section == section)
            {
                if !format!("{} {}", item.name, item.detail)
                    .to_lowercase()
                    .contains(&query)
                {
                    continue;
                }
                let kind = section;
                let glyph = if s.page == 2 {
                    el().size(36., 36.)
                        .radius(10.)
                        .center()
                        .fill(color(IRON))
                        .child(title(if item.detail.starts_with("SOCKS") {
                            "D"
                        } else {
                            "L"
                        }))
                } else {
                    tile(glyph, 0x214569)
                };
                cards.push(
                    card(&item.name)
                        .key(format!("item-{i}"))
                        .child(glyph)
                        .child(
                            col()
                                .min_w(0.)
                                .grow(1.)
                                .gap(3.)
                                .child(label(&item.name))
                                .children((s.page != 4).then(|| meta(&item.detail))),
                        )
                        .on_press(move |s: &mut State| s.library.edit(kind, Some(i))),
                )
            }
        }
        if data.reverse {
            cards.reverse()
        }
        body = body
            .child(title(section))
            .child(if cards.is_empty() {
                meta("No matching items")
            } else {
                grid(cards, cols, content).key(section.to_owned())
            })
            .child(el().h(8.));
    }
    row()
        .grow(1.)
        .min_w(0.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(toolbar(s, available))
                .child(body),
        )
        .children(
            data.editor
                .as_ref()
                .map(|d| editor(d).key("library-editor")),
        )
}
