use crate::{
    app::{Draft, State},
    hosts::{action, card, grid, tile},
    icons::*,
    session,
    ui::*,
};
use rune::{
    Align, El, SecretInput, TextEdit, TextStyle, Tx, col, el, row, secret_input, text_input,
};
#[cfg(target_os = "macos")]
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};
use zeroize::{Zeroize, Zeroizing};

#[cfg(target_os = "macos")]
const SERVICE: &str = "com.github.mohammadhprp.matrix.credential";
pub type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Credential {
    pub id: u64,
    pub name: String,
    pub user: String,
    pub key: bool,
    #[serde(default)]
    pub key_type: String,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Identity {
    #[serde(default)]
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub credential: Option<u64>,
}

pub struct IdentityDraft {
    pub existing: Option<u64>,
    pub name: TextEdit,
    pub user: TextEdit,
    pub credential: Option<u64>,
    pub picking: Option<bool>,
    pub deleting: bool,
}

#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Secret {
    pub password: String,
    pub private_key: String,
    #[serde(default)]
    pub public_key: String,
}
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SyncedSecret {
    pub id: u64,
    pub secret: Secret,
}
impl Drop for Secret {
    fn drop(&mut self) {
        self.password.zeroize();
        self.private_key.zeroize();
        self.public_key.zeroize()
    }
}
pub fn key_type(public_key: &str) -> &'static str {
    let kind = public_key.split_whitespace().next().unwrap_or("");
    if kind == "ssh-ed25519" {
        "ED25519"
    } else if kind == "ssh-rsa" {
        "RSA"
    } else if kind.starts_with("ecdsa-sha2-") {
        "ECDSA"
    } else if kind.starts_with("sk-") {
        "FIDO"
    } else {
        "SSH"
    }
}
pub fn private_key_type(private_key: &str) -> &'static str {
    if private_key.contains("RSA PRIVATE KEY") {
        "RSA"
    } else if private_key.contains("EC PRIVATE KEY") {
        "ECDSA"
    } else {
        "SSH"
    }
}
fn valid_public_key(value: &str) -> bool {
    value.len() <= 16384
        && !value.contains(['\0', '\r', '\n'])
        && ["ssh-", "ecdsa-", "sk-ssh-", "sk-ecdsa-"]
            .iter()
            .any(|prefix| value.starts_with(prefix))
        && value.split_whitespace().count() >= 2
}
fn public_keys_match(a: &str, b: &str) -> bool {
    valid_public_key(a)
        && valid_public_key(b)
        && a.split_whitespace()
            .take(2)
            .eq(b.split_whitespace().take(2))
}
impl Secret {
    pub fn valid(&self, key: bool) -> bool {
        let public_ok = self.public_key.is_empty() || valid_public_key(&self.public_key);
        !self.password.contains(['\0', '\r', '\n'])
            && self.password.len() <= 4096
            && public_ok
            && if key {
                self.private_key.starts_with("-----BEGIN ")
                    && self.private_key.contains("PRIVATE KEY-----")
                    && self.private_key.len() <= 65536
            } else {
                self.private_key.is_empty()
                    && self.public_key.is_empty()
                    && !self.password.is_empty()
            }
    }
}
#[cfg(target_os = "macos")]
pub fn read(id: u64) -> Result<Secret> {
    let data = Zeroizing::new(
        get_generic_password(SERVICE, &id.to_string())
            .map_err(|_| "Keychain unavailable · Check access or restore credentials")?,
    );
    serde_json::from_slice(&data).map_err(|_| "Invalid Keychain item")
}
#[cfg(target_os = "macos")]
pub fn write(id: u64, secret: &Secret) -> Result<()> {
    let payload = Zeroizing::new(serde_json::to_vec(secret).map_err(|_| "Invalid credential")?);
    set_generic_password(SERVICE, &id.to_string(), &payload)
        .map_err(|_| "Could not save to macOS Keychain")
}
#[cfg(target_os = "macos")]
pub fn remove(id: u64) -> Result<()> {
    delete_generic_password(SERVICE, &id.to_string()).map_err(|_| "Could not remove Keychain item")
}
#[cfg(not(target_os = "macos"))]
pub fn read(_: u64) -> Result<Secret> {
    Err("Credentials require macOS Keychain")
}
#[cfg(not(target_os = "macos"))]
pub fn write(_: u64, _: &Secret) -> Result<()> {
    Err("Credentials require macOS Keychain")
}
#[cfg(not(target_os = "macos"))]
pub fn remove(_: u64) -> Result<()> {
    Err("Credentials require macOS Keychain")
}
pub struct Editor {
    name: TextEdit,
    user: TextEdit,
    value: SecretInput,
    key: bool,
    file: Zeroizing<String>,
    file_name: String,
    public_key: TextEdit,
    public_name: String,
    existing: Option<u64>,
    deleting: bool,
    attach_identity: bool,
}
pub fn edit_for_identity(s: &mut State, key: bool) {
    edit(s, key, None);
    if let Some(d) = s.secret_editor.as_mut() {
        d.attach_identity = true;
    }
}
pub fn edit(s: &mut State, key: bool, existing: Option<u64>) {
    let c = s.credentials.iter().find(|c| Some(c.id) == existing);
    s.secret_editor = Some(Editor {
        name: TextEdit::new(c.map_or("", |v| &v.name)),
        user: TextEdit::new(c.map_or("", |v| &v.user)),
        value: SecretInput::empty(),
        key,
        file: Zeroizing::new(String::new()),
        file_name: String::new(),
        public_key: TextEdit::new(""),
        public_name: String::new(),
        existing,
        deleting: false,
        attach_identity: false,
    });
    if let Some(d) = &mut s.draft {
        d.picking = None
    }
    if let Some(i) = &mut s.identity_editor {
        i.picking = None
    }
    s.library.editor = None;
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
            d.file_name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if d.name.text.is_empty() {
                d.name = TextEdit::new(d.file_name.clone())
            }
            s.notice.clear();
        },
    )
}
fn import_public(s: &mut State, tx: &mut Tx) {
    if s.secret_editor.is_none() {
        return;
    }
    tx.open_files(
        rune::FileDialogOptions {
            title: "Import SSH public key".into(),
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
                s.notice = "Select one public key".into();
                return;
            };
            if !path
                .metadata()
                .is_ok_and(|m| m.is_file() && m.len() <= 16384)
            {
                s.notice = "Select a public key file up to 16 KB".into();
                return;
            }
            let Ok(contents) = std::fs::read_to_string(path) else {
                s.notice = "Cannot read public key".into();
                return;
            };
            let line = contents.trim().to_string();
            if !valid_public_key(&line) || line.contains("PRIVATE KEY") {
                s.notice = "Choose an OpenSSH public key line".into();
                return;
            }
            d.public_key = TextEdit::new(&line);
            d.public_name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            s.notice.clear();
        },
    )
}
pub fn save(s: &mut State) {
    if s.locked() || (!s.demo && s.db.is_none()) {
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
    let mut secret = Secret {
        password: d.value.expose_secret(str::to_owned),
        private_key: d.file.to_string(),
        public_key: d.public_key.text.trim().to_string(),
    };
    let existing = d.existing;
    let replacing_private = !secret.private_key.is_empty();
    let changing_password = !secret.password.is_empty();
    let linking_public = d.key && !secret.public_key.is_empty();
    let change = existing.is_none() || replacing_private || changing_password || linking_public;
    if d.key
        && !replacing_private
        && !changing_password
        && linking_public
        && let Some(old) = existing
    {
        match read(old) {
            Ok(old) => {
                secret.private_key = old.private_key.clone();
                secret.password = old.password.clone();
            }
            Err(e) => {
                s.notice = e.into();
                return;
            }
        }
    }
    if change && !secret.valid(d.key) {
        s.notice = if d.key {
            "Choose a valid OpenSSH or PEM key"
        } else {
            "Enter a password"
        }
        .into();
        return;
    }
    if change && d.key && !s.demo {
        match crate::agent::Agent::load(&secret) {
            Ok(agent) => {
                let Some(public) = agent.public_key() else {
                    s.notice = "Cannot derive the SSH public key".into();
                    return;
                };
                if !secret.public_key.is_empty() && !public_keys_match(&secret.public_key, &public)
                {
                    s.notice = "Public key does not match the private key".into();
                    return;
                }
                if secret.public_key.is_empty() {
                    secret.public_key = public;
                }
            }
            Err(_) => {
                s.notice = "Check private key and passphrase".into();
                return;
            }
        }
    }
    let id = if change {
        crate::storage::id()
    } else {
        existing.unwrap()
    };
    if change
        && !s.demo
        && let Err(e) = write(id, &secret)
    {
        s.notice = e.into();
        return;
    }
    let old = s.credentials.clone();
    let hosts = s.hosts.clone();
    let identities = s.identities.clone();
    let attach_identity = d.attach_identity;
    let previous_type = existing
        .and_then(|id| s.credentials.iter().find(|c| c.id == id))
        .map(|c| c.key_type.clone())
        .unwrap_or_default();
    let item = Credential {
        id,
        name: name.into(),
        user: user.into(),
        key: d.key,
        key_type: if !d.key {
            String::new()
        } else if !change {
            previous_type
        } else if !secret.public_key.is_empty() {
            key_type(&secret.public_key).into()
        } else if !secret.private_key.is_empty() {
            private_key_type(&secret.private_key).into()
        } else {
            previous_type
        },
    };
    if let Some(i) = s.credentials.iter().position(|v| Some(v.id) == existing) {
        s.credentials[i] = item;
        for h in &mut s.hosts {
            if h.credential == existing {
                h.credential = Some(id)
            }
        }
        for i in &mut s.identities {
            if i.credential == existing {
                i.credential = Some(id)
            }
        }
    } else {
        s.credentials.push(item)
    }
    if !s.persist() {
        s.credentials = old;
        s.hosts = hosts;
        s.identities = identities;
        if change && !s.demo {
            let _ = remove(id);
        }
        return;
    }
    if !s.demo
        && let Some(old) = existing
        && old != id
        && remove(old).is_err()
    {
        s.notice = "Saved · Old item remains in macOS Keychain".into()
    }
    s.secret_editor = None;
    if attach_identity {
        if let Some(i) = &mut s.identity_editor {
            i.credential = Some(id);
            let user = s
                .credentials
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.user.clone())
                .unwrap_or_default();
            if i.user.text.is_empty() && !user.is_empty() {
                i.user = TextEdit::new(&user);
            }
            i.picking = None;
        }
    } else if let Some(d) = &mut s.draft {
        d.credential = Some(id);
        d.picking = None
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
    if s.hosts.iter().any(|v| v.credential == Some(id))
        || s.identities.iter().any(|v| v.credential == Some(id))
    {
        s.notice = "Unlink this credential from hosts or identities before deleting".into();
        return;
    }
    let old = s.credentials.clone();
    s.credentials.retain(|v| v.id != id);
    if !s.persist() {
        s.credentials = old;
        return;
    }
    if !s.demo
        && let Err(e) = remove(id)
    {
        s.notice = e.into()
    }
    s.secret_editor = None;
}

fn credential_row(s: &State, d: &Draft, key: bool) -> El {
    let linked = d
        .credential
        .and_then(|id| s.credentials.iter().find(|c| c.id == id))
        .filter(|c| c.key == key);
    let open = d.picking == Some(key);
    let (value, muted, help) = match linked {
        Some(c) if key => (c.name.clone(), false, c.name.clone()),
        Some(c) => (
            "••••••••".to_string(),
            false,
            format!("{} · Stored in macOS Keychain", c.name),
        ),
        None if key => (
            "SSH key".to_string(),
            true,
            "Choose or add an SSH key".into(),
        ),
        None => (
            "Password".to_string(),
            true,
            "Choose or add a password".into(),
        ),
    };
    let mut row = row()
        .key(if key { "key-row" } else { "password-row" })
        .role("button")
        .label(if key { "SSH key" } else { "Password" })
        .help(help)
        .focusable(true)
        .h(38.)
        .items_center()
        .gap(10.)
        .px(10.)
        .radius(8.)
        .fill(color(if open { GRAPHITE } else { WELL }))
        .border(1., color(if open { BORDER } else { GRAPHITE }))
        .hover_fill(color(GRAPHITE))
        .child(rune::icon(if key { &KEY } else { &LOCK }, 15.).color(color(SILVER)))
        .child(
            label(&value)
                .grow(1.)
                .min_w(0.)
                .color(color(if muted { SILVER } else { WHITE })),
        );
    if key {
        if linked.is_some() {
            row = row.child(
                el().key("key-clear")
                    .role("button")
                    .label("Clear SSH key")
                    .help("Clear SSH key")
                    .focusable(true)
                    .size(24., 24.)
                    .center()
                    .radius(6.)
                    .hover_fill(color(SLATE))
                    .child(rune::icon(&CLOSE, 12.).color(color(SILVER)))
                    .on_press(|s: &mut State| {
                        if let Some(d) = &mut s.draft {
                            d.credential = None;
                            d.picking = None;
                        }
                    }),
            );
        } else {
            row = row.child(rune::icon(if open { &UP } else { &DOWN }, 14.).color(color(SILVER)));
        }
    } else if linked.is_some() {
        row = row.child(rune::icon(if open { &UP } else { &EYE_OFF }, 14.).color(color(SILVER)));
    } else {
        row = row.child(rune::icon(if open { &UP } else { &DOWN }, 14.).color(color(SILVER)));
    }
    row.on_press(move |s: &mut State| {
        if let Some(d) = &mut s.draft {
            d.picking = if d.picking == Some(key) {
                None
            } else {
                Some(key)
            }
        }
    })
}

fn menu(s: &State, d: &Draft, key: bool) -> El {
    let mut list = col()
        .gap(3.)
        .px(5.)
        .py(5.)
        .radius(10.)
        .fill(color(PANEL))
        .border(1., color(BORDER))
        .max_h(232.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        });
    let matching: Vec<_> = s.credentials.iter().filter(|c| c.key == key).collect();
    if matching.is_empty() {
        list = list.child(
            meta(if key {
                "No saved SSH keys"
            } else {
                "No saved passwords"
            })
            .px(6.)
            .py(6.),
        );
    }
    for c in matching {
        let id = c.id;
        let user = c.user.clone();
        let selected = d.credential == Some(id);
        let detail = if key && !c.key_type.is_empty() {
            format!("Type {}", c.key_type)
        } else if !c.user.is_empty() {
            c.user.clone()
        } else {
            String::new()
        };
        list = list.child(
            row()
                .key(format!("pick-{id}"))
                .role("button")
                .label(c.name.clone())
                .focusable(true)
                .h(34.)
                .items_center()
                .gap(8.)
                .px(8.)
                .radius(7.)
                .fill(color(if selected { GRAPHITE } else { PANEL }))
                .hover_fill(color(GRAPHITE))
                .child(rune::icon(if key { &KEY } else { &LOCK }, 14.).color(color(SILVER)))
                .child(label(&c.name).grow(1.).min_w(0.))
                .children((!detail.is_empty()).then(|| meta(&detail)))
                .children(selected.then(|| rune::icon(&CHECK, 14.).color(color(0x4ade80))))
                .on_press(move |s: &mut State| {
                    if let Some(d) = &mut s.draft {
                        d.credential = Some(id);
                        d.picking = None;
                        if !user.is_empty() {
                            d.user = TextEdit::new(&user)
                        }
                    }
                }),
        );
    }
    list = list.child(
        row()
            .key("create")
            .gap(6.)
            .pt(4.)
            .child(
                session::action(if key {
                    "+ Add SSH key"
                } else {
                    "+ Add password"
                })
                .grow(1.)
                .on_press(move |s: &mut State| edit(s, key, None)),
            )
            .children((!key && d.credential.is_some()).then(|| {
                session::action("Remove")
                    .key("clear")
                    .on_press(move |s: &mut State| {
                        if let Some(d) = &mut s.draft {
                            d.credential = None;
                            d.picking = None
                        }
                    })
            })),
    );
    list
}

