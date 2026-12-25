use crate::{
    app::{Draft, Editor, State, split_tags},
    icons::*,
    ui::*,
};
use rune::{Align, El, Icon, ScrollSpec, TextEdit, TextStyle, col, el, icon, row, text_input};

pub fn action(name: &str, glyph: &'static Icon, compact: bool, filled: bool) -> El {
    let b = if filled {
        primary()
    } else {
        row()
            .role("button")
            .focusable(true)
            .h(32.)
            .px(12.)
            .gap(8.)
            .center()
            .radius(8.)
            .fill(color(WELL))
            .border(1., color(SLATE))
            .hover_fill(color(GRAPHITE))
    };
    let ink = color(if filled { IRON } else { MIST });
    let b = b.label(name.to_owned()).child(icon(glyph, 16.).color(ink));
    if compact {
        b.px(0.).w(32.).help(name.to_owned())
    } else {
        b.child(label(name).color(ink))
    }
}

pub fn host_style(os: &str) -> (&'static Icon, u32) {
    let os = os.to_ascii_lowercase();
    if os.contains("debian") {
        (&DEBIAN, 0xb52451)
    } else if os.contains("mac") || os.contains("apple") || os.contains("darwin") {
        (&MAC, 0x434554)
    } else if os.contains("freebsd") || os.contains("bsd") {
        (&FREEBSD, 0xa31d33)
    } else if os.contains("windows") {
        (&WINDOWS, 0x2a6bb8)
    } else if os.contains("ubuntu") {
        (&UBUNTU, 0xe95420)
    } else {
        (&HOST, 0x214569)
    }
}

pub fn os_label(os: &str) -> &'static str {
    let os = os.to_ascii_lowercase();
    if os.contains("debian") {
        "Debian"
    } else if os.contains("mac") || os.contains("apple") || os.contains("darwin") {
        "macOS"
    } else if os.contains("freebsd") || os.contains("bsd") {
        "FreeBSD"
    } else if os.contains("windows") {
        "Windows"
    } else if os.contains("ubuntu") {
        "Ubuntu"
    } else {
        "Generic"
    }
}

fn search_box(s: &State) -> El {
    row()
        .key("hosts-search")
        .h(34.)
        .min_w(0.)
        .grow(1.)
        .px(10.)
        .items_center()
        .gap(8.)
        .fill(color(BG))
        .radius(8.)
        .border(1., color(SLATE))
        .child(icon(&SEARCH, 16.).color(color(SILVER)))
        .child(
            text_input(&s.query, TextStyle::new(13., 400.))
                .key("search")
                .label("Search hosts")
                .single_line()
                .align_y(Align::Center)
                .h(30.)
                .min_w(0.)
                .grow(1.)
                .color(color(WHITE))
                .placeholder("Search or ssh user@host…", color(SILVER))
                .on_edit(|s: &mut State| &mut s.query),
        )
        .children((!s.query.text.is_empty()).then(|| {
            button("Clear search", &CLOSE)
                .size(22., 22.)
                .on_press(|s: &mut State| s.query = TextEdit::new(""))
        }))
        .child(
            row()
                .h(24.)
                .px(8.)
                .radius(6.)
                .center()
                .role("button")
                .focusable(true)
                .label("Connect")
                .fill(color(if s.query.text.trim().is_empty() {
                    BG
                } else {
                    GRAPHITE
                }))
                .hover_fill(color(GRAPHITE))
                .child(meta("↵").color(color(if s.query.text.trim().is_empty() {
                    SMOKE
                } else {
                    WHITE
                })))
                .on_press(State::quick),
        )
}

