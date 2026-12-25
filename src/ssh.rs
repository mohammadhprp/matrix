use crate::app::Host;
use portable_pty::CommandBuilder;
use std::{
    io::Read,
    net::Ipv6Addr,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const OS_PROBE: &str = "if [ -r /etc/os-release ]; then . /etc/os-release 2>/dev/null; printf 'ID=%s\\n' \"$ID\"; printf 'ID_LIKE=%s\\n' \"$ID_LIKE\"; fi; printf 'UNAME=%s\\n' \"$(uname -s 2>/dev/null)\"; if command -v sw_vers >/dev/null 2>&1; then printf 'MAC=%s\\n' \"$(sw_vers -productName 2>/dev/null)\"; fi";

#[derive(Clone, Debug, PartialEq)]
pub struct Destination {
    pub address: String,
    pub user: String,
    pub port: Option<u16>,
}

fn token(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && s.len() <= 255
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
pub fn valid(address: &str, user: &str) -> bool {
    (token(address) || address.parse::<Ipv6Addr>().is_ok()) && (user.is_empty() || token(user))
}
fn port(s: &str) -> Option<u16> {
    s.parse().ok().filter(|v| *v != 0)
}

impl Destination {
    pub fn from_host(h: &Host) -> Self {
        Self {
            address: h.address.clone(),
            user: h.user.clone(),
            port: h.port,
        }
    }
    pub fn parse(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        let text = raw.strip_prefix("ssh ").unwrap_or(raw).trim();
        let (user, host) = match text.split_once('@') {
            Some(("", _)) => return None,
            Some(pair) => pair,
            None => ("", text),
        };
        let (address, port) = if let Some(bracket) = host.strip_prefix('[') {
            let (ip, tail) = bracket.split_once(']')?;
            ip.parse::<Ipv6Addr>().ok()?;
            (
                ip,
                if tail.is_empty() {
                    None
                } else {
                    Some(port(tail.strip_prefix(':')?)?)
                },
            )
        } else if host.parse::<Ipv6Addr>().is_ok() {
            (host, None)
        } else if let Some((name, n)) = host.split_once(':') {
            (name, Some(port(n)?))
        } else {
            (host, None)
        };
        valid(address, user).then(|| Self {
            user: user.into(),
            address: address.into(),
            port,
        })
    }
    pub fn label(&self) -> String {
        let mut name = if self.user.is_empty() {
            String::new()
        } else {
            format!("{}@", self.user)
        };
        if self.address.contains(':') {
            name += &format!("[{}]", self.address)
        } else {
            name += &self.address
        }
        if let Some(p) = self.port {
            name += &format!(":{p}")
        }
        name
    }
    fn base_args(&self) -> Option<Vec<String>> {
        if !valid(&self.address, &self.user) || self.port == Some(0) {
            return None;
        }
        let mut args = vec![];
        for policy in [
            "ForwardAgent=no",
            "ForwardX11=no",
            "PermitLocalCommand=no",
            "ForkAfterAuthentication=no",
            "ControlPath=none",
            "ServerAliveInterval=30",
            "ServerAliveCountMax=3",
            "ConnectTimeout=15",
        ] {
            args.extend(["-o".into(), policy.into()]);
        }
        if let Some(p) = self.port {
            args.extend(["-o".into(), format!("Port={p}")])
        }
        if !self.user.is_empty() {
            args.extend(["-o".into(), format!("User={}", self.user)])
        }
        Some(args)
    }
    fn args(&self, service: &Service) -> Option<Vec<String>> {
        let mut args = self.base_args()?;
        if let Service::Forward(rule) = service {
            let (flag, route) = route(rule)?;
            args.extend([
                "-N".into(),
                "-o".into(),
                "ExitOnForwardFailure=yes".into(),
                flag.into(),
                route,
            ]);
        }
        args.push("--".into());
        args.push(if *service == Service::Sftp && self.address.contains(':') {
            format!("[{}]", self.address)
        } else {
            self.address.clone()
        });
        Some(args)
    }
    pub fn sftp_batch_args(&self) -> Option<Vec<String>> {
        let mut args = self.base_args()?;
        args.extend(["-o".into(), "StrictHostKeyChecking=yes".into()]);
        args.extend([
            "-o".into(),
            "BatchMode=no".into(),
            "-o".into(),
            "NumberOfPasswordPrompts=1".into(),
        ]);
        args.extend(["-b".into(), "-".into(), "--".into()]);
        args.push(if self.address.contains(':') {
            format!("[{}]", self.address)
        } else {
            self.address.clone()
        });
        Some(args)
    }
    fn probe_args(&self) -> Option<Vec<String>> {
        let mut args = self.base_args()?;
        args.extend(["-o".into(), "StrictHostKeyChecking=yes".into()]);
        args.extend(["-T".into(), "-o".into(), "NumberOfPasswordPrompts=1".into()]);
        args.push("--".into());
        args.push(self.address.clone());
        args.push(OS_PROBE.into());
        Some(args)
    }
    pub fn external(&self) -> bool {
        let Some(args) = self.args(&Service::Ssh) else {
            return false;
        };
        // All operands are validated ASCII tokens; no free-form command or config text.
        let cmd = format!("/usr/bin/ssh {}", args.join(" "));
        let script = "on run argv\ntell application \"Terminal\"\ndo script (item 1 of argv)\nactivate\nend tell\nend run";
        std::process::Command::new("/usr/bin/osascript")
            .args(["-e", script, "--", &cmd])
            .output()
            .is_ok_and(|o| o.status.success())
    }
}

pub enum OsProbe {
    Detected(&'static str),
    HostKeyUnknown,
    Failed,
}

fn bounded_reader<R: Read + Send + 'static>(mut source: R) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut limited = (&mut source).take(4096);
        let _ = limited.read_to_end(&mut bytes);
        bytes
    })
}