pub fn picker(s: &State, d: &Draft) -> El {
    let mut list = col().gap(6.);
    list = list
        .child(meta("Password"))
        .child(credential_row(s, d, false));
    if d.picking == Some(false) {
        list = list.child(menu(s, d, false).key("password-menu"));
    }
    list = list
        .child(meta("SSH key"))
        .child(credential_row(s, d, true));
    if d.picking == Some(true) {
        list = list.child(menu(s, d, true).key("key-menu"));
    }
    list
}

pub fn edit_identity(s: &mut State, existing: Option<u64>) {
    let item = s.identities.iter().find(|i| Some(i.id) == existing);
    s.identity_editor = Some(IdentityDraft {
        existing,
        name: TextEdit::new(item.map_or("", |v| &v.name)),
        user: TextEdit::new(item.map_or("", |v| &v.user)),
        credential: item.and_then(|v| v.credential),
        picking: None,
        deleting: false,
    });
    s.secret_editor = None;
    s.draft = None;
    s.library.editor = None;
    s.notice.clear();
}

pub fn identity_save(s: &mut State) {
    let Some(d) = s.identity_draft() else {
        return;
    };
    let name = d.name.trim().to_owned();
    let user = d.user.trim().to_owned();
    if name.is_empty() {
        s.notice = "Enter an identity label".into();
        return;
    }
    if s.identities
        .iter()
        .any(|i| i.name == name && Some(i.id) != d.existing)
    {
        s.notice = "Choose a unique identity label".into();
        return;
    }
    if !user.is_empty() && !crate::ssh::valid("host", &user) {
        s.notice = "Invalid username".into();
        return;
    }
    if d.credential
        .is_some_and(|id| !s.credentials.iter().any(|c| c.id == id))
    {
        s.notice = "Choose a saved key or password".into();
        return;
    }
    let old = s.identities.clone();
    let item = Identity {
        id: d.existing.unwrap_or_else(crate::storage::id),
        name,
        user,
        credential: d.credential,
    };
    if let Some(i) = s.identities.iter().position(|v| Some(v.id) == d.existing) {
        s.identities[i] = item;
    } else {
        s.identities.push(item);
    }
    if !s.persist() {
        s.identities = old;
        return;
    }
    s.identity_editor = None;
}