fn toolbar(s: &State, width: f32, inline_search: bool) -> El {
    let compact = width < 512.;
    let controls = row()
        .items_center()
        .gap(6.)
        .child(
            action("New Host", &PLUS, compact, true)
                .key("new-host")
                .on_press(|s: &mut State| s.edit(Editor::Host(None))),
        )
        .child(
            action("New Group", &FOLDER, compact, false)
                .key("new-group")
                .on_press(|s: &mut State| s.edit(Editor::Group)),
        )
        .child(
            action("Terminal", &TERMINAL, compact, false)
                .key("local-terminal")
                .on_press(State::local),
        )
        .child(
            action("Import", &DOWNLOAD, compact, false)
                .help("Import SSH config aliases")
                .key("import-ssh")
                .on_press(State::import_ssh_aliases),
        );
    let view = row()
        .key("view-mode")
        .px(2.)
        .py(2.)
        .radius(8.)
        .fill(color(BG))
        .border(1., color(SLATE))
        .child(
            button("Grid view", &GRID)
                .fill(color(if s.list { BG } else { GRAPHITE }))
                .on_press(|s: &mut State| s.list = false),
        )
        .child(
            button("List view", &LIST)
                .fill(color(if s.list { GRAPHITE } else { BG }))
                .on_press(|s: &mut State| s.list = true),
        );
    let main = row()
        .items_center()
        .gap(10.)
        .child(controls)
        .child(if inline_search {
            search_box(s)
        } else {
            space()
        })
        .child(view);
    if inline_search {
        main
    } else {
        col().gap(10.).child(search_box(s)).child(main)
    }
}

pub fn grid(items: Vec<El>, columns: usize, width: f32) -> El {
    let gap = 12.;
    let cell = (width - gap * (columns - 1) as f32) / columns as f32;
    let mut grid = col().gap(gap);
    let mut line = row().key("row-0").gap(gap);
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 && i % columns == 0 {
            grid = grid.child(line);
            line = row().key(format!("row-{i}")).gap(gap);
        }
        line = line.child(item.w(cell));
    }
    grid.child(line)
}

pub fn tile(glyph: &'static Icon, tint: u32) -> El {
    el().size(36., 36.)
        .center()
        .radius(10.)
        .fill(color(tint))
        .child(icon(glyph, 20.).color(color(WHITE)))
}

pub fn card(name: &str) -> El {
    row()
        .items_center()
        .gap(12.)
        .px(12.)
        .h(60.)
        .radius(11.)
        .fill(color(WELL))
        .border(1., color(WELL))
        .hover_border(color(BORDER))
        .hover_fill(color(GRAPHITE))
        .role("button")
        .label(name.to_owned())
        .focusable(true)
}

pub fn host_subtitle(host: &crate::app::Host) -> String {
    let mut parts = vec!["ssh".to_string()];
    if !host.user.trim().is_empty() {
        parts.push(host.user.trim().to_string())
    }
    for tag in split_tags(&host.tags) {
        parts.push(tag)
    }
    parts.join(", ")
}

