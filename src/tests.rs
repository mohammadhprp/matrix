use crate::app::{Editor, State, Tab};
use rune::TextEdit;

#[test]
fn grid_uses_whole_available_points() {
    assert_eq!(crate::core::columns(567.9), 1);
    assert_eq!(crate::core::columns(568.), 2);
}

#[test]
fn search_matches_display_name_username_and_address() {
    let s = State::new();
    let host = &s.hosts[0];
    for query in [" API-01 ", "deploy", "192.0.2.10"] {
        assert!(host.matches(query));
    }
    assert!(!host.matches("mac-mini"));
}

#[test]
fn new_hosts_inherit_the_selected_group() {
    let mut s = State::new();
    s.group = Some(1);
    s.edit(Editor::Host(None));
    s.save();
    assert!(s.draft.is_some());
    s.draft.as_mut().unwrap().name = TextEdit::new(" preview ");
    s.save();
    assert!(s.draft.is_none());
    let host = s.hosts.last().unwrap();
    assert_eq!(host.name, "preview");
    assert_eq!(host.group, Some(1));
}

#[test]
fn closing_an_earlier_tab_keeps_the_active_session() {
    let mut s = State::new();
    s.terminal("api-01".into());
    s.terminal("mac-mini".into());
    s.close(0);
    assert!(s.tab == Tab::Terminal(0));
    assert_eq!(s.sessions[0], "mac-mini");
    s.close(0);
    assert!(s.tab == Tab::Vaults);
}