pub fn identity_delete(s: &mut State) {
    let Some(d) = &mut s.identity_editor else {
        return;
    };
    let Some(id) = d.existing else { return };
    if !d.deleting {
        d.deleting = true;
        return;
    }
    let old = s.identities.clone();
    s.identities.retain(|i| i.id != id);
    if !s.persist() {
        s.identities = old;
        return;
    }
    s.identity_editor = None;
}

impl State {
    fn identity_draft(&self) -> Option<IdentityFields> {
        self.identity_editor.as_ref().map(|d| IdentityFields {
            existing: d.existing,
            name: d.name.text.clone(),
            user: d.user.text.clone(),
            credential: d.credential,
        })
    }
}
struct IdentityFields {
    existing: Option<u64>,
    name: String,
    user: String,
    credential: Option<u64>,
}

fn identity_credential_row(s: &State, d: &IdentityDraft, key: bool) -> El {
    let linked = d
        .credential
        .and_then(|id| s.credentials.iter().find(|c| c.id == id))
        .filter(|c| c.key == key);
    let open = d.picking == Some(key);
    let (value, muted, help) = match linked {
        Some(c) if key => (c.name.clone(), false, c.name.clone()),
        Some(c) => (
            "••••••••".to_string(),
            false,
            format!("{} · Stored in macOS Keychain", c.name),
        ),
        None if key => ("SSH key".to_string(), true, "Choose an SSH key".into()),
        None => ("Password".to_string(), true, "Choose a password".into()),
    };
    let mut row = row()
        .key(if key {
            "identity-key-row"
        } else {
            "identity-password-row"
        })
        .role("button")
        .label(if key { "SSH key" } else { "Password" })
        .help(help)
        .focusable(true)
        .h(38.)
        .items_center()
        .gap(10.)
        .px(10.)
        .radius(8.)
        .fill(color(if open { GRAPHITE } else { WELL }))
        .border(1., color(if open { BORDER } else { GRAPHITE }))
        .hover_fill(color(GRAPHITE))
        .child(rune::icon(if key { &KEY } else { &LOCK }, 15.).color(color(SILVER)))
        .child(
            label(&value)
                .grow(1.)
                .min_w(0.)
                .color(color(if muted { SILVER } else { WHITE })),
        );
    if key && linked.is_some() {
        row = row.child(
            el().key("identity-key-clear")
                .role("button")
                .label("Clear credential")
                .focusable(true)
                .size(24., 24.)
                .center()
                .radius(6.)
                .hover_fill(color(SLATE))
                .child(rune::icon(&CLOSE, 12.).color(color(SILVER)))
                .on_press(|s: &mut State| {
                    if let Some(d) = &mut s.identity_editor {
                        d.credential = None;
                        d.picking = None;
                    }
                }),
        );
    } else if !key && linked.is_some() {
        row = row.child(rune::icon(if open { &UP } else { &EYE_OFF }, 14.).color(color(SILVER)));
    } else {
        row = row.child(rune::icon(if open { &UP } else { &DOWN }, 14.).color(color(SILVER)));
    }
    row.on_press(move |s: &mut State| {
        if let Some(d) = &mut s.identity_editor {
            d.picking = if d.picking == Some(key) {
                None
            } else {
                Some(key)
            }
        }
    })
}