fn host_card(s: &State, i: usize, width: f32) -> El {
    let host = &s.hosts[i];
    let (glyph, tint) = host_style(&host.os);
    let active = s
        .sessions
        .iter()
        .any(|v| v.host == Some(host.id) && v.connected());
    let connecting = s
        .sessions
        .iter()
        .any(|v| v.host == Some(host.id) && v.phase == crate::session::Phase::Connecting);
    let detail = host_subtitle(host);
    let endpoint = crate::ssh::Destination::from_host(host).label();
    let selected = matches!(s.draft.as_ref().map(|d| &d.editor),
        Some(Editor::Host(Some(index))) if *index == i);
    let mut item = card(&host.name)
        .key(format!("host-{}", host.id))
        .help(endpoint.clone())
        .hover_group_focus()
        .border(1., color(if selected { LIVE } else { WELL }))
        .child(tile(glyph, tint).help(os_label(&host.os)))
        .child(
            col()
                .min_w(0.)
                .grow(1.)
                .gap(4.)
                .child(
                    row()
                        .items_center()
                        .gap(6.)
                        .min_w(0.)
                        .child(
                            label(&host.name)
                                .font(TextStyle::new(14., 500.))
                                .min_w(0.)
                                .shrink(),
                        )
                        .children(
                            active.then(|| status_dot(LIVE).help("Authenticated SSH session")),
                        )
                        .children(
                            (!active && connecting)
                                .then(|| status_dot(CAUTION).help("Authenticating")),
                        ),
                )
                .child(meta(&detail).min_w(0.)),
        );
    if s.list && width > 560. {
        item = item
            .child(
                meta(&endpoint)
                    .font(TextStyle::new(12., 400.).mono())
                    .w(184.)
                    .shrink(),
            )
            .child(
                button("Open SFTP", &FOLDER)
                    .key("host-sftp")
                    .on_press(move |s: &mut State| {
                        s.sftp_connect_host(i);
                        s.new_tab = false;
                        s.switch(crate::app::Tab::Sftp);
                    }),
            );
    }
    item.child(
        button("Edit host", &EDIT)
            .key("host-edit")
            .on_press(move |s: &mut State| s.edit(Editor::Host(Some(i)))),
    )
    .on_press(move |s: &mut State| s.open_host(i, crate::ssh::Service::Ssh))
}

fn results(s: &State, width: f32) -> El {
    let columns = if s.list {
        1
    } else {
        crate::core::columns(width)
    };
    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .gap(12.)
        .key("hosts")
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if s.group.is_none() {
        let groups: Vec<_> = s
            .groups
            .iter()
            .enumerate()
            .filter(|(_, name)| {
                name.to_lowercase()
                    .contains(&s.query.text.trim().to_lowercase())
            })
            .map(|(i, name)| {
                let count = s.index.counts[i];
                card(name)
                    .key(format!("group-{i}"))
                    .h(56.)
                    .child(tile(&GRID, 0x214569))
                    .child(
                        col()
                            .min_w(0.)
                            .grow(1.)
                            .gap(3.)
                            .child(label(name).font(TextStyle::new(14., 500.)))
                            .child(meta(&format!(
                                "{count} {}",
                                if count == 1 { "Host" } else { "Hosts" }
                            ))),
                    )
                    .on_press(move |s: &mut State| {
                        s.group = Some(i);
                        s.query = TextEdit::new("")
                    })
            })
            .collect();
        if !groups.is_empty() {
            body = body
                .child(
                    row()
                        .key("groups-heading")
                        .items_center()
                        .gap(8.)
                        .child(label("Groups").font(TextStyle::new(15., 600.)))
                        .child(meta(&format!("{}", groups.len()))),
                )
                .child(
                    grid(
                        groups,
                        if !s.list && columns == 1 && width >= 440. {
                            2
                        } else {
                            columns
                        },
                        width,
                    )
                    .key("group-grid"),
                )
                .child(el().key("group-space").h(6.));
        }
    }
    let cards: Vec<_> = s
        .index
        .find(&s.query.text, s.group)
        .into_iter()
        .map(|i| host_card(s, i, width))
        .collect();
    let heading = s.group.map_or("Hosts", |i| s.groups[i].as_str());
    body = body.child(
        row()
            .key("hosts-heading")
            .items_center()
            .gap(8.)
            .children(s.group.map(|_| {
                button("Show all hosts", &CHEVRON_LEFT).on_press(|s: &mut State| s.group = None)
            }))
            .child(label(heading).font(TextStyle::new(15., 600.)))
            .child(meta(&format!("{}", cards.len()))),
    );
    if cards.is_empty() {
        let initial = s.hosts.is_empty() && s.query.text.trim().is_empty();
        let empty = col()
            .key("host-empty")
            .grow(1.)
            .min_h(120.)
            .center()
            .gap(10.)
            .child(
                el().size(48., 48.)
                    .radius(12.)
                    .fill(color(WELL))
                    .center()
                    .child(icon(&HOST, 24.).color(color(SILVER))),
            )
            .child(title(if initial {
                "Add your first host"
            } else {
                "No matching hosts"
            }))
            .child(meta(if initial {
                "Connect to a server or import your OpenSSH aliases."
            } else {
                "Try another name, address or tag."
            }));
        body.child(if initial {
            empty.child(
                row()
                    .gap(8.)
                    .items_center()
                    .child(
                        action("New Host", &PLUS, false, true)
                            .on_press(|s: &mut State| s.edit(Editor::Host(None))),
                    )
                    .child(
                        action("Import SSH config", &DOWNLOAD, false, false)
                            .on_press(State::import_ssh_aliases),
                    ),
            )
        } else {
            empty.child(
                action("Clear search", &CLOSE, false, false).on_press(|s: &mut State| {
                    s.query = TextEdit::new("");
                    s.group = None;
                }),
            )
        })
    } else {
        body.child(grid(cards, columns, width).key("host-grid"))
    }
}

