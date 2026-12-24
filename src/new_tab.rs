use crate::{app::State, icons::*, ui::*};
use rune::{Align, El, ScrollSpec, TextStyle, col, el, icon, row, text_input};

fn matches(s: &State) -> Vec<(String, String)> {
    let q = s.finder.text.trim().to_lowercase();
    if q.is_empty() {
        return s
            .recent
            .iter()
            .filter_map(|&i| s.hosts.get(i))
            .map(|h| {
                (
                    h.name.clone(),
                    h.group
                        .map_or_else(|| "Local".into(), |i| format!("Local / {}", s.groups[i])),
                )
            })
            .collect();
    }
    let mut items: Vec<_> = s
        .sessions
        .iter()
        .filter(|v| v.to_lowercase().contains(&q))
        .map(|v| (v.clone(), "Open tab".into()))
        .collect();
    items.extend(
        s.hosts
            .iter()
            .filter(|h| h.matches(&q) && !s.sessions.contains(&h.name))
            .map(|h| (h.name.clone(), h.address.clone())),
    );
    items
}
pub fn first(s: &mut State) {
    if let Some((name, _)) = matches(s).into_iter().next() {
        s.preview(name)
    }
}
pub fn view(s: &State) -> El {
    let mut list = col()
        .min_h(0.)
        .shrink()
        .gap(4.)
        .px(14.)
        .py(14.)
        .fill(color(WELL))
        .radius(16.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(title(if s.finder.text.is_empty() {
            "Recent connections"
        } else {
            "Hosts and tabs"
        }));
    let items = matches(s);
    if items.is_empty() {
        list = list.child(meta("No matching connections"))
    }
    for (i, (name, subtitle)) in items.into_iter().enumerate() {
        list = list.child(
            row()
                .key(format!("recent-{i}"))
                .role("button")
                .label(name.clone())
                .focusable(true)
                .h(38.)
                .px(10.)
                .items_center()
                .gap(10.)
                .radius(8.)
                .fill(color(if i % 2 == 0 { WELL } else { GRAPHITE }))
                .hover_fill(color(SLATE))
                .child(
                    el().size(22., 22.)
                        .center()
                        .radius(6.)
                        .fill(color(0x214569))
                        .child(icon(&HOST, 14.).color(color(WHITE))),
                )
                .child(label(&name).min_w(0.).grow(1.))
                .child(meta(&subtitle).max_w(240.))
                .on_press(move |s: &mut State| s.preview(name.clone())),
        )
    }
    col()
        .key("new")
        .grow(1.)
        .min_h(0.)
        .items_center()
        .py(36.)
        .child(
            col()
                .w(648.)
                .min_h(0.)
                .shrink()
                .gap(18.)
                .child(
                    row()
                        .h(36.)
                        .items_center()
                        .px(10.)
                        .radius(8.)
                        .border(1., color(0x4ade80))
                        .child(
                            text_input(&s.finder, TextStyle::new(13., 400.))
                                .key("finder")
                                .single_line()
                                .align_y(Align::Center)
                                .h(34.)
                                .grow(1.)
                                .min_w(0.)
                                .color(color(WHITE))
                                .placeholder("Search hosts or tabs", color(SILVER))
                                .on_edit(|s: &mut State| &mut s.finder),
                        )
                        .child(meta("⌘K")),
                )
                .child(list),
        )
}