fn identity_menu(s: &State, d: &IdentityDraft, key: bool) -> El {
    let mut list = col()
        .gap(3.)
        .px(5.)
        .py(5.)
        .radius(10.)
        .fill(color(PANEL))
        .border(1., color(BORDER))
        .max_h(220.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        });
    let matching: Vec<_> = s.credentials.iter().filter(|c| c.key == key).collect();
    if matching.is_empty() {
        list = list.child(
            meta(if key {
                "No saved SSH keys"
            } else {
                "No saved passwords"
            })
            .px(6.)
            .py(6.),
        );
    }
    for c in matching {
        let id = c.id;
        let user = c.user.clone();
        let selected = d.credential == Some(id);
        let detail = if key && !c.key_type.is_empty() {
            format!("Type {}", c.key_type)
        } else {
            c.user.clone()
        };
        list = list.child(
            row()
                .key(format!("identity-pick-{id}"))
                .role("button")
                .label(c.name.clone())
                .focusable(true)
                .h(34.)
                .items_center()
                .gap(8.)
                .px(8.)
                .radius(7.)
                .fill(color(if selected { GRAPHITE } else { PANEL }))
                .hover_fill(color(GRAPHITE))
                .child(rune::icon(if key { &KEY } else { &LOCK }, 14.).color(color(SILVER)))
                .child(label(&c.name).grow(1.).min_w(0.))
                .children((!detail.is_empty()).then(|| meta(&detail)))
                .children(selected.then(|| rune::icon(&CHECK, 14.).color(color(0x4ade80))))
                .on_press(move |s: &mut State| {
                    if let Some(d) = &mut s.identity_editor {
                        d.credential = Some(id);
                        d.picking = None;
                        if d.user.text.is_empty() && !user.is_empty() {
                            d.user = TextEdit::new(&user)
                        }
                    }
                }),
        );
    }
    list = list.child(
        row().key("identity-create").pt(4.).child(
            session::action(if key {
                "+ Add SSH key"
            } else {
                "+ Add password"
            })
            .grow(1.)
            .on_press(move |s: &mut State| edit_for_identity(s, key)),
        ),
    );
    list
}