fn field(name: &'static str, get: fn(&mut Draft) -> &mut TextEdit, value: &TextEdit) -> El {
    col().gap(8.).child(meta(name)).child(
        text_input(value, TextStyle::new(13., 400.))
            .key(name)
            .label(name)
            .single_line()
            .align_y(Align::Center)
            .h(36.)
            .px(12.)
            .radius(8.)
            .border(1., color(BORDER))
            .fill(color(BG))
            .color(color(WHITE))
            .on_edit(move |s: &mut State| get(s.draft.as_mut().unwrap())),
    )
}

fn dropdown_trigger(d: &Draft, key: &'static str, value: String, open: bool) -> El {
    row()
        .key(format!("{key}-row"))
        .role("button")
        .focusable(true)
        .label(format!("{key} {value}"))
        .h(36.)
        .items_center()
        .gap(8.)
        .px(10.)
        .radius(8.)
        .fill(color(WELL))
        .border(1., color(if open { SLATE } else { BORDER }))
        .hover_fill(color(GRAPHITE))
        .children((key == "os").then(|| {
            let (glyph, tint) = host_style(&d.os);
            el().size(20., 20.)
                .center()
                .radius(5.)
                .fill(color(tint))
                .child(icon(glyph, 13.).color(color(WHITE)))
        }))
        .children((key == "group").then(|| icon(&GRID, 14.).color(color(SILVER))))
        .child(label(&value).grow(1.).min_w(0.))
        .child(icon(if open { &UP } else { &DOWN }, 14.).color(color(SILVER)))
        .on_press(move |s: &mut State| {
            if let Some(d) = &mut s.draft {
                match key {
                    "group" => {
                        d.group_open = !d.group_open;
                        d.os_open = false;
                        d.picking = None;
                    }
                    "os" => {
                        d.os_open = !d.os_open;
                        d.group_open = false;
                        d.picking = None;
                    }
                    _ => {}
                }
            }
        })
}

fn group_menu(s: &State, d: &Draft) -> El {
    let mut menu = col()
        .key("group-menu")
        .gap(2.)
        .px(4.)
        .py(4.)
        .radius(8.)
        .fill(color(PANEL))
        .border(1., color(BORDER));
    let mut options: Vec<(Option<usize>, &str)> = vec![(None, "No group")];
    for (i, name) in s.groups.iter().enumerate() {
        options.push((Some(i), name.as_str()))
    }
    for (index, name) in options {
        let selected = d.group == index;
        menu = menu.child(
            row()
                .key(format!("group-{index:?}"))
                .role("button")
                .label(name.to_owned())
                .focusable(true)
                .h(30.)
                .items_center()
                .gap(8.)
                .px(8.)
                .radius(6.)
                .fill(color(if selected { GRAPHITE } else { PANEL }))
                .hover_fill(color(GRAPHITE))
                .child(icon(&GRID, 13.).color(color(SILVER)))
                .child(label(name).grow(1.).min_w(0.))
                .children(selected.then(|| icon(&CHECK, 13.).color(color(0x4ade80))))
                .on_press(move |s: &mut State| {
                    if let Some(d) = &mut s.draft {
                        d.group = index;
                        d.group_open = false;
                    }
                }),
        )
    }
    menu
}

