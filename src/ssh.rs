use crate::app::State;
use std::process::Command;

fn destination(address: &str, user: &str, port: u16) -> Option<String> {
    let valid = |s: &str| {
        !s.is_empty()
            && !s.starts_with('-')
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    };
    if port == 0 || !(valid(address) || address.parse::<std::net::Ipv6Addr>().is_ok()) {
        return None;
    }
    let login = if user.is_empty() {
        String::new()
    } else if valid(user) {
        format!("-l {user} ")
    } else {
        return None;
    };
    Some(format!("/usr/bin/ssh -p {port} {login}-- {address}"))
}

pub fn launch(s: &mut State, i: usize) {
    let name = &s.sessions[i];
    let cmd = if let Some(h) = s.hosts.iter().find(|h| h.name == *name) {
        if s.hosts.iter().filter(|h| h.name == *name).count() != 1 {
            s.notice = "Duplicate host name · Rename before connecting";
            return;
        }
        destination(&h.address, &h.user, h.port)
    } else {
        let raw = name.strip_prefix("ssh ").unwrap_or(name);
        let (user, host) = raw.split_once('@').unwrap_or(("", raw));
        destination(host, user, 22)
    };
    let Some(cmd) = cmd else {
        s.notice = "Check the SSH address and username";
        return;
    };
    let script = r#"on run argv
        tell application "Terminal"
            do script (item 1 of argv)
            activate
        end tell
    end run"#;
    s.notice = if Command::new("/usr/bin/osascript")
        .args(["-e", script, "--", &cmd])
        .output()
        .is_ok_and(|o| o.status.success())
    {
        "SSH handed to Terminal"
    } else {
        "Allow Terminal automation in System Settings"
    };
}

#[test]
fn validates_terminal_arguments() {
    assert_eq!(
        destination("192.0.2.1", "alex", 2222).unwrap(),
        "/usr/bin/ssh -p 2222 -l alex -- 192.0.2.1"
    );
    for bad in ["-V", "a;b", "a b", "a\nb", "$(id)", "a'b"] {
        assert!(destination(bad, "", 22).is_none());
        assert!(destination("example.org", bad, 22).is_none());
    }
}