fn identity_editor(s: &State, d: &IdentityDraft) -> El {
    let field = |name: &'static str, t: &TextEdit, key: &'static str| {
        col().gap(6.).child(meta(name)).child(
            text_input(t, TextStyle::new(13., 400.))
                .key(key)
                .label(name)
                .single_line()
                .align_y(Align::Center)
                .h(36.)
                .px(10.)
                .radius(8.)
                .border(1., color(BORDER))
                .fill(color(WELL))
                .color(color(WHITE))
                .on_edit(move |s: &mut State| -> &mut TextEdit {
                    let d = s.identity_editor.as_mut().unwrap();
                    if key == "identity-name" {
                        &mut d.name
                    } else {
                        &mut d.user
                    }
                }),
        )
    };
    let mut fields = col()
        .key("identity-fields")
        .grow(1.)
        .min_h(0.)
        .gap(12.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        })
        .child(
            row()
                .gap(10.)
                .items_center()
                .child(tile(&ID_CARD, 0x214569))
                .child(
                    col().grow(1.).min_w(0.).child(
                        text_input(&d.name, TextStyle::new(13., 500.))
                            .key("identity-name")
                            .label("Identity label")
                            .single_line()
                            .align_y(Align::Center)
                            .h(38.)
                            .px(10.)
                            .radius(8.)
                            .border(1., color(BORDER))
                            .fill(color(WELL))
                            .color(color(WHITE))
                            .placeholder("Identity label", color(SILVER))
                            .on_edit(|s: &mut State| &mut s.identity_editor.as_mut().unwrap().name),
                    ),
                ),
        )
        .child(field("Username", &d.user, "identity-user"))
        .child(
            col()
                .gap(6.)
                .child(meta("SSH key"))
                .child(identity_credential_row(s, d, true))
                .children(
                    (d.picking == Some(true))
                        .then(|| identity_menu(s, d, true).key("identity-key-menu")),
                ),
        )
        .child(
            col()
                .gap(6.)
                .child(meta("Password"))
                .child(identity_credential_row(s, d, false))
                .children(
                    (d.picking == Some(false))
                        .then(|| identity_menu(s, d, false).key("identity-password-menu")),
                ),
        )
        .child(meta("Stored in macOS Keychain · Synced when enabled."));
    let panel = col()
        .key("identity-editor")
        .w(348.)
        .h_full()
        .px(16.)
        .py(16.)
        .gap(14.)
        .fill(color(PANEL))
        .border_sides([0., 0., 0., 1.], color(BORDER))
        .child(
            row()
                .items_center()
                .child(title(if d.existing.is_some() {
                    "Edit Identity"
                } else {
                    "New Identity"
                }))
                .child(space())
                .child(button("Close", &CLOSE).on_press(|s: &mut State| s.identity_editor = None)),
        );
    if d.existing.is_some() {
        fields = fields.child(
            session::action(if d.deleting {
                "Confirm deletion"
            } else {
                "Delete"
            })
            .key("identity-delete")
            .on_press(identity_delete),
        );
    }
    panel.child(fields).child(
        primary()
            .label("Save")
            .child(label("Save").color(color(IRON)))
            .on_press(|s: &mut State| identity_save(s)),
    )
}