fn os_menu(s: &State, d: &Draft) -> El {
    let _ = s;
    let mut menu = col()
        .key("os-menu")
        .gap(2.)
        .px(4.)
        .py(4.)
        .radius(8.)
        .fill(color(PANEL))
        .border(1., color(BORDER));
    for name in ["Ubuntu", "Debian", "macOS", "FreeBSD", "Windows", "Generic"] {
        let selected = os_label(&d.os) == name;
        menu = menu.child(
            row()
                .key(format!("os-{name}"))
                .role("button")
                .label(name.to_owned())
                .focusable(true)
                .h(30.)
                .items_center()
                .gap(8.)
                .px(8.)
                .radius(6.)
                .fill(color(if selected { GRAPHITE } else { PANEL }))
                .hover_fill(color(GRAPHITE))
                .child({
                    let (glyph, tint) = host_style(name);
                    el().size(18., 18.)
                        .center()
                        .radius(4.)
                        .fill(color(tint))
                        .child(icon(glyph, 12.).color(color(WHITE)))
                })
                .child(label(name).grow(1.).min_w(0.))
                .children(selected.then(|| icon(&CHECK, 13.).color(color(0x4ade80))))
                .on_press(move |s: &mut State| {
                    if let Some(d) = &mut s.draft {
                        d.os = name.into();
                        d.os_touched = true;
                        d.detected = false;
                        d.os_open = false;
                    }
                }),
        )
    }
    menu
}

fn tags_editor(d: &Draft) -> El {
    let mut chips = row().gap(6.).items_center();
    for (i, tag) in d.tags.iter().enumerate() {
        let value = tag.clone();
        chips = chips.child(
            row()
                .key(format!("tag-{i}-{}", tag))
                .h(24.)
                .px(8.)
                .gap(4.)
                .center()
                .radius(6.)
                .fill(color(GRAPHITE))
                .child(label(tag))
                .child(
                    el().size(15., 15.)
                        .center()
                        .radius(4.)
                        .role("button")
                        .label(format!("Remove tag {tag}"))
                        .focusable(true)
                        .hover_fill(color(SLATE))
                        .child(icon(&CLOSE, 10.).color(color(SILVER)))
                        .on_press(move |s: &mut State| {
                            if let Some(d) = &mut s.draft {
                                d.tags.retain(|v| v != &value)
                            }
                        }),
                ),
        );
    }
    if d.tags.is_empty() {
        chips = chips.child(meta("No tags"));
    }
    col().gap(6.).child(meta("Tags")).child(
        col()
            .key("tags-box")
            .gap(8.)
            .px(8.)
            .py(8.)
            .radius(8.)
            .border(1., color(BORDER))
            .fill(color(WELL))
            .child(chips)
            .child(
                row()
                    .items_center()
                    .gap(6.)
                    .child(
                        text_input(&d.tag_input, TextStyle::new(12., 400.))
                            .key("tag-input")
                            .label("Add tag")
                            .single_line()
                            .align_y(Align::Center)
                            .h(26.)
                            .grow(1.)
                            .min_w(0.)
                            .color(color(WHITE))
                            .placeholder("Add tag…", color(SILVER))
                            .on_edit(|s: &mut State| {
                                if s.draft
                                    .as_ref()
                                    .is_some_and(|d| d.tag_input.text.contains([',', ';']))
                                    && let Some(d) = &mut s.draft
                                {
                                    d.commit_tag()
                                }
                                &mut s.draft.as_mut().unwrap().tag_input
                            }),
                    )
                    .child(
                        el().size(24., 24.)
                            .center()
                            .radius(6.)
                            .role("button")
                            .label("Add tag")
                            .focusable(true)
                            .hover_fill(color(GRAPHITE))
                            .child(icon(&PLUS, 13.).color(color(SILVER)))
                            .on_press(|s: &mut State| {
                                if let Some(d) = &mut s.draft {
                                    d.commit_tag()
                                }
                            }),
                    ),
            ),
    )
}

