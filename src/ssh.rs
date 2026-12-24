use crate::app::Host;
use portable_pty::CommandBuilder;
use std::net::Ipv6Addr;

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
    fn args(&self, service: &Service) -> Option<Vec<String>> {
        if !valid(&self.address, &self.user) || self.port == Some(0) {
            return None;
        }
        let mut args = vec![];
        for policy in [
            "ForwardAgent=no",
            "ForwardX11=no",
            "PermitLocalCommand=no",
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
    pub fn command(&self, dest: Option<&Destination>) -> Option<CommandBuilder> {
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
                cmd.args(dest?.args(self)?);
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
    fn tunnels_only_bind_loopback() {
        assert_eq!(route("L:5433:db:5432").unwrap().1, "127.0.0.1:5433:db:5432");
        assert!(route("D:0").is_none());
        assert!(route("L:1:*:2").is_none())
    }
}
