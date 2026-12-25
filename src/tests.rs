use crate::app::{Draft, Editor, State, Tab, join_tags, split_tags};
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

#[test]
fn tags_are_trimmed_deduplicated_and_rounded_trip() {
    assert_eq!(
        split_tags(" prod, staging;Prod,, "),
        vec!["prod", "staging"]
    );
    let mut d = Draft {
        deleting: false,
        credential: None,
        picking: None,
        group_open: false,
        os: "Ubuntu".into(),
        os_touched: false,
        detected: false,
        os_open: false,
        port: TextEdit::new(""),
        tags: vec!["prod".into()],
        tag_input: TextEdit::new(" staging, PROD "),
        group: None,
        editor: Editor::Host(None),
        name: TextEdit::new(""),
        address: TextEdit::new(""),
        user: TextEdit::new(""),
    };
    d.commit_tag();
    assert_eq!(d.tags, vec!["prod", "staging"]);
    assert!(d.tag_input.text.is_empty());
    assert_eq!(join_tags(&d.tags), "prod, staging");
    assert_eq!(split_tags(&join_tags(&d.tags)), d.tags);
}

#[test]
fn host_cards_and_os_labels_follow_the_selected_os() {
    let mut host = State::new().hosts[0].clone();
    host.user = "deploy".into();
    host.tags = "prod, web".into();
    assert_eq!(crate::hosts::host_subtitle(&host), "ssh, deploy, prod, web");
    host.user.clear();
    host.tags.clear();
    assert_eq!(crate::hosts::host_subtitle(&host), "ssh");
    assert_eq!(crate::hosts::os_label("Debian"), "Debian");
    assert_eq!(crate::hosts::os_label("macOS"), "macOS");
    assert_eq!(crate::hosts::os_label("freebsd"), "FreeBSD");
    assert_eq!(crate::hosts::os_label("Windows"), "Windows");
    assert_eq!(crate::hosts::os_label("SSH"), "Generic");
}

#[test]
fn sftp_tab_opens_dual_pane_without_creating_an_ssh_session() {
    let mut s = State::new();
    s.open_host(0, crate::ssh::Service::Sftp);
    assert!(s.tab == Tab::Sftp);
    assert!(s.sessions.is_empty());
    assert_eq!(s.sftp.host_name, "api-01");
    assert!(s.sftp.remote.is_some());
    assert!(!s.sftp.local.entries.is_empty());
    assert!(s.sftp.status.contains("Simulated preview"));
    let root = s.sftp.remote.as_ref().unwrap().path.clone();
    s.sftp_remote_goto("/home/demo/deploy".into(), true);
    assert_eq!(s.sftp.remote.as_ref().unwrap().path, "/home/demo/deploy");
    s.sftp_remote_back();
    assert_eq!(s.sftp.remote.as_ref().unwrap().path, root);
    s.sftp_remote_forward();
    assert_eq!(s.sftp.remote.as_ref().unwrap().path, "/home/demo/deploy");
    s.sftp_disconnect();
    assert!(s.sftp.remote.is_none());
    assert_eq!(s.sftp.host_name, "");
}

#[test]
fn sftp_upload_and_download_require_selection_and_are_simulated_in_demo() {
    let mut s = State::new();
    s.open_host(0, crate::ssh::Service::Sftp);
    s.sftp_upload();
    assert_eq!(s.sftp.status, "Select a local file to upload");
    let local_index = s
        .sftp
        .local
        .entries
        .iter()
        .position(|e| e.name == "notes.txt")
        .unwrap();
    s.sftp.local.selected = Some(local_index);
    s.sftp_upload();
    assert_eq!(s.sftp.status, "Simulated upload · notes.txt");
    s.sftp_download();
    let remote_index = s
        .sftp
        .remote
        .as_ref()
        .unwrap()
        .entries
        .iter()
        .position(|e| e.name == "README.md")
        .unwrap();
    s.sftp.remote.as_mut().unwrap().selected = Some(remote_index);
    s.sftp_download();
    assert_eq!(s.sftp.status, "Simulated download · README.md");
}

#[test]
fn detected_os_updates_untouched_hosts_only() {
    let mut s = State::new();
    let id = s.hosts[0].id;
    s.hosts[0].os = "Ubuntu".into();
    s.hosts[0].os_detected = false;
    s.apply_detected_os(id, "Debian");
    assert_eq!(s.hosts[0].os, "Debian");
    assert!(s.hosts[0].os_detected);
    // Once detected, later probes never override the saved OS.
    s.apply_detected_os(id, "macOS");
    assert_eq!(s.hosts[0].os, "Debian");

    // A manual choice in Host Details disables detection for that host.
    s.edit(Editor::Host(Some(1)));
    let draft = s.draft.as_mut().unwrap();
    draft.os = "Windows".into();
    draft.os_touched = true;
    s.save();
    let manual = s.hosts[1].id;
    assert!(s.hosts[1].os_detected);
    s.apply_detected_os(manual, "Ubuntu");
    assert_eq!(s.hosts[1].os, "Windows");

    // A new host that keeps the default OS is still detected on first connect.
    s.edit(Editor::Host(None));
    s.draft.as_mut().unwrap().name = TextEdit::new("fresh");
    s.draft.as_mut().unwrap().address = TextEdit::new("192.0.2.99");
    s.save();
    let fresh = s.hosts.last().unwrap().clone();
    assert_eq!(fresh.os, "Ubuntu");
    assert!(!fresh.os_detected);
    s.apply_detected_os(fresh.id, "macOS");
    assert_eq!(s.hosts.last().unwrap().os, "macOS");
}

#[test]
fn identities_and_public_keys_validate() {
    let s = State::new();
    let key = crate::credentials::Secret {
        password: String::new(),
        private_key:
            "-----BEGIN OPENSSH PRIVATE KEY-----\nfixture\n-----END OPENSSH PRIVATE KEY-----\n"
                .into(),
        public_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIFixture fixture@example".into(),
    };
    assert!(key.valid(true));
    assert_eq!(crate::credentials::key_type(&key.public_key), "ED25519");
    assert_eq!(
        crate::credentials::key_type("ssh-rsa AAAAB3NzaC1yc2EAAAADAQABAAABAQ fixture"),
        "RSA"
    );
    assert!(
        !crate::credentials::Secret {
            password: String::new(),
            private_key: key.private_key.clone(),
            public_key: "not a public key".into(),
        }
        .valid(true)
    );
    assert_eq!(s.identities.len(), 3);
    assert_eq!(s.identities[0].credential, Some(1));
}

#[test]
fn removing_saved_host_requires_confirmation_and_preserves_credentials() {
    let mut s = State::new();
    let old_count = s.hosts.len();
    let old_credential_count = s.credentials.len();
    let removed = s.hosts[0].id;
    s.edit(Editor::Host(Some(0)));
    s.remove_saved_host();
    assert_eq!(s.hosts.len(), old_count);
    assert!(s.draft.as_ref().unwrap().deleting);
    s.remove_saved_host();
    assert_eq!(s.hosts.len(), old_count - 1);
    assert_eq!(s.credentials.len(), old_credential_count);
    assert!(!s.hosts.iter().any(|h| h.id == removed));
    assert!(s.recent.iter().all(|i| *i < s.hosts.len()));
    assert!(s.draft.is_none());
    s.sftp_connect_host(0);
    s.edit(Editor::Host(Some(0)));
    s.remove_saved_host();
    assert_eq!(s.hosts.len(), old_count - 1);
    assert!(!s.draft.as_ref().unwrap().deleting);
}