fn drawer(s: &State, d: &Draft) -> El {
    let heading = match d.editor {
        Editor::Group => "New Group",
        Editor::Host(None) => "New Host",
        Editor::Host(Some(_)) => "Host Details",
    };
    let mut panel = col()
        .w(348.)
        .h_full()
        .px(16.)
        .py(16.)
        .gap(14.)
        .fill(color(PANEL))
        .border_sides([0., 0., 0., 1.], color(BORDER))
        .child(
            row()
                .items_center()
                .child(label(heading).font(TextStyle::new(16., 600.)))
                .child(space())
                .child(button("Close details", &CLOSE).on_press(|s: &mut State| s.draft = None)),
        );
    let section = || col().px(12.).py(12.).gap(10.).radius(12.).fill(color(WELL));
    let mut fields = col()
        .key("details-fields")
        .grow(1.)
        .min_h(0.)
        .gap(12.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let name = field("Name", |d| &mut d.name, &d.name);
    if matches!(d.editor, Editor::Host(_)) {
        let group_name = d.group.map_or("No group", |i| s.groups[i].as_str());
        let os = os_label(&d.os);
        fields = fields
            .child(
                row()
                    .items_center()
                    .gap(8.)
                    .child(icon(&VAULT, 14.).color(color(SILVER)))
                    .child(meta("Local Vault"))
                    .child(space())
                    .child(badge(if s.demo { "Preview" } else { "On this Mac" })),
            )
            .child(
                section()
                    .child(title("Connection"))
                    .child(field("Address", |d| &mut d.address, &d.address))
                    .child(
                        row()
                            .items_center()
                            .gap(10.)
                            .child(col().grow(1.).min_w(0.).child(field(
                                "Username",
                                |d| &mut d.user,
                                &d.user,
                            )))
                            .child(
                                col().w(84.).gap(8.).child(meta("SSH port")).child(
                                    text_input(&d.port, TextStyle::new(13., 400.))
                                        .key("Port")
                                        .label("SSH port")
                                        .single_line()
                                        .align_y(Align::Center)
                                        .h(36.)
                                        .px(10.)
                                        .radius(8.)
                                        .border(1., color(BORDER))
                                        .fill(color(BG))
                                        .color(color(WHITE))
                                        .placeholder("22", color(SILVER))
                                        .on_edit(|s: &mut State| {
                                            &mut s.draft.as_mut().unwrap().port
                                        }),
                                ),
                            ),
                    )
                    .child(meta("Blank username or port inherits your SSH config."))
                    .children(
                        (!d.port.text.is_empty() && !matches!(d.port.text.parse::<u16>(), Ok(1..)))
                            .then(|| meta("Enter a port from 1 to 65535.").color(color(ERROR))),
                    )
                    .child(crate::credentials::picker(s, d)),
            )
            .child(
                section()
                    .child(title("Organization"))
                    .child(name)
                    .child(meta("Optional name · defaults to the address."))
                    .child(
                        col()
                            .gap(6.)
                            .child(meta("Group"))
                            .child(dropdown_trigger(
                                d,
                                "group",
                                group_name.into(),
                                d.group_open,
                            ))
                            .children(d.group_open.then(|| group_menu(s, d))),
                    )
                    .child(
                        col()
                            .gap(6.)
                            .child(meta("Operating system"))
                            .child(dropdown_trigger(d, "os", os.into(), d.os_open))
                            .children(d.os_open.then(|| os_menu(s, d)))
                            .child(meta(if d.os_touched {
                                "Manual selection"
                            } else if d.detected {
                                "Auto-detected"
                            } else {
                                "Detected after first connection"
                            })),
                    )
                    .child(tags_editor(d)),
            );
    } else {
        fields = fields.child(name)
    }
    panel = panel.child(fields);
    if d.deleting {
        return panel.child(
            col()
                .key("confirm-remove-host")
                .gap(8.)
                .px(10.)
                .py(10.)
                .radius(8.)
                .fill(color(WELL))
                .child(label("Remove this saved host?").color(color(ERROR)))
                .child(meta("Your reusable credentials will be kept."))
                .child(
                    row()
                        .gap(8.)
                        .child(
                            action("Cancel", &CLOSE, false, false).on_press(|s: &mut State| {
                                s.draft.as_mut().unwrap().deleting = false
                            }),
                        )
                        .child(
                            action("Remove", &TRASH, false, false)
                                .on_press(State::remove_saved_host),
                        ),
                ),
        );
    }
    panel.child(
        row()
            .gap(8.)
            .children(matches!(d.editor, Editor::Host(Some(_))).then(|| {
                button("Remove saved host", &TRASH)
                    .key("remove-host")
                    .on_press(State::remove_saved_host)
            }))
            .child(
                primary()
                    .grow(1.)
                    .label("Save")
                    .child(label("Save").color(color(IRON)))
                    .on_press(State::save),
            )
            .children(matches!(d.editor, Editor::Host(_)).then(|| {
                action("Connect", &TERMINAL, false, false).on_press(|s: &mut State| {
                    let index = match s.draft.as_ref().unwrap().editor {
                        Editor::Host(Some(i)) => i,
                        _ => s.hosts.len(),
                    };
                    s.save();
                    if s.draft.is_none() {
                        s.open_host(index, crate::ssh::Service::Ssh)
                    }
                })
            })),
    )
}

const DRAWER_WIDTH: f32 = 348.;
const DASHBOARD_MARGIN: f32 = 20.;
fn drawer_only(available: f32, editing: bool) -> bool {
    editing && available < 710.
}
pub fn dashboard(s: &State, available: f32) -> El {
    let editing = s.draft.is_some() || s.secret_editor.is_some();
    // With a narrow window, use the full content area for the editor rather
    // than squeezing the host grid and credential controls into unusable widths.
    if drawer_only(available, editing) {
        let editor = if let Some(d) = &s.secret_editor {
            crate::credentials::editor(d).key("credential-editor-drawer")
        } else if let Some(d) = &s.draft {
            drawer(s, d).key("host-editor-drawer")
        } else {
            unreachable!()
        };
        return row()
            .grow(1.)
            .min_w(0.)
            .fill(color(PANEL))
            .child(editor.w(available).grow(1.));
    }
    let content = (available - if editing { DRAWER_WIDTH } else { 0. }).max(0.);
    let width = (content - DASHBOARD_MARGIN * 2.).max(1.);
    row()
        .grow(1.)
        .min_w(0.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(
                    col()
                        .px(DASHBOARD_MARGIN)
                        .py(12.)
                        .fill(color(BG))
                        .child(toolbar(s, width, width >= 760.)),
                )
                .child(
                    col()
                        .grow(1.)
                        .min_h(0.)
                        .px(DASHBOARD_MARGIN)
                        .py(10.)
                        .child(results(s, width)),
                ),
        )
        .children(s.secret_editor.as_ref().map(crate::credentials::editor))
        .children(
            s.draft
                .as_ref()
                .filter(|_| s.secret_editor.is_none())
                .map(|d| {
                    drawer(s, d).key(if matches!(d.editor, Editor::Group) {
                        "group-drawer"
                    } else {
                        "host-drawer"
                    })
                }),
        )
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn narrow_editors_get_the_entire_content_area() {
        assert!(drawer_only(592., true));
        assert!(!drawer_only(592., false));
        assert!(!drawer_only(972., true));
    }
}
