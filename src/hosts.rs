use crate::{
    app::{Draft, Editor, State},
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

fn host_card(s: &State, i: usize) -> El {
    let host = &s.hosts[i];
    let (glyph, tint) = match host.os.as_str() {
        "Ubuntu" => (&UBUNTU, 0xc95120),
        "Debian" => (&DEBIAN, 0xb52451),
        "macOS" => (&MAC, 0x434554),
        _ => (&HOST, 0x214569),
    };
    let active = s
        .sessions
        .iter()
        .any(|v| v.host == Some(host.id) && v.panes.iter().any(|p| p.exit().is_none()));
    let detail = match (host.user.is_empty(), host.address.is_empty()) {
        (_, true) => host.user.clone(),
        (true, _) => host.address.clone(),
        _ => format!("{}@{}", host.user, host.address),
    };
    let details = if s.list {
        row().items_center().gap(16.)
    } else {
        col().gap(4.)
    };
    card(&host.name)
        .key(format!("host-{i}"))
        .hover_group_focus()
        .border(1.,color(if matches!(s.draft.as_ref().map(|d|&d.editor),Some(Editor::Host(Some(index))) if *index==i){0x4ade80}else{GRAPHITE}))
        .child(tile(glyph,tint).help(host.os.clone()))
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
                        .children(active.then(||badge("Open").key("open"))),
                )
                .child(
                    meta(&detail)
                        .font(TextStyle::new(12., 400.).mono())
                        .min_w(0.)
                        .shrink(),
                ),
        )
        .child(
            button("Edit host", &EDIT).group_opacity(0.,1.).on_press(move |s: &mut State| s.edit(Editor::Host(Some(i)))),
        )
        .on_press(move |s: &mut State|s.open_host(i,crate::ssh::Service::Ssh))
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
            .h(34.)
            .px(12.)
            .radius(8.)
            .border(1., color(BORDER))
            .fill(color(WELL))
            .color(color(WHITE))
            .on_edit(move |s: &mut State| get(s.draft.as_mut().unwrap())),
    )
}

fn drawer(s: &State, d: &Draft) -> El {
    let heading = match d.editor {
        Editor::Group => "New Group",
        Editor::Host(None) => "New Host",
        Editor::Host(Some(_)) => "Host Details",
    };
    let mut panel = col()
        .w(304.)
        .h_full()
        .px(16.)
        .py(16.)
        .gap(16.)
        .fill(color(PANEL))
        .border_sides([0., 0., 0., 1.], color(BORDER))
        .child(
            row()
                .items_center()
                .child(title(heading))
                .child(space())
                .child(button("Cancel", &CLOSE).on_press(|s: &mut State| s.draft = None)),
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
                        row()
                            .role("button")
                            .label("Change group")
                            .focusable(true)
                            .h(32.)
                            .items_center()
                            .gap(8.)
                            .px(10.)
                            .radius(8.)
                            .border(1., color(BORDER))
                            .hover_fill(color(GRAPHITE))
                            .child(icon(&GRID, 14.).color(color(SILVER)))
                            .child(
                                label(d.group.map_or("No group", |i| &s.groups[i]))
                                    .grow(1.)
                                    .min_w(0.),
                            )
                            .child(icon(&DOWN, 14.).color(color(SILVER)))
                            .on_press(|s: &mut State| {
                                if let Some(d) = &mut s.draft {
                                    d.group = Some(d.group.map_or(0, |i| i + 1))
                                        .filter(|&i| i < s.groups.len())
                                }
                            }),
                    )
                    .child(field("Tags", |d| &mut d.tags, &d.tags)),
            )
            .child(
                section()
                    .child(field(
                        "SSH port · blank inherits config",
                        |d| &mut d.port,
                        &d.port,
                    ))
                    .children(
                        (!d.port.text.is_empty() && !matches!(d.port.text.parse::<u16>(), Ok(1..)))
                            .then(|| meta("Enter a port from 1 to 65535.")),
                    )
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
    let width = available - 48. - if s.draft.is_some() { 304. } else { 0. };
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
