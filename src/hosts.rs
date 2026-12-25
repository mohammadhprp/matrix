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
    } else if os.contains("generic") {
        (&HOST, 0x214569)
    } else {
        (&UBUNTU, 0xe95420)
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
    } else if os.contains("generic") {
        "Generic"
    } else {
        "Ubuntu"
    }
}

fn toolbar(s: &State, width: f32) -> El {
    let compact = width < 512.;
    row()
        .items_center()
        .gap(8.)
        .child(
            action("New Host", &PLUS, compact, true)
                .on_press(|s: &mut State| s.edit(Editor::Host(None))),
        )
        .child(
            action("New Group", &FOLDER, compact, false)
                .on_press(|s: &mut State| s.edit(Editor::Group)),
        )
        .child(action("Terminal", &TERMINAL, compact, false).on_press(State::local))
        .child(
            action("Import SSH config", &DOWNLOAD, true, false).on_press(State::import_ssh_aliases),
        )
        .child(space())
        .child(
            row()
                .px(2.)
                .py(2.)
                .radius(8.)
                .fill(color(WELL))
                .border(1., color(SLATE))
                .child(
                    button("Grid view", &GRID)
                        .fill(color(if s.list { WELL } else { SLATE }))
                        .on_press(|s: &mut State| s.list = false),
                )
                .child(
                    button("List view", &LIST)
                        .fill(color(if s.list { SLATE } else { WELL }))
                        .on_press(|s: &mut State| s.list = true),
                ),
        )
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
    let edge = |y, color| rune::Shadow {
        x: 0.,
        y,
        blur: 0.,
        spread: 0.,
        color,
        inset: true,
    };
    row()
        .items_center()
        .gap(12.)
        .px(12.)
        .h(56.)
        .radius(12.)
        .fill(color(WELL))
        .box_shadows_slice(&[
            edge(1., color(WHITE).alpha(0.05)),
            edge(-1., color(0).alpha(0.2)),
        ])
        .border(1., color(GRAPHITE))
        .hover_border(color(IRON))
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

fn host_card(s: &State, i: usize) -> El {
    let host = &s.hosts[i];
    let (glyph, tint) = host_style(&host.os);
    let active = s
        .sessions
        .iter()
        .any(|v| v.host == Some(host.id) && v.panes.iter().any(|p| p.exit().is_none()));
    let detail = host_subtitle(host);
    let details = if s.list {
        row().items_center().gap(16.)
    } else {
        col().gap(4.)
    };
    card(&host.name)
        .key(format!("host-{i}"))
        .hover_group_focus()
        .border(1.,color(if matches!(s.draft.as_ref().map(|d|&d.editor),Some(Editor::Host(Some(index))) if *index==i){0x4ade80}else{GRAPHITE}))
        .child(tile(glyph,tint).help(os_label(&host.os)))
        .child(
            details
                .min_w(0.)
                .grow(1.)
                .child(
                    row()
                        .items_center()
                        .gap(8.)
                        .min_w(0.)
                        .shrink()
                        .child(label(&host.name).min_w(0.).shrink())
                        .children(active.then(|| badge("Open").key("open"))),
                )
                .child(meta(&detail).min_w(0.).shrink()),
        )
        .child(
            button("Edit host", &EDIT)
                .group_opacity(0., 1.)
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
                            .child(label(name))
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
                .child(title("Groups").key("groups-heading"))
                .child(grid(groups, columns, width).key("group-grid"))
                .child(el().key("group-space").h(10.));
        }
    }
    let cards: Vec<_> = s
        .index
        .find(&s.query.text, s.group)
        .into_iter()
        .map(|i| host_card(s, i))
        .collect();
    let heading = s.group.map_or("Hosts", |i| s.groups[i].as_str());
    body = body.child(
        row()
            .key("hosts-heading")
            .items_center()
            .gap(8.)
            .child(title(heading))
            .children(s.group.map(|_| {
                button("Show all hosts", &CLOSE).on_press(|s: &mut State| s.group = None)
            })),
    );
    if cards.is_empty() {
        body.child(meta("No matching hosts"))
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
            .fill(color(WELL))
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
                .child(title(heading))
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
                section().child(
                    row()
                        .gap(10.)
                        .items_center()
                        .child(icon(&VAULT, 16.).color(color(MIST)))
                        .child(label("Local Vault"))
                        .child(space())
                        .child(badge(if s.db.is_some() { "SQLite" } else { "Preview" })),
                ),
            )
            .child(section().child(field("Address", |d| &mut d.address, &d.address)))
            .child(
                section()
                    .child(title("General"))
                    .child(name)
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
                            .children(
                                (!d.os_touched && d.detected)
                                    .then(|| meta("Auto-detected · choose to override.")),
                            )
                            .children(
                                (!d.os_touched && !d.detected)
                                    .then(|| meta("Detected after first connection.")),
                            )
                            .children(
                                d.os_touched
                                    .then(|| meta("Manual selection · auto-detect off.")),
                            ),
                    )
                    .child(tags_editor(d)),
            )
            .child(
                section()
                    .child(title("SSH port"))
                    .child(
                        row()
                            .items_center()
                            .gap(8.)
                            .child(meta("SSH on"))
                            .child(
                                text_input(&d.port, TextStyle::new(13., 400.))
                                    .key("Port")
                                    .label("SSH port")
                                    .single_line()
                                    .align_y(Align::Center)
                                    .h(34.)
                                    .w(92.)
                                    .px(10.)
                                    .radius(8.)
                                    .border(1., color(BORDER))
                                    .fill(color(PANEL))
                                    .color(color(WHITE))
                                    .placeholder("22", color(SILVER))
                                    .on_edit(|s: &mut State| &mut s.draft.as_mut().unwrap().port),
                            )
                            .child(meta("port")),
                    )
                    .child(meta("Blank inherits your OpenSSH config."))
                    .children(
                        (!d.port.text.is_empty() && !matches!(d.port.text.parse::<u16>(), Ok(1..)))
                            .then(|| meta("Enter a port from 1 to 65535.")),
                    ),
            )
            .child(
                section()
                    .child(title("Credentials"))
                    .child(field("Username", |d| &mut d.user, &d.user))
                    .child(crate::credentials::picker(s, d)),
            );
    } else {
        fields = fields.child(name)
    }
    panel = panel.child(fields);
    panel.child(
        row()
            .gap(8.)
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

pub fn dashboard(s: &State, available: f32) -> El {
    let width = available
        - 48.
        - if s.draft.is_some() || s.secret_editor.is_some() {
            348.
        } else {
            0.
        };
    let search = row()
        .h(40.)
        .px(12.)
        .items_center()
        .gap(8.)
        .fill(color(WELL))
        .radius(8.)
        .border(1., color(BORDER))
        .child(icon(&SEARCH, 17.).color(color(SILVER)))
        .child(
            text_input(&s.query, TextStyle::new(13., 400.))
                .key("search")
                .label("Search hosts")
                .single_line()
                .align_y(Align::Center)
                .h(36.)
                .min_w(0.)
                .grow(1.)
                .color(color(WHITE))
                .placeholder("Find a host or ssh user@hostname…", color(SILVER))
                .on_edit(|s: &mut State| &mut s.query),
        )
        .child(
            row()
                .h(26.)
                .px(10.)
                .center()
                .role("button")
                .label("Connect")
                .focusable(true)
                .radius(7.)
                .fill(color(GRAPHITE))
                .hover_fill(color(SLATE))
                .child(
                    label("Connect").color(color(if s.query.text.trim().is_empty() {
                        SMOKE
                    } else {
                        WHITE
                    })),
                )
                .on_press(State::quick),
        );
    row()
        .grow(1.)
        .min_w(0.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(
                    col()
                        .px(10.)
                        .py(8.)
                        .gap(12.)
                        .fill(color(PANEL))
                        .border_sides([0., 0., 1., 0.], color(SLATE))
                        .child(search)
                        .child(toolbar(s, width)),
                )
                .child(
                    col()
                        .grow(1.)
                        .min_h(0.)
                        .px(24.)
                        .py(20.)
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