pub fn editor(d: &Editor) -> El {
    let field = |name: &'static str, t: &TextEdit, get: fn(&mut Editor) -> &mut TextEdit| {
        col().gap(6.).child(meta(name)).child(
            text_input(t, TextStyle::new(13., 400.))
                .key(name)
                .label(name)
                .single_line()
                .align_y(Align::Center)
                .h(36.)
                .px(10.)
                .radius(8.)
                .border(1., color(BORDER))
                .fill(color(WELL))
                .color(color(WHITE))
                .on_edit(move |s: &mut State| get(s.secret_editor.as_mut().unwrap())),
        )
    };
    let title_text = match (d.key, d.existing.is_some()) {
        (true, false) => "New Key",
        (true, true) => "Edit Key",
        (false, false) => "New Password",
        (false, true) => "Edit Password",
    };
    let passphrase = if d.key {
        "Passphrase · optional"
    } else {
        "Password"
    };
    let mut fields = col()
        .key("credential-fields")
        .grow(1.)
        .min_h(0.)
        .gap(12.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        })
        .child(field("Label", &d.name, |d| &mut d.name))
        .child(field("Username · optional", &d.user, |d| &mut d.user));
    if d.key {
        fields = fields
            .child(
                col().gap(6.).child(meta("Private key")).child(
                    col()
                        .gap(6.)
                        .px(10.)
                        .py(10.)
                        .radius(8.)
                        .border(1., color(BORDER))
                        .fill(color(WELL))
                        .child(
                            session::action(if d.file_name.is_empty() {
                                "Choose private key file…"
                            } else {
                                "Private key selected · Replace…"
                            })
                            .key("file")
                            .on_press(import),
                        )
                        .children((!d.file_name.is_empty()).then(|| meta(&d.file_name)))
                        .child(meta(if d.existing.is_some() {
                            "Leave blank to keep the saved private key."
                        } else {
                            "OpenSSH or PEM · kept in macOS Keychain"
                        })),
                ),
            )
            .child(
                col()
                    .gap(6.)
                    .child(meta("Public key"))
                    .child(
                        text_input(&d.public_key, TextStyle::new(11., 400.))
                            .key("public-key")
                            .label("Public key")
                            .single_line()
                            .align_y(Align::Center)
                            .h(36.)
                            .px(10.)
                            .radius(8.)
                            .border(1., color(BORDER))
                            .fill(color(WELL))
                            .color(color(WHITE))
                            .placeholder(
                                "Paste public key · generated on save if blank",
                                color(SILVER),
                            )
                            .on_edit(|s: &mut State| {
                                &mut s.secret_editor.as_mut().unwrap().public_key
                            }),
                    )
                    .child(
                        row()
                            .items_center()
                            .gap(8.)
                            .child(
                                action("Import .pub…", &FILE, false, false)
                                    .key("public-file")
                                    .on_press(import_public),
                            )
                            .children((!d.public_name.is_empty()).then(|| meta(&d.public_name))),
                    ),
            );
    }
    fields = fields.child(
        col().gap(6.).child(meta(passphrase)).child(
            secret_input(&d.value, TextStyle::new(13., 400.))
                .key("credential-value")
                .label(passphrase)
                .h(36.)
                .px(10.)
                .radius(8.)
                .border(1., color(BORDER))
                .fill(color(WELL))
                .color(color(WHITE))
                .placeholder(
                    if d.existing.is_some() {
                        "Leave blank to keep existing"
                    } else if d.key {
                        "Optional key passphrase"
                    } else {
                        "Enter password"
                    },
                    color(SILVER),
                )
                .on_secret_edit(|s: &mut State| &mut s.secret_editor.as_mut().unwrap().value),
        ),
    );
    let mut panel = col()
        .key("credential-editor")
        .w(348.)
        .h_full()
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
        .child(meta("Stored in macOS Keychain · Synced when enabled."));
    if d.existing.is_some() {
        fields = fields.child(
            session::action(if d.deleting {
                "Confirm deletion"
            } else {
                "Delete"
            })
            .key("delete")
            .on_press(delete),
        );
    }
    let _ = &mut panel;
    panel.child(fields).child(
        primary()
            .label("Save")
            .child(label("Save").color(color(IRON)))
            .on_press(save),
    )
}

