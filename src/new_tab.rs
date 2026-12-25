use crate::{
    app::{State, Tab},
    core,
    icons::*,
    ssh::{Destination, Service},
    ui::*,
};
use rune::{Align, El, ScrollSpec, TextStyle, col, icon, row, text_input};

#[derive(Clone, Copy)]
enum Choice {
    Tab(usize),
    Host(usize),
    Direct,
    Local,
}
impl Choice {
    fn open(self, s: &mut State) {
        match self {
            Self::Tab(i) => {
                s.new_tab = false;
                s.switch(Tab::Terminal(i))
            }
            Self::Host(i) => s.open_host(i, Service::Ssh),
            Self::Direct => s.direct(&s.finder.text.clone()),
            Self::Local => s.local(),
        }
    }
}
fn choices(s: &State) -> Vec<Choice> {
    let q = s.finder.text.trim().to_lowercase();
    let mut list = vec![];
    for (i, v) in s.sessions.iter().enumerate() {
        if v.name.to_lowercase().contains(&q) || v.endpoint().to_lowercase().contains(&q) {
            list.push(Choice::Tab(i))
        }
    }
    if q.is_empty() {
        list.extend(s.recent.iter().copied().map(Choice::Host));
        list.push(Choice::Local)
    }
    for i in s.index.find(&q, None) {
        if !q.is_empty() || !s.recent.contains(&i) {
            list.push(Choice::Host(i))
        }
    }
    if Destination::parse(&s.finder.text).is_some() {
        list.push(Choice::Direct)
    }
    list
}
pub fn navigate(s: &mut State, delta: i32) {
    s.selected = core::select(s.selected, choices(s).len(), delta)
}
pub fn first(s: &mut State) {
    let options = choices(s);
    if let Some(item) = options.get(s.selected as usize) {
        item.open(s)
    } else if options.len() == 1 {
        options[0].open(s)
    } else if !options.is_empty() {
        s.selected = 0
    }
}
pub fn view(s: &State) -> El {
    let mut list = col()
        .min_h(0.)
        .shrink()
        .gap(4.)
        .px(10.)
        .py(12.)
        .fill(color(WELL))
        .radius(12.)
        .border(1., color(SLATE))
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(title(if s.finder.text.is_empty() {
            "Open tabs and hosts"
        } else {
            "Results"
        }));
    let items = choices(s);
    if items.is_empty() {
        list = list.child(meta("No matching hosts"))
    }
    let offset = (s.selected.max(0) as usize).saturating_sub(5);
    for (i, item) in items.into_iter().enumerate().skip(offset).take(100) {
        let (name, subtitle, glyph) = match item {
            Choice::Tab(i) => {
                let v = &s.sessions[i];
                (
                    v.name.as_str(),
                    format!("Switch tab · {}", v.endpoint()),
                    &TERMINAL,
                )
            }
            Choice::Host(i) => {
                let h = &s.hosts[i];
                (
                    h.name.as_str(),
                    format!(
                        "{} · {}",
                        h.group.map_or("Local", |g| &s.groups[g]),
                        Destination::from_host(h).label()
                    ),
                    &HOST,
                )
            }
            Choice::Local => ("Local terminal", "zsh".into(), &TERMINAL),
            Choice::Direct => ("Connect once", s.finder.text.clone(), &PORT),
        };
        list = list.child(
            row()
                .key(format!("item-{i}"))
                .role("button")
                .label(format!("{name} {subtitle}"))
                .focusable(true)
                .h(42.)
                .px(10.)
                .items_center()
                .gap(10.)
                .radius(8.)
                .fill(color(if s.selected == i as i32 { SLATE } else { WELL }))
                .hover_fill(color(GRAPHITE))
                .child(icon(glyph, 17.).color(color(SILVER)))
                .child(label(name).min_w(0.).grow(1.))
                .child(meta(&subtitle).max_w(310.).shrink().help(subtitle.clone()))
                .on_press(move |s: &mut State| item.open(s)),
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
                .gap(14.)
                .child(
                    row()
                        .h(46.)
                        .items_center()
                        .gap(10.)
                        .px(12.)
                        .radius(10.)
                        .fill(color(WELL))
                        .border(1., color(BORDER))
                        .child(icon(&SEARCH, 18.).color(color(SILVER)))
                        .child(
                            text_input(&s.finder, TextStyle::new(13., 400.))
                                .key("finder")
                                .label("Search hosts, tabs, or destination")
                                .single_line()
                                .align_y(Align::Center)
                                .h(34.)
                                .grow(1.)
                                .min_w(0.)
                                .color(color(WHITE))
                                .placeholder("Search hosts, tabs or user@host:port", color(SILVER))
                                .on_edit(|s: &mut State| {
                                    s.selected = -1;
                                    &mut s.finder
                                }),
                        )
                        .child(meta("↑ ↓  Select     ↵  Open")),
                )
                .child(list),
        )
}
