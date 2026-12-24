use crate::{
    app::{Draft, Editor, State},
    icons::*,
    ui::*,
};
use rune::{Align, El, Icon, ScrollSpec, TextEdit, TextStyle, col, el, icon, row, text_input};

fn action(name: &str, glyph: &'static Icon, compact: bool, filled: bool) -> El {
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
        .child(
            action("Local Terminal", &TERMINAL, compact, false)
                .on_press(|s: &mut State| s.terminal("Local".into())),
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

fn grid(items: Vec<El>, columns: usize, width: f32) -> El {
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

fn card(name: &str) -> El {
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
        .px(16.)
        .radius(16.)
        .fill(color(PANEL))
        .box_shadows_slice(&[
            edge(1., color(WHITE).alpha(0.05)),
            edge(-1., color(0).alpha(0.2)),
        ])
        .border(1., color(BORDER))
        .hover_border(color(IRON))
        .hover_fill(color(WELL))
        .role("button")
        .label(name.to_owned())
        .focusable(true)
}

fn host_card(s: &State, i: usize) -> El {
    let host = &s.hosts[i];
    let glyph = match host.os {
        "Ubuntu" => &UBUNTU,
        "Debian" => &DEBIAN,
        "macOS" => &MAC,
        _ => &HOST,
    };
    let active = s.sessions.contains(&host.name);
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
        .h(if s.list { 48. } else { 88. })
        .radius(if s.list { 8. } else { 16. })
        .child(
            el().size(36., 36.)
                .center()
                .radius(18.)
                .fill(color(GRAPHITE))
                .child(icon(glyph, 21.).color(color(MIST)))
                .help(host.os),
        )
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
                        .child(dot(active)),
                )
                .child(
                    meta(&detail)
                        .font(TextStyle::new(12., 400.).mono())
                        .min_w(0.)
                        .shrink(),
                ),
        )
        .child(
            button("Edit host", &EDIT).on_press(move |s: &mut State| s.edit(Editor::Host(Some(i)))),
        )
        .on_press(move |s: &mut State| {
            let name = &s.hosts[i].name;
            if let Some(index) = s.sessions.iter().position(|v| v == name) {
                s.switch(crate::app::Tab::Terminal(index))
            } else {
                s.terminal(name.clone())
            }
        })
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
                let count = s.hosts.iter().filter(|h| h.group == Some(i)).count();
                card(name)
                    .key(format!("group-{i}"))
                    .h(56.)
                    .radius(if s.list { 8. } else { 16. })
                    .child(icon(&FOLDER, 19.).color(color(SILVER)))
                    .child(label(name).min_w(0.).grow(1.))
                    .child(badge(&count.to_string()))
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
                .child(el().key("group-space").h(4.));
        }
    }
    let cards: Vec<_> = s
        .hosts
        .iter()
        .enumerate()
        .filter(|(_, h)| (s.group.is_none() || h.group == s.group) && h.matches(&s.query.text))
        .map(|(i, _)| host_card(s, i))
        .collect();
    let heading = s.group.map_or("Hosts", |i| s.groups[i].as_str());
    body = body.child(
        row()
            .key("hosts-heading")
            .items_center()
            .gap(8.)
            .child(title(heading))
            .child(badge(&cards.len().to_string()))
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

fn drawer(d: &Draft) -> El {
    let heading = match d.editor {
        Editor::Group => "New Group",
        Editor::Host(None) => "New Host",
        Editor::Host(Some(_)) => "Edit Host",
    };
    let mut panel = col()
        .w(286.)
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
        )
        .child(field("Name", |d| &mut d.name, &d.name));
    if matches!(d.editor, Editor::Host(_)) {
        panel = panel
            .child(field("Address", |d| &mut d.address, &d.address))
            .child(field("Username", |d| &mut d.user, &d.user));
    }
    panel
        .child(space())
        .child(meta("Changes last for this preview only."))
        .child(
            primary()
                .label("Save")
                .child(label("Save").color(color(IRON)))
                .on_press(State::save),
        )
}

pub fn dashboard(s: &State, available: f32) -> El {
    let width = available - 48. - if s.draft.is_some() { 286. } else { 0. };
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
                .placeholder("Search or quick connect…", color(SILVER))
                .on_edit(|s: &mut State| &mut s.query),
        )
        .child(badge("⌘F"));
    row()
        .grow(1.)
        .min_w(0.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .px(24.)
                .py(24.)
                .gap(16.)
                .child(search)
                .child(toolbar(s, width))
                .child(el().h(1.).fill(color(SLATE)))
                .child(results(s, width)),
        )
        .children(s.draft.as_ref().map(|d| drawer(d).key("drawer")))
}
