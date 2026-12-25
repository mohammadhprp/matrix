//! Read-only fingerprints from the default OpenSSH user trust file. This is
//! not a replacement for OpenSSH's complete effective host verification policy.
use crate::{app::State, icons::*, ui::*};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use ring::digest::{SHA256, digest};
use rune::{El, ScrollSpec, TextStyle, col, row, text_input};
use std::io::Read;

const MAX_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Default)]
pub struct KnownHosts {
    rows: Vec<HostKey>,
    status: String,
}

struct HostKey {
    host: String,
    algorithm: String,
    fingerprint: String,
    marker: String,
    line: usize,
}

fn parse(input: &str) -> Vec<HostKey> {
    input
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let mut words = line.split_whitespace();
            let first = words.next()?;
            if first.starts_with('#') {
                return None;
            }
            let (marker, host) = if first.starts_with('@') {
                if !matches!(first, "@revoked" | "@cert-authority") {
                    return None;
                }
                (first, words.next()?)
            } else {
                ("", first)
            };
            let algorithm = words.next()?;
            let encoded = words.next()?;
            let key = STANDARD.decode(encoded).ok()?;
            // SSH key blobs start with length-prefixed algorithm identifiers.
            let len = u32::from_be_bytes(key.get(..4)?.try_into().ok()?) as usize;
            let actual = key.get(4..4usize.checked_add(len)?)?;
            if actual != algorithm.as_bytes() || key.len() <= len + 4 {
                return None;
            }
            let fingerprint = format!(
                "SHA256:{}",
                STANDARD_NO_PAD.encode(digest(&SHA256, &key).as_ref())
            );
            Some(HostKey {
                host: if host.starts_with('|') {
                    format!("Hashed host · line {}", i + 1)
                } else {
                    host.into()
                },
                algorithm: algorithm.into(),
                fingerprint,
                marker: marker.trim_start_matches('@').into(),
                line: i + 1,
            })
        })
        .collect()
}

impl State {
    pub fn refresh_known_hosts(&mut self) {
        if self.demo || self.locked() {
            return;
        }
        let result = (|| {
            let home = std::env::home_dir().ok_or("Home folder unavailable")?;
            let file = std::fs::File::open(home.join(".ssh/known_hosts"))
                .map_err(|_| "No readable ~/.ssh/known_hosts file")?;
            if !file
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES)
            {
                return Err("Known-hosts file exceeds 4 MB or is not a regular file");
            }
            let mut input = String::new();
            file.take(MAX_BYTES + 1)
                .read_to_string(&mut input)
                .map_err(|_| "Cannot read known-hosts file")?;
            if input.len() as u64 > MAX_BYTES {
                return Err("Known-hosts file exceeds 4 MB");
            }
            Ok(parse(&input))
        })();
        self.library.known_hosts = match result {
            Ok(rows) => KnownHosts {
                status: format!("{} recorded keys · Default user trust file", rows.len()),
                rows,
            },
            Err(e) => KnownHosts {
                rows: vec![],
                status: e.into(),
            },
        };
    }
}

pub fn view(s: &State) -> El {
    let list = &s.library.known_hosts;
    let query = s.library.query.text.to_ascii_lowercase();
    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .px(20.)
        .py(16.)
        .gap(8.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    let matching: Vec<_> = list
        .rows
        .iter()
        .filter(|key| {
            format!(
                "{} {} {} {}",
                key.host, key.algorithm, key.marker, key.fingerprint
            )
            .to_ascii_lowercase()
            .contains(&query)
        })
        .collect();
    if matching.is_empty() {
        body = body.child(meta("No matching host keys"));
    }
    for key in matching.iter().take(200) {
        body = body.child(
            row()
                .key(format!("known-{}", key.line))
                .items_center()
                .gap(12.)
                .px(12.)
                .py(10.)
                .radius(8.)
                .fill(color(WELL))
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(5.)
                        .child(label(&key.host).min_w(0.))
                        .child(meta(&format!("{} · line {}", key.algorithm, key.line)))
                        .child(meta(&key.fingerprint).font(TextStyle::new(11., 400.).mono())),
                )
                .children((!key.marker.is_empty()).then(|| badge(&key.marker))),
        );
    }
    if matching.len() > 200 {
        body = body.child(meta(
            "Showing first 200 matches · Narrow the search to see more",
        ));
    }
    col().grow(1.).min_w(0.)
        .child(row().h(54.).items_center().px(12.).gap(8.).fill(color(PANEL))
            .child(title("Known Hosts"))
            .child(text_input(&s.library.query, TextStyle::new(13., 400.)).key("known-search")
                .label("Search trusted keys").single_line().h(32.).grow(1.).min_w(0.)
                .px(10.).radius(8.).fill(color(WELL)).color(color(WHITE))
                .placeholder("Search host or fingerprint…", color(SILVER))
                .on_edit(|s: &mut State| &mut s.library.query))
            .child(button("Refresh known hosts", &HISTORY).on_press(State::refresh_known_hosts)))
        .child(col().px(20.).pt(12.).gap(4.)
            .child(meta(&list.status))
            .child(meta("Read-only ~/.ssh/known_hosts · OpenSSH may use additional trust files and rules.")))
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fingerprint_matches_system_ssh_keygen() {
        let dir = tempfile::tempdir().unwrap();
        let private = dir.path().join("fixture-key");
        let status = std::process::Command::new("/usr/bin/ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(&private)
            .status()
            .unwrap();
        assert!(status.success());
        let public = private.with_extension("pub");
        let text = std::fs::read_to_string(&public).unwrap();
        let known = format!("192.0.2.10 {text}");
        let parsed = parse(&known);
        assert_eq!(parsed.len(), 1);
        let output = std::process::Command::new("/usr/bin/ssh-keygen")
            .args(["-l", "-f"])
            .arg(public)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout)
                .split_whitespace()
                .nth(1),
            Some(parsed[0].fingerprint.as_str())
        );
    }

    #[test]
    fn fingerprints_validate_type_and_preserve_markers_without_revealing_hashes() {
        let algorithm = "ssh-ed25519";
        let mut blob = (algorithm.len() as u32).to_be_bytes().to_vec();
        blob.extend_from_slice(algorithm.as_bytes());
        blob.extend_from_slice(&32u32.to_be_bytes());
        blob.extend_from_slice(&[42; 32]);
        let encoded = STANDARD.encode(&blob);
        let fixture = format!(
            "# comment\n192.0.2.10 {algorithm} {encoded}\n@revoked |1|fixture|salt {algorithm} {encoded}\nwrong ssh-rsa {encoded}\nmalformed {algorithm} invalid\n"
        );
        let keys = parse(&fixture);
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[0].host, "192.0.2.10");
        assert!(keys[0].fingerprint.starts_with("SHA256:"));
        assert_eq!(keys[0].fingerprint, keys[1].fingerprint);
        assert_eq!(keys[1].marker, "revoked");
        assert_eq!(keys[1].host, "Hashed host · line 3");
    }
}