pub fn host_key_unknown(stderr: &str) -> bool {
    let text = stderr.to_ascii_lowercase();
    (text.contains("host key verification failed") || text.contains("authenticity of host"))
        && !text.contains("identification has changed")
}

/// Runs a fixed, read-only command over a separate OpenSSH connection and maps its
/// output to one of matrix's known OS labels. The remote output is never trusted
/// beyond these normalized constants.
pub fn probe_os(dest: &Destination, credential: Option<u64>) -> OsProbe {
    let Some(args) = dest.probe_args() else {
        return OsProbe::Failed;
    };
    let mut cmd = Command::new("/usr/bin/ssh");
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd.env_remove("SSH_ASKPASS");
    cmd.env("SSH_ASKPASS_REQUIRE", "never");
    let Ok(mut auth) = crate::agent::Auth::prepare_std(&mut cmd, credential) else {
        return OsProbe::Failed;
    };
    let Ok(mut child) = cmd.spawn() else {
        return OsProbe::Failed;
    };
    auth.start(child.id(), false);
    let Some(stdout) = child.stdout.take() else {
        return OsProbe::Failed;
    };
    let Some(stderr) = child.stderr.take() else {
        return OsProbe::Failed;
    };
    let stdout = bounded_reader(stdout);
    let stderr = bounded_reader(stderr);
    let deadline = Instant::now() + Duration::from_secs(14);
    let mut success = false;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                success = status.success();
                break;
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(25)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    let Ok(stdout) = stdout.join() else {
        return OsProbe::Failed;
    };
    let Ok(stderr) = stderr.join() else {
        return OsProbe::Failed;
    };
    if !success {
        return if host_key_unknown(&String::from_utf8_lossy(&stderr)) {
            OsProbe::HostKeyUnknown
        } else {
            OsProbe::Failed
        };
    }
    parse_os(&String::from_utf8_lossy(&stdout)).map_or(OsProbe::Failed, OsProbe::Detected)
}

