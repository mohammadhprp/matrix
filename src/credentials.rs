use crate::{
    app::{Draft, State},
    hosts::{action, card, grid, tile},
    icons::*,
    session,
    ui::*,
};
use rune::{Align, El, SecretInput, TextEdit, TextStyle, Tx, col, row, secret_input, text_input};
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use zeroize::{Zeroize, Zeroizing};

const SERVICE: &str = "com.github.mohammadhprp.matrix.credential";
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Credential {
    pub id: u64,
    pub name: String,
    pub user: String,
    pub key: bool,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Secret {
    pub password: String,
    pub private_key: String,
}
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SyncedSecret {
    pub id: u64,
    pub secret: Secret,
}
impl Drop for Secret {
    fn drop(&mut self) {
        self.password.zeroize();
        self.private_key.zeroize()
    }
}
impl Secret {
    pub fn valid(&self, key: bool) -> bool {
        !self.password.contains(['\0', '\r', '\n'])
            && self.password.len() <= 4096
            && if key {
                self.private_key.starts_with("-----BEGIN ")
                    && self.private_key.contains("PRIVATE KEY-----")
                    && self.private_key.len() <= 65536
            } else {
                self.private_key.is_empty() && !self.password.is_empty()
            }
    }
}
pub fn read(id: u64) -> Result<Secret> {
    let data = Zeroizing::new(
        get_generic_password(SERVICE, &id.to_string())
            .map_err(|_| "Keychain unavailable · Check access or restore credentials")?,
    );
    serde_json::from_slice(&data).map_err(|_| "Invalid Keychain item")
}
pub fn write(id: u64, secret: &Secret) -> Result<()> {
    let payload = Zeroizing::new(serde_json::to_vec(secret).map_err(|_| "Invalid credential")?);
    set_generic_password(SERVICE, &id.to_string(), &payload)
        .map_err(|_| "Could not save to macOS Keychain")
}
pub fn remove(id: u64) -> Result<()> {
    delete_generic_password(SERVICE, &id.to_string()).map_err(|_| "Could not remove Keychain item")
}
pub struct Editor {
    name: TextEdit,
    user: TextEdit,
    value: SecretInput,
    key: bool,
    file: Zeroizing<String>,
    existing: Option<u64>,
    deleting: bool,
}
fn edit(s: &mut State, key: bool, existing: Option<u64>) {
    let c = s.credentials.iter().find(|c| Some(c.id) == existing);
    s.secret_editor = Some(Editor {
        name: TextEdit::new(c.map_or("", |v| &v.name)),
        user: TextEdit::new(c.map_or("", |v| &v.user)),
        value: SecretInput::empty(),
        key,
        file: Zeroizing::new(String::new()),
        existing,
        deleting: false,
    });
    s.notice.clear();
}
fn import(s: &mut State, tx: &mut Tx) {
    if s.secret_editor.is_none() {
        return;
    }
    tx.open_files(
        rune::FileDialogOptions {
            title: "Import SSH private key".into(),
            ..Default::default()
        },
        |s: &mut State, result, _| {
            let Some(d) = s.secret_editor.as_mut().filter(|d| d.key) else {
                return;
            };
            let files = match result {
                Ok(Some(files)) => files,
                Ok(None) => return,
                Err(_) => {
                    s.notice = "Cannot open file picker".into();
                    return;
                }
            };
            let [path] = files.as_slice() else {
                s.notice = "Select one private key".into();
                return;
            };
            if !path
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= 65536)
            {
                s.notice = "Select a private key file up to 64 KB".into();
                return;
            }
            let Ok(contents) = std::fs::read_to_string(path) else {
                s.notice = "Cannot read key file".into();
                return;
            };
            d.file = Zeroizing::new(contents);
            if d.name.text.is_empty() {
                d.name = TextEdit::new(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string(),
                )
            }
            s.notice.clear();
        },
    )
}
pub fn save(s: &mut State) {
    if s.demo || s.db.is_none() || s.locked() {
        return;
    }
    let Some(d) = s.secret_editor.as_ref() else {
        return;
    };
    let name = d.name.text.trim();
    let user = d.user.text.trim();
    if name.is_empty()
        || s.credentials
            .iter()
            .any(|c| c.name == name && Some(c.id) != d.existing)
    {
        s.notice = "Choose a unique label".into();
        return;
    }
    if !crate::ssh::valid("host", user) {
        s.notice = "Invalid username".into();
        return;
    }
    let secret = Secret {
        password: d.value.expose_secret(str::to_owned),
        private_key: d.file.to_string(),
    };
    let change =
        d.existing.is_none() || !secret.private_key.is_empty() || !secret.password.is_empty();
    if change && !secret.valid(d.key) {
        s.notice = if d.key {
            "Choose a valid OpenSSH or PEM key"
        } else {
            "Enter a password"
        }
        .into();
        return;
    }
    let id = if change {
        crate::storage::id()
    } else {
        d.existing.unwrap()
    };
    let existing = d.existing;
    if change && d.key && crate::agent::Agent::load(&secret).is_err() {
        s.notice = "Check private key and passphrase".into();
        return;
    }
    if change && let Err(e) = write(id, &secret) {
        s.notice = e.into();
        return;
    }
    let old = s.credentials.clone();
    let hosts = s.hosts.clone();
    let item = Credential {
        id,
        name: name.into(),
        user: user.into(),
        key: d.key,
    };
    if let Some(i) = s.credentials.iter().position(|v| Some(v.id) == existing) {
        s.credentials[i] = item;
        for h in &mut s.hosts {
            if h.credential == existing {
                h.credential = Some(id)
            }
        }
    } else {
        s.credentials.push(item)
    }
    if !s.persist() {
        s.credentials = old;
        s.hosts = hosts;
        if change {
            let _ = remove(id);
        }
        return;
    }
    if let Some(old) = existing
        && old != id
        && remove(old).is_err()
    {
        s.notice = "Saved · Old item remains in macOS Keychain".into()
    }
    s.secret_editor = None;
    if let Some(d) = &mut s.draft {
        d.credential = Some(id);
        d.picking = false
    }
}
fn delete(s: &mut State) {
    let Some(d) = &mut s.secret_editor else {
        return;
    };
    let Some(id) = d.existing else { return };
    if !d.deleting {
        d.deleting = true;
        return;
    }
    if s.hosts.iter().any(|v| v.credential == Some(id)) {
        s.notice = "Unlink this credential from hosts before deleting".into();
        return;
    }
    let old = s.credentials.clone();
    s.credentials.retain(|v| v.id != id);
    if !s.persist() {
        s.credentials = old;
        return;
    }
    if let Err(e) = remove(id) {
        s.notice = e.into()
    }
    s.secret_editor = None;
}