fn identity_subtitle(s: &State, item: &Identity) -> &'static str {
    match item
        .credential
        .and_then(|id| s.credentials.iter().find(|c| c.id == id))
    {
        Some(c) if c.key => "Auth key",
        Some(_) => "Password",
        None => "Identity",
    }
}

pub fn view(s: &State, width: f32) -> El {
    let drawer = s.secret_editor.is_some() || s.identity_editor.is_some();
    let width = width - 48. - if drawer { 348. } else { 0. };
    let cols = core_columns(width);
    let mut body = col()
        .grow(1.)
        .min_h(0.)
        .px(24.)
        .py(20.)
        .gap(14.)
        .scroll(rune::ScrollSpec {
            stick_bottom: false,
        });
    let mut keys = Vec::new();
    if s.secret_editor.is_some() || s.identity_editor.is_some() {
        // Drawers are rendered outside the scrolled page, so keep the list stable.
    }
    for c in s.credentials.iter().filter(|c| c.key) {
        let id = c.id;
        let title = if c.key_type.is_empty() {
            "Type SSH".to_string()
        } else {
            format!("Type {}", c.key_type)
        };
        keys.push(
            card(&c.name)
                .key(format!("secret-{id}"))
                .border(
                    1.,
                    color(
                        if s.secret_editor
                            .as_ref()
                            .is_some_and(|e| e.existing == Some(id))
                        {
                            BORDER
                        } else {
                            PANEL
                        },
                    ),
                )
                .child(tile(&KEY, 0x214569))
                .child(
                    col()
                        .gap(3.)
                        .min_w(0.)
                        .grow(1.)
                        .child(label(&c.name))
                        .child(meta(&title)),
                )
                .on_press(move |s: &mut State| edit(s, true, Some(id))),
        );
    }
    for (i, c) in s
        .library
        .entries
        .iter()
        .enumerate()
        .filter(|(_, c)| c.section == "Keys")
    {
        let name = c.name.clone();
        keys.push(
            card(&name)
                .key(format!("label-{i}"))
                .child(tile(&KEY, GRAPHITE))
                .child(
                    col()
                        .gap(3.)
                        .min_w(0.)
                        .child(label(&name))
                        .child(meta("Label only · Add key")),
                )
                .on_press(move |s: &mut State| {
                    edit(s, true, None);
                    s.secret_editor.as_mut().unwrap().name = TextEdit::new(&name)
                }),
        );
    }
    let mut identities = Vec::new();
    for item in &s.identities {
        let id = item.id;
        let subtitle = identity_subtitle(s, item);
        identities.push(
            card(&item.name)
                .key(format!("identity-{id}"))
                .border(
                    1.,
                    color(
                        if s.identity_editor
                            .as_ref()
                            .is_some_and(|e| e.existing == Some(id))
                        {
                            BORDER
                        } else {
                            PANEL
                        },
                    ),
                )
                .child(tile(&ID_CARD, 0x214569))
                .child(
                    col()
                        .gap(3.)
                        .min_w(0.)
                        .grow(1.)
                        .child(label(&item.name))
                        .children(
                            (!item.user.is_empty())
                                .then(|| meta(&format!("{} · {}", subtitle, item.user))),
                        )
                        .children(item.user.is_empty().then(|| meta(subtitle))),
                )
                .on_press(move |s: &mut State| edit_identity(s, Some(id))),
        );
    }
    for c in s.credentials.iter().filter(|c| !c.key) {
        let id = c.id;
        let detail = if c.user.is_empty() {
            "Password".to_string()
        } else {
            format!("Password · {}", c.user)
        };
        identities.push(
            card(&c.name)
                .key(format!("secret-{id}"))
                .border(
                    1.,
                    color(
                        if s.secret_editor
                            .as_ref()
                            .is_some_and(|e| e.existing == Some(id))
                        {
                            BORDER
                        } else {
                            PANEL
                        },
                    ),
                )
                .child(tile(&ID_CARD, 0x214569))
                .child(
                    col()
                        .gap(3.)
                        .min_w(0.)
                        .grow(1.)
                        .child(label(&c.name))
                        .child(meta(&detail)),
                )
                .on_press(move |s: &mut State| edit(s, false, Some(id))),
        );
    }
    for (i, c) in s
        .library
        .entries
        .iter()
        .enumerate()
        .filter(|(_, c)| c.section == "Identities")
    {
        let name = c.name.clone();
        identities.push(
            card(&name)
                .key(format!("label-{i}"))
                .child(tile(&LOCK, GRAPHITE))
                .child(
                    col()
                        .gap(3.)
                        .min_w(0.)
                        .child(label(&name))
                        .child(meta("Label only · Add credential")),
                )
                .on_press(move |s: &mut State| {
                    edit_identity(s, None);
                    s.identity_editor.as_mut().unwrap().name = TextEdit::new(&name)
                }),
        );
    }
    body = body
        .child(title("Keys").key("Keys"))
        .child(if keys.is_empty() {
            meta("No saved SSH keys").key("Keys-empty")
        } else {
            grid(keys, cols, width).key("Keys-grid")
        })
        .child(
            row()
                .items_center()
                .pt(8.)
                .child(title("Identities").key("Identities")),
        )
        .child(if identities.is_empty() {
            meta("No saved identities").key("Identities-empty")
        } else {
            grid(identities, cols, width).key("Identities-grid")
        });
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
                        .border_sides([0., 0., 1., 0.], color(SLATE))
                        .child(
                            action("New Key", &PLUS, false, true)
                                .key("new-key")
                                .on_press(|s: &mut State| edit(s, true, None)),
                        )
                        .child(
                            action("New Identity", &ID_CARD, false, false)
                                .key("new-identity")
                                .on_press(|s: &mut State| edit_identity(s, None)),
                        )
                        .child(space()),
                )
                .child(body),
        )
        .children(
            s.secret_editor
                .as_ref()
                .map(|d| editor(d).key("credential-editor-drawer")),
        )
        .children(
            s.secret_editor
                .is_none()
                .then_some(s.identity_editor.as_ref())
                .flatten()
                .map(|d| identity_editor(s, d).key("identity-drawer")),
        )
}
fn core_columns(width: f32) -> usize {
    crate::core::columns(width)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn disposable_keychain_round_trip() {
        // Opt-in only: the macOS preview job uses an isolated, disposable keychain.
        if std::env::var("MATRIX_TEST_KEYCHAIN").as_deref() != Ok("1") {
            return;
        }
        struct Cleanup(u64);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = remove(self.0);
            }
        }
        let id = crate::storage::id();
        let _cleanup = Cleanup(id);
        let original = Secret {
            password: "synthetic-fixture-secret".into(),
            private_key: String::new(),
            public_key: String::new(),
        };
        write(id, &original).unwrap();
        assert!(read(id).unwrap() == original);
        let rotated = Secret {
            password: "synthetic-fixture-rotated".into(),
            private_key: String::new(),
            public_key: String::new(),
        };
        write(id, &rotated).unwrap();
        assert!(read(id).unwrap() == rotated);
        remove(id).unwrap();
        assert!(read(id).is_err());
    }

    #[test]
    fn public_import_is_independent_of_private_key_and_matches_payload() {
        let public = "ssh-ed25519 AAAAFixture old";
        assert!(valid_public_key(public));
        assert!(public_keys_match(public, "ssh-ed25519 AAAAFixture new"));
        assert!(!public_keys_match(public, "ssh-ed25519 BBBBFixture old"));
        assert!(!valid_public_key("ssh-ed25519"));
        assert_eq!(
            private_key_type("-----BEGIN OPENSSH PRIVATE KEY-----"),
            "SSH"
        );
    }
    #[test]
    fn secret_validation_checks_kind_and_length() {
        let password = Secret {
            password: "correct horse battery staple".into(),
            private_key: String::new(),
            public_key: String::new(),
        };
        assert!(password.valid(false));
        assert!(!password.valid(true));
        assert!(
            !Secret {
                password: "two\nlines".into(),
                private_key: String::new(),
                public_key: String::new(),
            }
            .valid(false)
        );
        let key = Secret {
            password: String::new(),
            private_key:
                "-----BEGIN OPENSSH PRIVATE KEY-----\nfixture\n-----END OPENSSH PRIVATE KEY-----\n"
                    .into(),
            public_key: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIFixture fixture".into(),
        };
        assert!(key.valid(true));
        assert!(!key.valid(false));
        assert!(
            !Secret {
                password: String::new(),
                private_key: "not a private key".into(),
                public_key: String::new(),
            }
            .valid(true)
        );
    }
}