pub fn parse_os(output: &str) -> Option<&'static str> {
    let mut id = String::new();
    let mut like = String::new();
    let mut uname = String::new();
    let mut mac = false;
    for raw in output.lines() {
        let line = raw.trim().to_ascii_lowercase();
        if let Some(value) = line.strip_prefix("id=") {
            id = value.trim().trim_matches('"').into();
        } else if let Some(value) = line.strip_prefix("id_like=") {
            like = value.trim().trim_matches('"').into();
        } else if let Some(value) = line.strip_prefix("uname=") {
            uname = value.trim().trim_matches('"').into();
        } else if line.starts_with("mac=") {
            mac = !line.trim_start_matches("mac=").trim().is_empty();
        }
    }
    let like_has = |word: &str| like.split_whitespace().any(|part| part == word);
    if uname.starts_with("darwin") || mac {
        Some("macOS")
    } else if id == "ubuntu" || id == "linuxmint" || like_has("ubuntu") {
        Some("Ubuntu")
    } else if id == "debian" || id == "raspbian" || like_has("debian") {
        Some("Debian")
    } else if uname.starts_with("freebsd") || id == "freebsd" {
        Some("FreeBSD")
    } else if uname.starts_with("windows")
        || uname.contains("mingw")
        || uname.contains("msys")
        || uname.contains("cygwin")
        || id == "windows"
    {
        Some("Windows")
    } else if !uname.is_empty() || !id.is_empty() {
        Some("Generic")
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Service {
    Local,
    Ssh,
    Sftp,
    Forward(String),
}
impl Service {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::Ssh => "SSH",
            Self::Sftp => "SFTP",
            Self::Forward(_) => "Tunnel",
        }
    }
    /// An owner-only local marker is written by OpenSSH only after authentication.
    /// No server output or user-provided shell command participates in this signal.
    pub fn command(
        &self,
        dest: Option<&Destination>,
        marker: Option<&std::path::Path>,
    ) -> Option<CommandBuilder> {
        let mut cmd = match self {
            Self::Local => {
                let mut cmd = CommandBuilder::new("/bin/zsh");
                cmd.arg("-l");
                cmd
            }
            _ => {
                let mut cmd = CommandBuilder::new(if *self == Self::Sftp {
                    "/usr/bin/sftp"
                } else {
                    "/usr/bin/ssh"
                });
                let mut args = dest?.args(self)?;
                if let Some(marker) = marker {
                    let path = marker.to_str()?;
                    if !path.starts_with('/')
                        || !path
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
                    {
                        return None;
                    }
                    for arg in &mut args {
                        if arg == "PermitLocalCommand=no" {
                            *arg = "PermitLocalCommand=yes".into();
                        }
                    }
                    args.splice(
                        0..0,
                        ["-o".into(), format!("LocalCommand=/usr/bin/touch {path}")],
                    );
                }
                cmd.args(args);
                cmd.env_remove("SSH_ASKPASS");
                cmd.env("SSH_ASKPASS_REQUIRE", "never");
                cmd
            }
        };
        cmd.cwd(std::env::home_dir()?);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        Some(cmd)
    }
}