pub fn picker(s: &State, d: &Draft) -> El {
    let name = s
        .credentials
        .iter()
        .find(|v| Some(v.id) == d.credential)
        .map_or("SSH agent or prompt", |v| v.name.as_str());
    let mut list = col().gap(6.).child(
        row()
            .h(34.)
            .items_center()
            .gap(6.)
            .px(8.)
            .radius(8.)
            .border(1., color(BORDER))
            .role("button")
            .label("Choose credential")
            .focusable(true)
            .hover_fill(color(GRAPHITE))
            .child(rune::icon(&KEY, 14.).color(color(SILVER)))
            .child(label(name).grow(1.).min_w(0.))
            .child(rune::icon(&DOWN, 14.).color(color(SILVER)))
            .on_press(|s: &mut State| {
                if let Some(d) = &mut s.draft {
                    d.picking = !d.picking
                }
            }),
    );
    if d.picking {
        for item in std::iter::once(None).chain(s.credentials.iter().map(Some)) {
            let id = item.map(|v| v.id);
            list = list.child(
                session::action(item.map_or("SSH agent or prompt", |c| &c.name))
                    .key(format!("pick-{id:?}"))
                    .on_press(move |s: &mut State| {
                        if let Some(d) = &mut s.draft {
                            d.credential = id;
                            d.picking = false;
                            if let Some(c) = s.credentials.iter().find(|c| Some(c.id) == id)
                                && !c.user.is_empty()
                            {
                                d.user = TextEdit::new(&c.user)
                            }
                        }
                    }),
            )
        }
        if !s.demo {
            list = list.child(
                row()
                    .key("create")
                    .gap(5.)
                    .child(
                        session::action("+ Password")
                            .on_press(|s: &mut State| edit(s, false, None)),
                    )
                    .child(session::action("+ Key").on_press(|s: &mut State| edit(s, true, None))),
            )
        }
    }
    list
}
pub fn editor(d: &Editor) -> El {
    let field = |name: &'static str, t: &TextEdit, get: fn(&mut Editor) -> &mut TextEdit| {
        col().gap(6.).child(meta(name)).child(
            text_input(t, TextStyle::new(13., 400.))
                .key(name)
                .label(name)
                .single_line()
                .align_y(Align::Center)
                .h(34.)
                .px(10.)
                .fill(color(WELL))
                .radius(8.)
                .color(color(WHITE))
                .on_edit(move |s: &mut State| get(s.secret_editor.as_mut().unwrap())),
        )
    };
    let title_text = match (d.key, d.existing.is_some()) {
        (true, false) => "New SSH key",
        (true, true) => "Key details",
        (false, false) => "New identity",
        (false, true) => "Identity details",
    };
    let password = if d.key {
        "Key passphrase · optional"
    } else {
        "Password"
    };
    col()
        .key("credential-editor")
        .w(304.)
        .px(16.)
        .py(16.)
        .gap(14.)
        .fill(color(PANEL))
        .border_sides([0., 0., 0., 1.], color(BORDER))
        .child(
            row()
                .items_center()
                .child(title(title_text))
                .child(space())
                .child(button("Close", &CLOSE).on_press(|s: &mut State| s.secret_editor = None)),
        )
        .child(field("Label", &d.name, |d| &mut d.name))
        .child(field("Username · optional", &d.user, |d| &mut d.user))
        .children(d.key.then(|| {
            session::action(if d.file.is_empty() {
                "Import private key file…"
            } else {
                "File selected · Replace…"
            })
            .key("file")
            .on_press(import)
        }))
        .child(
            col().gap(6.).child(meta(password)).child(
                secret_input(&d.value, TextStyle::new(13., 400.))
                    .key("credential-value")
                    .label(password)
                    .h(34.)
                    .px(10.)
                    .fill(color(WELL))
                    .color(color(WHITE))
                    .radius(8.)
                    .placeholder(
                        if d.existing.is_some() {
                            "Leave blank to keep existing"
                        } else {
                            password
                        },
                        color(SILVER),
                    )
                    .on_secret_edit(|s: &mut State| &mut s.secret_editor.as_mut().unwrap().value),
            ),
        )
        .child(meta("Stored in macOS Keychain."))
        .child(space())
        .children(d.existing.map(|_| {
            session::action(if d.deleting {
                "Confirm deletion"
            } else {
                "Delete"
            })
            .key("delete")
            .on_press(delete)
        }))
        .child(
            primary()
                .label("Save credential")
                .child(label("Save").color(color(IRON)))
                .on_press(save),
        )
}
pub fn view(s: &State, width: f32) -> El {
    let width = width - 48. - if s.secret_editor.is_some() { 304. } else { 0. };
    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .px(24.)
        .py(20.)
        .gap(14.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        });
    for (key, section) in [(true, "Keys"), (false, "Identities")] {
        let mut cards = Vec::new();
        for c in s.credentials.iter().filter(|c| c.key == key) {
            let id = c.id;
            cards.push(
                card(&c.name)
                    .key(format!("secret-{id}"))
                    .child(tile(if key { &KEY } else { &VAULT }, 0x214569))
                    .child(col().gap(3.).min_w(0.).child(label(&c.name)).child(meta(
                        if c.user.is_empty() {
                            if key { "SSH private key" } else { "Password" }
                        } else {
                            &c.user
                        },
                    )))
                    .on_press(move |s: &mut State| edit(s, key, Some(id))),
            )
        }
        for (i, c) in s
            .library
            .entries
            .iter()
            .enumerate()
            .filter(|(_, c)| c.section == section)
        {
            let name = c.name.clone();
            cards.push(
                card(&name)
                    .key(format!("label-{i}"))
                    .child(tile(&LOCK, GRAPHITE))
                    .child(
                        col()
                            .gap(3.)
                            .child(label(&name))
                            .child(meta("Label only · Add credential")),
                    )
                    .on_press(move |s: &mut State| {
                        edit(s, key, None);
                        s.secret_editor.as_mut().unwrap().name = TextEdit::new(&name)
                    }),
            )
        }
        body = body.child(title(section).key(section)).child(
            if cards.is_empty() {
                meta("No saved credentials")
            } else {
                grid(cards, core_columns(width), width)
            }
            .key(format!("{section}-grid")),
        );
    }
    row()
        .grow(1.)
        .min_w(0.)
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .child(
                    row()
                        .h(54.)
                        .items_center()
                        .px(12.)
                        .gap(8.)
                        .fill(color(PANEL))
                        .child(
                            action("New key", &PLUS, false, true)
                                .on_press(|s: &mut State| edit(s, true, None)),
                        )
                        .child(
                            action("New identity", &KEY, false, false)
                                .on_press(|s: &mut State| edit(s, false, None)),
                        ),
                )
                .child(body),
        )
        .children(s.secret_editor.as_ref().map(editor))
}
fn core_columns(width: f32) -> usize {
    crate::core::columns(width)
}

#[cfg(test)]
mod tests {
    use super::Secret;
    #[test]
    fn secret_validation_checks_kind_and_length() {
        let password = Secret {
            password: "correct horse battery staple".into(),
            private_key: String::new(),
        };
        assert!(password.valid(false));
        assert!(!password.valid(true));
        assert!(
            !Secret {
                password: "two\nlines".into(),
                private_key: String::new(),
            }
            .valid(false)
        );
        let key = Secret {
            password: String::new(),
            private_key:
                "-----BEGIN OPENSSH PRIVATE KEY-----\nfixture\n-----END OPENSSH PRIVATE KEY-----\n"
                    .into(),
        };
        assert!(key.valid(true));
        assert!(!key.valid(false));
        assert!(
            !Secret {
                password: String::new(),
                private_key: "not a private key".into(),
            }
            .valid(true)
        );
    }
}
