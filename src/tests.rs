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
    for query in [" API-01 ", "deploy", "192.0.2.10"] {
        assert!(s.index.find(query, None).contains(&0));
    }
    assert!(!s.index.find("mac-mini", None).contains(&0));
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
    s.open_host(0, crate::ssh::Service::Ssh);
    s.open_host(7, crate::ssh::Service::Ssh);
    s.close(0);
    assert!(s.tab == Tab::Terminal(0));
    assert_eq!(s.sessions[0].name, "mac-mini");
    s.close(0);
    assert!(s.tab == Tab::Vaults);
}

#[test]
fn duplicate_labels_and_edits_do_not_retarget_sessions() {
    let mut s = State::new();
    s.hosts[1].name = s.hosts[0].name.clone();
    s.open_host(0, crate::ssh::Service::Ssh);
    s.open_host(1, crate::ssh::Service::Ssh);
    assert_eq!(s.sessions.len(), 2);
    let old = s.sessions[0].endpoint();
    s.hosts[0].address = "192.0.2.99".into();
    assert_eq!(s.sessions[0].endpoint(), old);
    s.open_host(0, crate::ssh::Service::Ssh);
    assert_eq!(s.sessions.len(), 3);
}

#[test]
#[ignore = "release performance comparison"]
fn search_benchmark() {
    let s = State::new();
    let hosts = (0..1000)
        .map(|i| {
            let mut h = s.hosts[i % s.hosts.len()].clone();
            h.name = format!("node-{i}");
            h
        })
        .collect::<Vec<_>>();
    let index = crate::search::Index::new(&hosts, &s.groups);
    let measure = |f: &dyn Fn(&str) -> usize| {
        let mut times = vec![];
        let mut total = 0;
        for i in 0..500 {
            let q = ["node-21", "deploy", "192.0.2.10", "missing", "node-9"][i % 5];
            let now = std::time::Instant::now();
            total += std::hint::black_box(f(std::hint::black_box(q)));
            times.push(now.elapsed());
        }
        times.sort();
        (times[475], total)
    };
    let old = measure(&|q| {
        hosts
            .iter()
            .filter(|h| {
                let query = q.trim().to_lowercase();
                [&h.name, &h.user, &h.address]
                    .iter()
                    .any(|v| v.to_lowercase().contains(&query))
            })
            .count()
    });
    let new = measure(&|q| index.find(q, None).len());
    assert_eq!(old.1, new.1);
    println!("1000 hosts, p95 old {:?}, indexed Blood {:?}", old.0, new.0);
}
