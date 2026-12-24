use crate::{
    app::{Draft, Editor, State},
    icons::*,
    ui::*,
};
use rune::{Align, El, Icon, ScrollSpec, TextEdit, TextStyle, col, el, icon, row, text_input};

fn action(name: &str, glyph: &'static Icon, compact: bool) -> El {
    let b = button(name, glyph)
        .h(30.)
        .fill(color(PANEL))
        .border(1., color(BORDER))
        .gap(6.);
    if compact {
        b.w(32.)
    } else {
        b.w(42. + name.len() as f32 * 7.).child(label(name))
    }
}

fn toolbar(s: &State, width: f32) -> El {
    let compact = width < 490.;
    row()
        .items_center()
        .gap(8.)
        .child(
            action("New Host", &PLUS, compact).on_press(|s: &mut State| s.edit(Editor::Host(None))),
        )
        .child(
            action("New Group", &FOLDER, compact).on_press(|s: &mut State| s.edit(Editor::Group)),
        )
        .child(
            action("Local Terminal", &TERMINAL, compact)
                .on_press(|s: &mut State| s.terminal("Local".into())),
        )
        .child(space())
        .child(
            row()
                .px(2.)
                .py(2.)
                .radius(8.)
                .fill(color(PANEL))
                .child(
                    button("Grid view", &GRID)
                        .fill(color(if s.list { PANEL } else { BORDER }))
                        .on_press(|s: &mut State| s.list = false),
                )
                .child(
                    button("List view", &LIST)
                        .fill(color(if s.list { BORDER } else { PANEL }))
                        .on_press(|s: &mut State| s.list = true),
                ),
        )
}

fn grid(items: Vec<El>, columns: usize, width: f32) -> El {
    let cell = (width - 10. * (columns - 1) as f32) / columns as f32;
    let mut grid = col().gap(10.);
    let mut line = row().gap(10.);
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 && i % columns == 0 {
            grid = grid.child(line);
            line = row().gap(10.);
        }
        line = line.child(item.w(cell));
    }
    grid.child(line)
}

fn card(name: &str) -> El {
    row()
        .items_center()
        .gap(10.)
        .px(12.)
        .radius(8.)
        .fill(color(PANEL))
        .border(1., color(BORDER))
        .hover_fill(color(HOVER))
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
        .h(if s.list { 46. } else { 78. })
        .child(
            el().size(32., 32.)
                .center()
                .radius(8.)
                .fill(color(BORDER))
                .child(icon(glyph, 21.).color(color(WHITE)))
                .help(host.os),
        )
        .child(
            details
                .min_w(0.)
                .grow(1.)
                .child(
                    row()
                        .items_center()
                        .gap(7.)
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
        ((width + 10.) / 288.).floor().max(1.) as usize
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
                    .h(48.)
                    .child(icon(&FOLDER, 19.).color(color(SILVER)))
                    .child(label(name).min_w(0.).grow(1.))
                    .child(meta(&count.to_string()))
                    .on_press(move |s: &mut State| {
                        s.group = Some(i);
                        s.query = TextEdit::new("")
                    })
            })
            .collect();
        if !groups.is_empty() {
            body = body
                .child(title("Groups"))
                .child(grid(groups, columns, width))
                .child(el().h(4.));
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
            .items_center()
            .gap(8.)
            .child(title(heading))
            .child(meta(&cards.len().to_string()))
            .children(s.group.map(|_| {
                button("Show all hosts", &CLOSE).on_press(|s: &mut State| s.group = None)
            })),
    );
    if cards.is_empty() {
        body.child(meta("No matching hosts"))
    } else {
        body.child(grid(cards, columns, width))
    }
}

fn field(name: &'static str, get: fn(&mut Draft) -> &mut TextEdit, value: &TextEdit) -> El {
    col().gap(6.).child(meta(name)).child(
        text_input(value, TextStyle::new(13., 400.))
            .key(name)
            .label(name)
            .single_line()
            .align_y(Align::Center)
            .h(34.)
            .px(10.)
            .radius(7.)
            .border(1., color(BORDER))
            .fill(color(BG))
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
        .px(18.)
        .py(18.)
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
            row()
                .h(32.)
                .center()
                .radius(7.)
                .fill(color(WHITE))
                .hover_fill(color(SILVER))
                .role("button")
                .focusable(true)
                .label("Save")
                .child(label("Save").color(color(BG)))
                .on_press(State::save),
        )
}

pub fn dashboard(s: &State, available: f32) -> El {
    let width = available - 44. - if s.draft.is_some() { 286. } else { 0. };
    let search = row()
        .h(38.)
        .px(12.)
        .items_center()
        .gap(9.)
        .fill(color(PANEL))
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
        .child(meta("⌘F"));
    row()
        .grow(1.)
        .min_w(0.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .px(22.)
                .py(22.)
                .gap(14.)
                .child(search)
                .child(toolbar(s, width))
                .child(el().h(1.).fill(color(BORDER)))
                .child(results(s, width)),
        )
        .children(s.draft.as_ref().map(|d| drawer(d).key("drawer")))
}