// Supported saved syntax: D:1080, L:8080:web:80, R:8080:localhost:80.
pub fn route(raw: &str) -> Option<(&'static str, String)> {
    let fields = raw.trim().split(':').collect::<Vec<_>>();
    match fields.as_slice() {
        ["D", listen] => Some(("-D", format!("127.0.0.1:{}", port(listen)?))),
        [kind @ ("L" | "R"), listen, host, target] if token(host) => Some((
            if *kind == "L" { "-L" } else { "-R" },
            format!("127.0.0.1:{}:{host}:{}", port(listen)?, port(target)?),
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authentication_marker_is_fixed_and_not_enabled_for_other_requests() {
        let target = Destination::parse("test@192.0.2.10").unwrap();
        let marker = std::path::Path::new("/tmp/matrix-auth-fixture/ready");
        let cmd = Service::Ssh.command(Some(&target), Some(marker)).unwrap();
        let args = cmd.get_argv();
        assert!(
            args.iter()
                .any(|a| a == "LocalCommand=/usr/bin/touch /tmp/matrix-auth-fixture/ready")
        );
        assert!(args.iter().any(|a| a == "PermitLocalCommand=yes"));
        assert!(!args.iter().any(|a| a == "PermitLocalCommand=no"));
        assert!(
            Service::Ssh
                .command(
                    Some(&target),
                    Some(std::path::Path::new("/tmp/invalid;touch"))
                )
                .is_none()
        );
        for args in [
            target.sftp_batch_args().unwrap(),
            target.probe_args().unwrap(),
        ] {
            assert!(args.contains(&"PermitLocalCommand=no".into()));
            assert!(args.contains(&"StrictHostKeyChecking=yes".into()));
        }
    }
    #[test]
    fn aliases_and_ports() {
        let alias = Destination::parse("sample").unwrap();
        assert!(
            !alias
                .args(&Service::Ssh)
                .unwrap()
                .iter()
                .any(|a| a.starts_with("Port="))
        );
        let h = Destination::parse("ssh alex@[2001:db8::1]:2222").unwrap();
        assert_eq!(h.label(), "alex@[2001:db8::1]:2222");
        assert!(
            h.args(&Service::Sftp)
                .unwrap()
                .contains(&"Port=2222".to_string())
        );
        for bad in [
            "-V",
            "a;b",
            "a b",
            "a\nb",
            "$(id)",
            "a'b",
            "host:0",
            "a@b@c",
            "-p@example.org",
        ] {
            assert!(Destination::parse(bad).is_none())
        }
    }
    #[test]
    fn sftp_batch_args_are_structured_and_support_ipv6() {
        let host = Destination::parse("alex@[2001:db8::1]:2222").unwrap();
        let args = host.sftp_batch_args().unwrap();
        let batch = args.iter().position(|a| a == "-b").unwrap();
        assert_eq!(args[batch + 1], "-");
        assert_eq!(args[batch + 2], "--");
        assert_eq!(args.last().unwrap(), "[2001:db8::1]");
        assert!(args.contains(&"Port=2222".to_string()));
        assert!(args.contains(&"User=alex".to_string()));
        let invalid = Destination {
            address: "bad host".into(),
            user: String::new(),
            port: Some(22),
        };
        assert!(invalid.sftp_batch_args().is_none());
    }
    #[test]
    fn os_probe_is_structured_and_parses_known_systems() {
        let host = Destination::parse("alex@192.0.2.10:2222").unwrap();
        let args = host.probe_args().unwrap();
        assert_eq!(args.last().unwrap(), OS_PROBE);
        assert_eq!(args[args.len() - 2], "192.0.2.10");
        assert!(args.contains(&"NumberOfPasswordPrompts=1".to_string()));
        assert!(args.iter().any(|a| a == "-T"));
        assert_eq!(
            parse_os("ID=ubuntu\nID_LIKE=debian\nUNAME=Linux\n"),
            Some("Ubuntu")
        );
        assert_eq!(
            parse_os("ID=debian\nID_LIKE=\nUNAME=Linux\n"),
            Some("Debian")
        );
        assert_eq!(parse_os("UNAME=Darwin\nMAC=macOS\n"), Some("macOS"));
        assert_eq!(parse_os("UNAME=FreeBSD\n"), Some("FreeBSD"));
        assert_eq!(
            parse_os("ID=fedora\nID_LIKE=\"rhel fedora\"\nUNAME=Linux\n"),
            Some("Generic")
        );
        assert_eq!(parse_os("UNAME=MINGW64_NT\n"), Some("Windows"));
        assert_eq!(parse_os(""), None);
        assert_eq!(parse_os("<html>not an os probe</html>"), None);
        assert!(host_key_unknown(
            "Host key verification failed.\nThe authenticity of host '192.0.2.10' can't be established."
        ));
        assert!(!host_key_unknown(
            "REMOTE HOST IDENTIFICATION HAS CHANGED!\nHost key verification failed."
        ));
        assert!(!host_key_unknown("Permission denied (publickey,password)."));
    }
    #[test]
    fn tunnels_only_bind_loopback() {
        assert_eq!(route("L:5433:db:5432").unwrap().1, "127.0.0.1:5433:db:5432");
        assert!(route("D:0").is_none());
        assert!(route("L:1:*:2").is_none())
    }
}
