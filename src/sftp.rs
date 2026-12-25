use crate::{app::State, hosts, icons::*, session, ssh::Destination, ui::*};
use rune::{Align, El, ScrollSpec, TextEdit, TextStyle, col, el, icon, row, text_input};
use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_link: bool,
    pub parent: bool,
    pub size: Option<u64>,
    pub modified: String,
    pub kind: String,
    pub mode: String,
}

pub struct Pane {
    pub path: String,
    pub entries: Vec<FileEntry>,
    pub selected: Option<usize>,
    pub loading: bool,
    pub error: String,
}

impl Pane {
    fn new(path: String) -> Self {
        Self {
            path,
            entries: vec![],
            selected: None,
            loading: false,
            error: String::new(),
        }
    }
    fn loading(path: String) -> Self {
        Self {
            path,
            entries: vec![],
            selected: None,
            loading: true,
            error: String::new(),
        }
    }
    fn demo_remote() -> Self {
        let path = "/home/demo".to_string();
        let mut pane = Self::new(path.clone());
        pane.entries = demo_entries(&path, true);
        pane
    }
    fn demo_remote_at(path: &str) -> Self {
        let mut pane = Self::new(path.to_string());
        pane.entries = demo_entries(path, true);
        pane
    }
}

pub struct Sftp {
    pub local: Pane,
    pub remote: Option<Pane>,
    pub host: Option<u64>,
    pub host_name: String,
    pub target: Option<Destination>,
    pub credential: Option<u64>,
    pub connecting: bool,
    pub busy: bool,
    pub status: String,
    pub logs: Vec<String>,
    pub local_filter: TextEdit,
    pub remote_filter: TextEdit,
    pub filter_local: bool,
    pub filter_remote: bool,
    pub actions_local: bool,
    pub picker: bool,
    pub demo: bool,
    pub home: String,
    local_history: Vec<String>,
    local_history_pos: usize,
    remote_history: Vec<String>,
    remote_history_pos: usize,
    generation: u64,
}

impl Sftp {
    pub fn demo_local() -> Self {
        let home = "/Users/demo".to_string();
        let mut local = Pane::new(home.clone());
        local.entries = demo_entries(&home, false);
        Self {
            local,
            remote: None,
            host: None,
            host_name: String::new(),
            target: None,
            credential: None,
            connecting: false,
            busy: false,
            status: String::new(),
            logs: vec![],
            local_filter: TextEdit::new(""),
            remote_filter: TextEdit::new(""),
            filter_local: false,
            filter_remote: false,
            actions_local: false,
            picker: false,
            demo: true,
            home: home.clone(),
            local_history: vec![home],
            local_history_pos: 0,
            remote_history: vec![],
            remote_history_pos: 0,
            generation: 0,
        }
    }
    pub fn local_home() -> Self {
        let home = std::env::home_dir()
            .unwrap_or_else(|| PathBuf::from("/"))
            .to_string_lossy()
            .to_string();
        let local = list_local(&home).unwrap_or_else(|_| {
            let mut pane = Pane::new("/".into());
            pane.entries = list_local("/").map_or_else(|_| vec![], |p| p.entries);
            pane
        });
        let path = local.path.clone();
        Self {
            local,
            remote: None,
            host: None,
            host_name: String::new(),
            target: None,
            credential: None,
            connecting: false,
            busy: false,
            status: String::new(),
            logs: vec![],
            local_filter: TextEdit::new(""),
            remote_filter: TextEdit::new(""),
            filter_local: false,
            filter_remote: false,
            actions_local: false,
            picker: false,
            demo: false,
            home: path.clone(),
            local_history: vec![path],
            local_history_pos: 0,
            remote_history: vec![],
            remote_history_pos: 0,
            generation: 0,
        }
    }
    fn update_local_history(&mut self, path: &str, push: bool) {
        if push {
            if self.local_history_pos + 1 < self.local_history.len() {
                self.local_history.truncate(self.local_history_pos + 1);
            }
            if self.local_history.last().map(String::as_str) != Some(path) {
                self.local_history.push(path.to_string());
            }
            self.local_history_pos = self.local_history.len().saturating_sub(1);
        } else if let Some(slot) = self.local_history.get_mut(self.local_history_pos) {
            *slot = path.to_string();
        } else {
            self.local_history = vec![path.to_string()];
            self.local_history_pos = 0;
        }
    }
    fn update_remote_history(&mut self, path: &str, push: bool) {
        if push {
            if self.remote_history_pos + 1 < self.remote_history.len() {
                self.remote_history.truncate(self.remote_history_pos + 1);
            }
            if self.remote_history.last().map(String::as_str) != Some(path) {
                self.remote_history.push(path.to_string());
            }
            self.remote_history_pos = self.remote_history.len().saturating_sub(1);
        } else if let Some(slot) = self.remote_history.get_mut(self.remote_history_pos) {
            *slot = path.to_string();
        } else {
            self.remote_history = vec![path.to_string()];
            self.remote_history_pos = 0;
        }
    }
}

fn demo_entries(path: &str, remote: bool) -> Vec<FileEntry> {
    let mut entries = vec![];
    if path != "/" {
        entries.push(FileEntry {
            name: "..".into(),
            path: parent_path(path),
            is_dir: true,
            is_link: false,
            parent: true,
            size: None,
            modified: String::new(),
            kind: "folder".into(),
            mode: "drwxr-xr-x".into(),
        });
    }
    let (folders, files): (&[&str], &[(&str, u64, &str)]) = if remote {
        (
            &["deploy", "logs", "releases", "shared"],
            &[
                ("README.md", 1840, "12/24/2026, 4:10 PM"),
                ("compose.yaml", 920, "12/23/2026, 9:30 AM"),
                ("env.example", 412, "12/22/2026, 2:05 PM"),
            ],
        )
    } else {
        (
            &["Documents", "Downloads", "Projects"],
            &[
                ("notes.txt", 1240, "12/25/2026, 9:00 AM"),
                ("config.yaml", 860, "12/24/2026, 6:15 PM"),
                ("README.md", 2140, "12/23/2026, 11:42 AM"),
            ],
        )
    };
    for name in folders {
        entries.push(FileEntry {
            name: (*name).into(),
            path: join_path(path, name),
            is_dir: true,
            is_link: false,
            parent: false,
            size: None,
            modified: "12/25/2026, 9:00 AM".into(),
            kind: "folder".into(),
            mode: "drwxr-xr-x".into(),
        });
    }
    for (name, size, modified) in files {
        entries.push(FileEntry {
            name: (*name).into(),
            path: join_path(path, name),
            is_dir: false,
            is_link: false,
            parent: false,
            size: Some(*size),
            modified: (*modified).into(),
            kind: "file".into(),
            mode: "-rw-r--r--".into(),
        });
    }
    entries
}

fn parent_path(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        return "/".into();
    }
    match trimmed.rfind('/') {
        Some(0) => "/".into(),
        Some(i) => trimmed[..i].into(),
        None => "/".into(),
    }
}

fn join_path(base: &str, name: &str) -> String {
    if base == "/" {
        format!("/{name}")
    } else {
        format!("{}/{}", base.trim_end_matches('/'), name)
    }
}

fn format_mode(mode: u32, is_dir: bool, is_link: bool) -> String {
    let mut out = String::with_capacity(10);
    out.push(if is_link {
        'l'
    } else if is_dir {
        'd'
    } else {
        '-'
    });
    for shift in [6, 3, 0] {
        let bits = (mode >> shift) & 7;
        out.push(if bits & 4 != 0 { 'r' } else { '-' });
        out.push(if bits & 2 != 0 { 'w' } else { '-' });
        out.push(if bits & 1 != 0 { 'x' } else { '-' });
    }
    out
}

fn format_size(size: u64) -> String {
    const KB: f64 = 1024.;
    const MB: f64 = KB * 1024.;
    const GB: f64 = MB * 1024.;
    let n = size as f64;
    if n < KB {
        format!("{size} B")
    } else if n < MB {
        format!("{:.1} KB", n / KB)
    } else if n < GB {
        format!("{:.1} MB", n / MB)
    } else {
        format!("{:.1} GB", n / GB)
    }
}

fn format_time(time: std::io::Result<SystemTime>) -> String {
    let Ok(time) = time else {
        return String::new();
    };
    let Ok(duration) = time.duration_since(UNIX_EPOCH) else {
        return String::new();
    };
    let seconds = duration.as_secs() as libc::time_t;
    // SAFETY: localtime_r writes into a caller-owned tm and strftime reads a NUL-terminated format.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&seconds, &mut tm).is_null() {
            return String::new();
        }
        let mut buf = [0u8; 64];
        let format = b"%m/%d/%Y, %-I:%M %p\0";
        let n = libc::strftime(
            buf.as_mut_ptr().cast(),
            buf.len(),
            format.as_ptr().cast(),
            &tm,
        );
        if n == 0 {
            String::new()
        } else {
            String::from_utf8_lossy(&buf[..n]).to_string()
        }
    }
}

fn list_local(path: &str) -> Result<Pane, String> {
    let dir = Path::new(path);
    let mut entries = vec![];
    if path != "/" {
        entries.push(FileEntry {
            name: "..".into(),
            path: parent_path(path),
            is_dir: true,
            is_link: false,
            parent: true,
            size: None,
            modified: String::new(),
            kind: "folder".into(),
            mode: "drwxr-xr-x".into(),
        });
    }
    let read = fs::read_dir(dir).map_err(|_| "Cannot read this folder".to_string())?;
    for item in read.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        let entry_path = item.path();
        let file_type = item
            .file_type()
            .map_err(|_| "Cannot inspect this folder".to_string())?;
        let meta = fs::symlink_metadata(&entry_path)
            .map_err(|_| "Cannot inspect this folder".to_string())?;
        let is_link = file_type.is_symlink();
        let is_dir = if is_link {
            fs::metadata(&entry_path).is_ok_and(|target| target.is_dir())
        } else {
            file_type.is_dir()
        };
        let mode = format_mode(meta.permissions().mode(), is_dir, is_link);
        entries.push(FileEntry {
            name,
            path: entry_path.to_string_lossy().to_string(),
            is_dir,
            is_link,
            parent: false,
            size: (!is_dir).then_some(meta.len()),
            modified: format_time(meta.modified()),
            kind: if is_link {
                "link".into()
            } else if is_dir {
                "folder".into()
            } else {
                "file".into()
            },
            mode,
        });
    }
    sort_entries(&mut entries);
    Ok(Pane {
        path: path.to_string(),
        entries,
        selected: None,
        loading: false,
        error: String::new(),
    })
}

fn sort_entries(entries: &mut [FileEntry]) {
    entries.sort_by(|a, b| {
        b.parent
            .cmp(&a.parent)
            .then_with(|| b.is_dir.cmp(&a.is_dir))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

fn quote(value: &str) -> Result<String, String> {
    if value.is_empty() || value.contains(['\n', '\r', '\0']) {
        return Err("Invalid path".into());
    }
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    Ok(out)
}

fn clean_error(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| {
            !line.is_empty()
                && !line.starts_with("sftp>")
                && !line.starts_with("Connected to")
                && !line.starts_with("Connection closed")
        })
        .unwrap_or("SFTP request failed");
    line.chars().take(180).collect()
}

fn run_sftp(dest: &Destination, credential: Option<u64>, commands: &str) -> Result<String, String> {
    let args = dest.sftp_batch_args().ok_or("Check destination")?;
    let mut cmd = Command::new("/usr/bin/sftp");
    cmd.args(&args)
        .env_remove("SSH_ASKPASS")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut auth =
        crate::agent::Auth::prepare_std(&mut cmd, credential).map_err(|e| e.to_string())?;
    let mut child = cmd
        .spawn()
        .map_err(|_| "Unable to start SFTP".to_string())?;
    auth.start(child.id(), true);
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(commands.as_bytes())
            .map_err(|_| "Unable to send SFTP command".to_string())?;
    }
    let output = child
        .wait_with_output()
        .map_err(|_| "SFTP request failed".to_string())?;
    drop(auth);
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !output.status.success() {
        let message = if stderr.trim().is_empty() {
            clean_error(&stdout)
        } else {
            clean_error(&stderr)
        };
        return Err(message);
    }
    Ok(stdout)
}

fn looks_like_ls_entry(line: &str) -> bool {
    let Some(mode) = line.split_whitespace().next() else {
        return false;
    };
    mode.len() >= 10 && mode.starts_with(['-', 'd', 'l', 'b', 'c', 'p', 's'])
}

fn parse_ls_line(line: &str) -> Option<FileEntry> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 9 {
        return None;
    }
    let mode = parts[0];
    if !looks_like_ls_entry(line) {
        return None;
    }
    let is_link = mode.starts_with('l');
    let is_dir = mode.starts_with('d');
    let size = parts[4].parse::<u64>().ok();
    let modified = format!("{} {} {}", parts[5], parts[6], parts[7]);
    let raw_name = parts[8..].join(" ");
    let name = if is_link {
        raw_name
            .split(" -> ")
            .next()
            .unwrap_or(&raw_name)
            .to_string()
    } else {
        raw_name
    };
    if name == "." || name == ".." || name.is_empty() {
        return None;
    }
    Some(FileEntry {
        name,
        path: String::new(),
        is_dir,
        is_link,
        parent: false,
        size: (!is_dir).then_some(size.unwrap_or(0)),
        modified,
        kind: if is_link {
            "link".into()
        } else if is_dir {
            "folder".into()
        } else {
            "file".into()
        },
        mode: mode.to_string(),
    })
}

fn parse_listing(out: &str, requested: Option<&str>) -> Result<(String, Vec<FileEntry>), String> {
    let mut cwd = requested.unwrap_or("").to_string();
    let mut entries = vec![];
    let mut saw_listing = false;
    for raw in out.lines() {
        let line = raw.trim_end_matches('\r').trim();
        if line.is_empty() || line.starts_with("sftp>") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("Remote working directory:") {
            cwd = rest.trim().to_string();
            continue;
        }
        if looks_like_ls_entry(line) {
            // `ls -la` always lists `.` and `..`, so an empty folder still produces entries.
            saw_listing = true;
        }
        if let Some(mut entry) = parse_ls_line(line) {
            entry.path = join_path(&cwd, &entry.name);
            entries.push(entry);
        }
    }
    if cwd.is_empty() {
        cwd = "/".into();
    }
    if !saw_listing {
        return Err("No SFTP listing returned".into());
    }
    for entry in &mut entries {
        entry.path = join_path(&cwd, &entry.name);
    }
    if cwd != "/" {
        entries.push(FileEntry {
            name: "..".into(),
            path: parent_path(&cwd),
            is_dir: true,
            is_link: false,
            parent: true,
            size: None,
            modified: String::new(),
            kind: "folder".into(),
            mode: "drwxr-xr-x".into(),
        });
    }
    sort_entries(&mut entries);
    Ok((cwd, entries))
}

fn list_remote(
    dest: &Destination,
    credential: Option<u64>,
    path: Option<&str>,
) -> Result<(String, Vec<FileEntry>), String> {
    let mut script = String::new();
    if let Some(path) = path {
        script.push_str("cd ");
        script.push_str(&quote(path)?);
        script.push('\n');
    }
    script.push_str("pwd\nls -la\n");
    let out = run_sftp(dest, credential, &script)?;
    parse_listing(&out, path)
}

impl State {
    pub fn sftp_connect_host(&mut self, i: usize) {
        let Some(host) = self.hosts.get(i) else {
            return;
        };
        let name = host.name.clone();
        let id = host.id;
        let credential = host.credential;
        let target = Destination::from_host(host);
        self.sftp_connect_target(name, Some(id), credential, target);
    }

    pub fn sftp_connect_target(
        &mut self,
        name: String,
        host_id: Option<u64>,
        credential: Option<u64>,
        target: Destination,
    ) {
        let demo = self.demo;
        self.sftp.host = host_id;
        self.sftp.host_name = name;
        self.sftp.target = Some(target.clone());
        self.sftp.credential = credential;
        self.sftp.picker = false;
        self.sftp.actions_local = false;
        self.sftp.filter_remote = false;
        self.sftp.remote_filter = TextEdit::new("");
        self.sftp.status = "Connecting…".into();
        self.sftp.logs.clear();
        self.sftp.generation = self.sftp.generation.wrapping_add(1);
        let generation = self.sftp.generation;
        self.sftp.remote = Some(Pane::loading(String::new()));
        self.sftp.connecting = true;
        self.sftp.busy = true;
        if demo {
            self.sftp.remote = Some(Pane::demo_remote());
            self.sftp.connecting = false;
            self.sftp.busy = false;
            self.sftp.status = "Simulated preview · no network connection".into();
            self.sftp.logs.push("Simulated SFTP session".into());
            self.sftp.remote_history = vec!["/home/demo".into()];
            self.sftp.remote_history_pos = 0;
            return;
        }
        let label = target.label();
        let Some(handle) = self.handle.clone() else {
            match list_remote(&target, credential, None) {
                Ok((path, entries)) => {
                    let mut pane = Pane::new(path.clone());
                    pane.entries = entries;
                    self.sftp.remote = Some(pane);
                    self.sftp.connecting = false;
                    self.sftp.busy = false;
                    self.sftp.status = format!("Connected · {label}");
                    self.sftp.remote_history = vec![path];
                    self.sftp.remote_history_pos = 0;
                }
                Err(e) => {
                    let mut pane = Pane::new(String::new());
                    pane.error = e.clone();
                    self.sftp.remote = Some(pane);
                    self.sftp.connecting = false;
                    self.sftp.busy = false;
                    self.sftp.status = e;
                }
            }
            return;
        };
        thread::spawn(move || {
            let result = list_remote(&target, credential, None);
            handle.update(move |s, _| {
                if s.sftp.generation != generation {
                    return;
                }
                s.sftp.connecting = false;
                s.sftp.busy = false;
                match result {
                    Ok((path, entries)) => {
                        let mut pane = Pane::new(path.clone());
                        pane.entries = entries;
                        s.sftp.remote = Some(pane);
                        s.sftp.status = format!("Connected · {label}");
                        s.sftp.logs.push(format!("Connected to {label}"));
                        s.sftp.remote_history = vec![path];
                        s.sftp.remote_history_pos = 0;
                    }
                    Err(e) => {
                        let mut pane = Pane::new(String::new());
                        pane.error = e.clone();
                        s.sftp.remote = Some(pane);
                        s.sftp.status = e.clone();
                        s.sftp.logs.push(e);
                    }
                }
            });
        });
    }

    pub fn sftp_disconnect(&mut self) {
        self.sftp.generation = self.sftp.generation.wrapping_add(1);
        self.sftp.remote = None;
        self.sftp.host = None;
        self.sftp.host_name.clear();
        self.sftp.target = None;
        self.sftp.credential = None;
        self.sftp.connecting = false;
        self.sftp.busy = false;
        self.sftp.picker = false;
        self.sftp.status.clear();
        self.sftp.remote_filter = TextEdit::new("");
        self.sftp.filter_remote = false;
        self.sftp.remote_history.clear();
        self.sftp.remote_history_pos = 0;
    }

    pub fn sftp_local_goto(&mut self, path: String, push_history: bool) {
        if self.sftp.demo {
            let mut pane = Pane::new(path.clone());
            pane.entries = demo_entries(&path, false);
            self.sftp.local = pane;
            self.sftp.update_local_history(&path, push_history);
            return;
        }
        match list_local(&path) {
            Ok(pane) => {
                let actual = pane.path.clone();
                self.sftp.local = pane;
                self.sftp.update_local_history(&actual, push_history);
            }
            Err(e) => {
                let mut pane = Pane::new(path);
                pane.error = e;
                self.sftp.local = pane;
            }
        }
    }

    pub fn sftp_local_refresh(&mut self) {
        let path = self.sftp.local.path.clone();
        self.sftp_local_goto(path, false);
    }

    pub fn sftp_local_up(&mut self) {
        let path = parent_path(&self.sftp.local.path);
        self.sftp_local_goto(path, true);
    }

    pub fn sftp_local_back(&mut self) {
        if self.sftp.local_history_pos > 0 {
            self.sftp.local_history_pos -= 1;
            let path = self.sftp.local_history[self.sftp.local_history_pos].clone();
            self.sftp_local_goto(path, false);
        }
    }

    pub fn sftp_local_forward(&mut self) {
        if self.sftp.local_history_pos + 1 < self.sftp.local_history.len() {
            self.sftp.local_history_pos += 1;
            let path = self.sftp.local_history[self.sftp.local_history_pos].clone();
            self.sftp_local_goto(path, false);
        }
    }

    pub fn sftp_local_open(&mut self, index: usize) {
        let Some(entry) = self.sftp.local.entries.get(index).cloned() else {
            return;
        };
        if entry.is_dir || entry.parent {
            self.sftp_local_goto(entry.path, true);
        } else {
            self.sftp.local.selected = Some(index);
        }
    }

    pub fn sftp_remote_goto(&mut self, path: String, push_history: bool) {
        let Some(target) = self.sftp.target.clone() else {
            return;
        };
        let credential = self.sftp.credential;
        if self.sftp.demo {
            let mut pane = Pane::demo_remote_at(&path);
            pane.path = path.clone();
            self.sftp.remote = Some(pane);
            self.sftp.connecting = false;
            self.sftp.busy = false;
            self.sftp.status = "Simulated preview · no network connection".into();
            self.sftp.update_remote_history(&path, push_history);
            return;
        }
        self.sftp.generation = self.sftp.generation.wrapping_add(1);
        let generation = self.sftp.generation;
        self.sftp.busy = true;
        let connected = format!("Connected · {}", target.label());
        if let Some(pane) = &mut self.sftp.remote {
            pane.loading = true;
            pane.error.clear();
        }
        let Some(handle) = self.handle.clone() else {
            match list_remote(&target, credential, Some(&path)) {
                Ok((cwd, entries)) => {
                    let mut pane = Pane::new(cwd.clone());
                    pane.entries = entries;
                    self.sftp.remote = Some(pane);
                    self.sftp.connecting = false;
                    self.sftp.busy = false;
                    self.sftp.status = connected;
                    self.sftp.update_remote_history(&cwd, push_history);
                }
                Err(e) => {
                    if let Some(pane) = &mut self.sftp.remote {
                        pane.loading = false;
                    }
                    self.sftp.connecting = false;
                    self.sftp.busy = false;
                    self.sftp.status = format!("Could not open folder · {e}");
                }
            }
            return;
        };
        thread::spawn(move || {
            let result = list_remote(&target, credential, Some(&path));
            handle.update(move |s, _| {
                if s.sftp.generation != generation {
                    return;
                }
                s.sftp.connecting = false;
                s.sftp.busy = false;
                match result {
                    Ok((cwd, entries)) => {
                        let mut pane = Pane::new(cwd.clone());
                        pane.entries = entries;
                        s.sftp.remote = Some(pane);
                        s.sftp.status = connected;
                        s.sftp.update_remote_history(&cwd, push_history);
                    }
                    Err(e) => {
                        if let Some(pane) = &mut s.sftp.remote {
                            pane.loading = false;
                        }
                        s.sftp.status = format!("Could not open folder · {e}");
                        s.sftp.logs.push(e);
                    }
                }
            });
        });
    }

    pub fn sftp_remote_refresh(&mut self) {
        if let Some(pane) = &self.sftp.remote {
            let path = pane.path.clone();
            if !path.is_empty() {
                self.sftp_remote_goto(path, false);
                return;
            }
        }
        if !self.sftp.host_name.is_empty()
            && let Some(target) = self.sftp.target.clone()
        {
            let name = self.sftp.host_name.clone();
            let host = self.sftp.host;
            let credential = self.sftp.credential;
            self.sftp_connect_target(name, host, credential, target);
        }
    }

    pub fn sftp_remote_up(&mut self) {
        let path = self
            .sftp
            .remote
            .as_ref()
            .map_or_else(|| "/".to_string(), |pane| parent_path(&pane.path));
        self.sftp_remote_goto(path, true);
    }

    pub fn sftp_remote_back(&mut self) {
        if self.sftp.remote_history_pos > 0 {
            self.sftp.remote_history_pos -= 1;
            let path = self.sftp.remote_history[self.sftp.remote_history_pos].clone();
            self.sftp_remote_goto(path, false);
        }
    }

    pub fn sftp_remote_forward(&mut self) {
        if self.sftp.remote_history_pos + 1 < self.sftp.remote_history.len() {
            self.sftp.remote_history_pos += 1;
            let path = self.sftp.remote_history[self.sftp.remote_history_pos].clone();
            self.sftp_remote_goto(path, false);
        }
    }

    pub fn sftp_remote_open(&mut self, index: usize) {
        let Some(entry) = self
            .sftp
            .remote
            .as_ref()
            .and_then(|pane| pane.entries.get(index))
            .cloned()
        else {
            return;
        };
        if entry.is_dir || entry.parent {
            self.sftp_remote_goto(entry.path, true);
        } else if let Some(pane) = &mut self.sftp.remote {
            pane.selected = Some(index);
        }
    }

    pub fn sftp_upload(&mut self) {
        let Some(remote) = &self.sftp.remote else {
            self.sftp.status = "Connect to a host first".into();
            return;
        };
        if self.sftp.connecting {
            self.sftp.status = "Wait for the connection to finish".into();
            return;
        }
        if !remote.error.is_empty() {
            self.sftp.status = "Connection failed · Reconnect first".into();
            return;
        }
        let Some(index) = self.sftp.local.selected else {
            self.sftp.status = "Select a local file to upload".into();
            return;
        };
        let Some(entry) = self.sftp.local.entries.get(index).cloned() else {
            return;
        };
        if entry.parent || entry.is_dir {
            self.sftp.status = "Select a local file to upload".into();
            return;
        }
        let remote_dir = remote.path.clone();
        if remote_dir.is_empty() {
            self.sftp.status = "Open a remote folder first".into();
            return;
        }
        if self.sftp.demo {
            self.sftp.status = format!("Simulated upload · {}", entry.name);
            return;
        }
        let Some(target) = self.sftp.target.clone() else {
            return;
        };
        let credential = self.sftp.credential;
        let local_path = entry.path.clone();
        let name = entry.name.clone();
        let remote_path = join_path(&remote_dir, &name);
        let generation = self.sftp.generation;
        self.sftp.busy = true;
        self.sftp.status = format!("Uploading {name}…");
        let Some(handle) = self.handle.clone() else {
            self.sftp.busy = false;
            self.sftp.status = "Uploads require the desktop app".into();
            return;
        };
        thread::spawn(move || {
            let result = (|| -> Result<(String, Vec<FileEntry>), String> {
                let script = format!(
                    "cd {}\nput {} {}\npwd\nls -la\n",
                    quote(&remote_dir)?,
                    quote(&local_path)?,
                    quote(&remote_path)?
                );
                let out = run_sftp(&target, credential, &script)?;
                parse_listing(&out, Some(&remote_dir))
            })();
            handle.update(move |s, _| {
                if s.sftp.generation != generation {
                    return;
                }
                s.sftp.busy = false;
                match result {
                    Ok((cwd, entries)) => {
                        let mut pane = Pane::new(cwd);
                        pane.entries = entries;
                        s.sftp.remote = Some(pane);
                        s.sftp.status = format!("Uploaded {name}");
                        s.sftp.logs.push(format!("Uploaded {name}"));
                    }
                    Err(e) => {
                        s.sftp.status = e.clone();
                        s.sftp.logs.push(e);
                    }
                }
            });
        });
    }

    pub fn sftp_download(&mut self) {
        let Some(remote) = &self.sftp.remote else {
            self.sftp.status = "Connect to a host first".into();
            return;
        };
        if self.sftp.connecting {
            self.sftp.status = "Wait for the connection to finish".into();
            return;
        }
        let Some(index) = remote.selected else {
            self.sftp.status = "Select a remote file to download".into();
            return;
        };
        let Some(entry) = remote.entries.get(index).cloned() else {
            return;
        };
        if entry.parent || entry.is_dir {
            self.sftp.status = "Select a remote file to download".into();
            return;
        }
        let local_dir = self.sftp.local.path.clone();
        let local_path = Path::new(&local_dir).join(&entry.name);
        if !self.sftp.demo && local_path.exists() {
            self.sftp.status = "Local file already exists".into();
            return;
        }
        if self.sftp.demo {
            self.sftp.status = format!("Simulated download · {}", entry.name);
            return;
        }
        let Some(target) = self.sftp.target.clone() else {
            return;
        };
        let credential = self.sftp.credential;
        let remote_path = entry.path.clone();
        let name = entry.name.clone();
        let local_path = local_path.to_string_lossy().to_string();
        let generation = self.sftp.generation;
        self.sftp.busy = true;
        self.sftp.status = format!("Downloading {name}…");
        let Some(handle) = self.handle.clone() else {
            self.sftp.busy = false;
            self.sftp.status = "Downloads require the desktop app".into();
            return;
        };
        thread::spawn(move || {
            let result = (|| -> Result<Pane, String> {
                let script = format!("get {} {}\n", quote(&remote_path)?, quote(&local_path)?);
                run_sftp(&target, credential, &script)?;
                list_local(&local_dir)
            })();
            handle.update(move |s, _| {
                if s.sftp.generation != generation {
                    return;
                }
                s.sftp.busy = false;
                match result {
                    Ok(pane) => {
                        let actual = pane.path.clone();
                        s.sftp.local = pane;
                        s.sftp.update_local_history(&actual, false);
                        s.sftp.status = format!("Downloaded {name}");
                        s.sftp.logs.push(format!("Downloaded {name}"));
                    }
                    Err(e) => {
                        s.sftp.status = e.clone();
                        s.sftp.logs.push(e);
                    }
                }
            });
        });
    }
}

fn pane_header(s: &State, local: bool) -> El {
    let data = &s.sftp;
    let mut header = row()
        .h(48.)
        .px(12.)
        .items_center()
        .gap(8.)
        .fill(color(PANEL))
        .border_sides([0., 0., 1., 0.], color(SLATE));
    if local {
        header = header
            .child(icon(&HOME, 16.).color(color(0x60a5fa)).key("local-icon"))
            .child(label("Local").key("local-title"))
            .child(space().key("local-space"))
            .child(
                button("Filter", &FILTER)
                    .key("local-filter")
                    .fill(color(if data.filter_local { GRAPHITE } else { PANEL }))
                    .on_press(|s: &mut State| {
                        s.sftp.filter_local = !s.sftp.filter_local;
                        if !s.sftp.filter_local {
                            s.sftp.local_filter = TextEdit::new("");
                        }
                    }),
            )
            .children(
                data.remote
                    .as_ref()
                    .is_some_and(|pane| !pane.path.is_empty() && pane.error.is_empty())
                    .then(|| {
                        button("Upload selected", &UPLOAD)
                            .key("local-upload")
                            .on_press(State::sftp_upload)
                    }),
            )
            .child(
                row()
                    .key("local-actions")
                    .role("button")
                    .focusable(true)
                    .label("Actions")
                    .h(28.)
                    .px(8.)
                    .gap(4.)
                    .center()
                    .radius(8.)
                    .hover_fill(color(GRAPHITE))
                    .child(label("Actions"))
                    .child(icon(&DOWN, 12.).color(color(SILVER)))
                    .on_press(|s: &mut State| s.sftp.actions_local = !s.sftp.actions_local),
            );
    } else {
        let name = if data.host_name.is_empty() {
            "Remote"
        } else {
            &data.host_name
        };
        header = header
            .child(icon(&HOST, 16.).color(color(0x60a5fa)).key("remote-icon"))
            .child(label(name).min_w(0.).shrink().key("remote-title"))
            .child(space().key("remote-space"))
            .children((data.remote.is_some() && !data.connecting).then(|| {
                button("Filter", &FILTER)
                    .key("remote-filter-toggle")
                    .fill(color(if data.filter_remote { GRAPHITE } else { PANEL }))
                    .on_press(|s: &mut State| {
                        s.sftp.filter_remote = !s.sftp.filter_remote;
                        if !s.sftp.filter_remote {
                            s.sftp.remote_filter = TextEdit::new("");
                        }
                    })
            }))
            .children((data.remote.is_some() && !data.connecting).then(|| {
                button("Refresh", &REFRESH)
                    .key("remote-refresh")
                    .on_press(State::sftp_remote_refresh)
            }))
            .children((data.remote.is_some() && !data.connecting).then(|| {
                button("Download selected", &DOWNLOAD)
                    .key("remote-download")
                    .on_press(State::sftp_download)
            }))
            .children(data.remote.is_some().then(|| {
                button("Disconnect", &CLOSE)
                    .key("remote-disconnect")
                    .on_press(State::sftp_disconnect)
            }));
    }
    header
}

fn filter_row(s: &State, local: bool) -> Option<El> {
    let active = if local {
        s.sftp.filter_local
    } else {
        s.sftp.filter_remote
    };
    active.then(|| {
        row()
            .h(40.)
            .px(12.)
            .items_center()
            .gap(8.)
            .fill(color(PANEL))
            .border_sides([0., 0., 1., 0.], color(SLATE))
            .child(icon(&SEARCH, 14.).color(color(SILVER)))
            .child(
                text_input(
                    if local {
                        &s.sftp.local_filter
                    } else {
                        &s.sftp.remote_filter
                    },
                    TextStyle::new(12., 400.),
                )
                .key(if local {
                    "local-filter"
                } else {
                    "remote-filter"
                })
                .label("Filter files")
                .single_line()
                .align_y(Align::Center)
                .h(28.)
                .grow(1.)
                .min_w(0.)
                .color(color(WHITE))
                .placeholder("Filter files…", color(SILVER))
                .on_edit(move |s: &mut State| {
                    if local {
                        &mut s.sftp.local_filter
                    } else {
                        &mut s.sftp.remote_filter
                    }
                }),
            )
    })
}

fn breadcrumb(s: &State, local: bool) -> El {
    let path = if local {
        s.sftp.local.path.as_str()
    } else {
        s.sftp.remote.as_ref().map_or("", |pane| pane.path.as_str())
    };
    let mut bar = row()
        .h(38.)
        .px(10.)
        .items_center()
        .gap(4.)
        .fill(color(PANEL))
        .border_sides([0., 0., 1., 0.], color(SLATE));
    if local {
        bar = bar
            .child(
                button("Back", &CHEVRON_LEFT)
                    .size(24., 24.)
                    .on_press(State::sftp_local_back),
            )
            .child(
                button("Forward", &CHEVRON_RIGHT)
                    .size(24., 24.)
                    .on_press(State::sftp_local_forward),
            )
            .child(
                button("Up one folder", &UP)
                    .size(24., 24.)
                    .on_press(State::sftp_local_up),
            );
    } else {
        bar = bar
            .child(
                button("Back", &CHEVRON_LEFT)
                    .size(24., 24.)
                    .on_press(State::sftp_remote_back),
            )
            .child(
                button("Forward", &CHEVRON_RIGHT)
                    .size(24., 24.)
                    .on_press(State::sftp_remote_forward),
            )
            .child(
                button("Up one folder", &UP)
                    .size(24., 24.)
                    .on_press(State::sftp_remote_up),
            );
    }
    let segments = path_segments(path);
    if segments.is_empty() {
        bar = bar.child(meta("/"));
    }
    for (i, (name, segment_path)) in segments.into_iter().enumerate() {
        if i > 0 {
            bar = bar.child(icon(&CHEVRON_RIGHT, 11.).color(color(SMOKE)));
        }
        let target = segment_path.clone();
        bar = bar.child(
            row()
                .role("button")
                .focusable(true)
                .label(name.clone())
                .h(24.)
                .px(5.)
                .gap(4.)
                .center()
                .radius(5.)
                .hover_fill(color(GRAPHITE))
                .child(icon(&FOLDER, 13.).color(color(0x60a5fa)))
                .child(label(&name).min_w(0.).shrink())
                .on_press(move |s: &mut State| {
                    if local {
                        s.sftp_local_goto(target.clone(), true)
                    } else {
                        s.sftp_remote_goto(target.clone(), true)
                    }
                }),
        );
    }
    bar
}

fn path_segments(path: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut current = String::new();
    for part in path.split('/').filter(|part| !part.is_empty()) {
        current.push('/');
        current.push_str(part);
        out.push((part.to_string(), current.clone()));
    }
    out
}

fn columns_header(width: f32) -> El {
    let date_w = if width < 430. { 96. } else { 128. };
    let size_w = if width < 430. { 48. } else { 62. };
    let kind_w = if width < 430. { 44. } else { 58. };
    row()
        .h(30.)
        .px(12.)
        .items_center()
        .gap(8.)
        .fill(color(PANEL))
        .border_sides([0., 0., 1., 0.], color(SLATE))
        .child(meta("Name").grow(1.).min_w(0.))
        .child(meta("Date Modified").w(date_w))
        .child(meta("Size").w(size_w))
        .child(meta("Kind").w(kind_w))
}

fn file_row(entry: &FileEntry, index: usize, selected: bool, local: bool, width: f32) -> El {
    let date_w = if width < 430. { 96. } else { 128. };
    let size_w = if width < 430. { 48. } else { 62. };
    let kind_w = if width < 430. { 44. } else { 58. };
    let glyph = if entry.is_dir || entry.parent {
        &FOLDER
    } else {
        &FILE
    };
    let tint = if entry.is_dir || entry.parent {
        0x60a5fa
    } else if entry.is_link {
        0xa78bfa
    } else {
        SILVER
    };
    let size = entry.size.map_or_else(|| "--".to_string(), format_size);
    let mut row_el = row()
        .key(format!(
            "{}-{}-{}",
            if local { "local" } else { "remote" },
            index,
            entry.name
        ))
        .role("button")
        .label(format!("{} {}", entry.name, entry.kind))
        .focusable(true)
        .h(44.)
        .px(12.)
        .items_center()
        .gap(8.)
        .fill(color(if selected { GRAPHITE } else { PANEL }))
        .hover_fill(color(GRAPHITE))
        .child(icon(glyph, 16.).color(color(tint)))
        .child(
            col()
                .grow(1.)
                .min_w(0.)
                .gap(1.)
                .child(label(&entry.name).min_w(0.).shrink())
                .children((!entry.parent && !entry.mode.is_empty()).then(|| {
                    meta(&entry.mode)
                        .font(TextStyle::new(10., 400.).mono())
                        .min_w(0.)
                        .shrink()
                })),
        )
        .child(meta(&entry.modified).w(date_w))
        .child(meta(&size).w(size_w))
        .child(meta(&entry.kind).w(kind_w));
    if local {
        row_el = row_el
            .on_press(move |s: &mut State| {
                s.sftp.local.selected = Some(index);
            })
            .on_double_press(move |s: &mut State| s.sftp_local_open(index));
    } else {
        row_el = row_el
            .on_press(move |s: &mut State| {
                if let Some(pane) = &mut s.sftp.remote {
                    pane.selected = Some(index);
                }
            })
            .on_double_press(move |s: &mut State| s.sftp_remote_open(index));
    }
    row_el
}

fn listing(s: &State, local: bool, width: f32) -> El {
    let (pane, filter) = if local {
        (
            Some(&s.sftp.local),
            s.sftp.local_filter.text.trim().to_lowercase(),
        )
    } else {
        (
            s.sftp.remote.as_ref(),
            s.sftp.remote_filter.text.trim().to_lowercase(),
        )
    };
    let Some(pane) = pane else {
        return col();
    };
    if pane.loading {
        return col()
            .grow(1.)
            .center()
            .gap(12.)
            .child(icon(&LOADER, 24.).color(color(0x60a5fa)))
            .child(meta("Loading folder…"));
    }
    if !pane.error.is_empty() {
        return col()
            .grow(1.)
            .center()
            .gap(12.)
            .child(icon(&WARN, 24.).color(color(0xf87171)))
            .child(label("Could not open folder"))
            .child(meta(&pane.error))
            .child(session::action("Retry").on_press(if local {
                State::sftp_local_refresh
            } else {
                State::sftp_remote_refresh
            }));
    }
    let matches = pane.entries.iter().filter(|entry| {
        !entry.parent && (filter.is_empty() || entry.name.to_lowercase().contains(&filter))
    });
    let match_count = matches.clone().count();
    let mut list = col().grow(1.).min_h(0.).scroll(ScrollSpec {
        stick_bottom: false,
    });
    if match_count == 0 {
        return list.child(
            col()
                .grow(1.)
                .center()
                .gap(8.)
                .child(meta(if filter.is_empty() {
                    "This folder is empty"
                } else {
                    "No matching files"
                })),
        );
    }
    let visible: Vec<(usize, &FileEntry)> = pane
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| {
            !entry.parent && (filter.is_empty() || entry.name.to_lowercase().contains(&filter))
        })
        .collect();
    for (index, entry) in visible {
        list = list.child(file_row(
            entry,
            index,
            pane.selected == Some(index),
            local,
            width,
        ));
    }
    list
}

fn empty_remote(s: &State) -> El {
    col()
        .key("sftp-empty")
        .grow(1.)
        .center()
        .gap(14.)
        .child(
            el().size(56., 56.)
                .center()
                .radius(14.)
                .fill(color(GRAPHITE))
                .border(1., color(SLATE))
                .child(icon(&FOLDER, 24.).color(color(MIST))),
        )
        .child(label("Connect to host").font(TextStyle::new(15., 600.)))
        .child(meta("Start by connecting to a saved host"))
        .child(meta("to manage your files with SFTP."))
        .child(
            session::action("Select host")
                .key("select-host")
                .on_press(|s: &mut State| s.sftp.picker = true),
        )
        .children((!s.sftp.status.is_empty()).then(|| meta(&s.sftp.status)))
}

fn host_picker(s: &State) -> El {
    let mut list = col()
        .key("sftp-picker")
        .grow(1.)
        .min_h(0.)
        .px(16.)
        .py(16.)
        .gap(10.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(
            row()
                .items_center()
                .child(title("Choose a host"))
                .child(space())
                .child(
                    button("Close host picker", &CLOSE)
                        .on_press(|s: &mut State| s.sftp.picker = false),
                ),
        )
        .child(meta(
            "Connect to a saved host to browse and transfer files.",
        ));
    if s.hosts.is_empty() {
        list = list.child(meta("Add a host in Vaults first."));
    }
    for (i, host) in s.hosts.iter().enumerate() {
        let (glyph, tint) = hosts::host_style(&host.os);
        list = list.child(
            hosts::card(&host.name)
                .key(format!("sftp-host-{}", host.id))
                .h(52.)
                .child(hosts::tile(glyph, tint))
                .child(
                    col()
                        .min_w(0.)
                        .grow(1.)
                        .gap(2.)
                        .child(label(&host.name))
                        .child(meta(&Destination::from_host(host).label())),
                )
                .on_press(move |s: &mut State| s.sftp_connect_host(i)),
        );
    }
    list
}

fn connecting_remote(s: &State) -> El {
    let name = if s.sftp.host_name.is_empty() {
        "Remote host"
    } else {
        &s.sftp.host_name
    };
    let address = s.sftp.target.as_ref().map_or_else(
        || "SFTP".to_string(),
        |target| format!("SFTP {}", target.label()),
    );
    col()
        .key("sftp-connecting")
        .grow(1.)
        .center()
        .gap(18.)
        .child(
            el().size(48., 48.)
                .center()
                .radius(12.)
                .fill(color(0x214569))
                .child(icon(&HOST, 24.).color(color(WHITE))),
        )
        .child(label(name).font(TextStyle::new(15., 600.)))
        .child(meta(&address))
        .child(
            row()
                .w(240.)
                .h(4.)
                .radius(2.)
                .fill(color(IRON))
                .child(el().w(120.).h(4.).radius(2.).fill(color(0x60a5fa))),
        )
        .child(meta("Connecting with OpenSSH…"))
}

fn remote_error(s: &State, error: &str) -> El {
    let name = if s.sftp.host_name.is_empty() {
        "Remote host"
    } else {
        &s.sftp.host_name
    };
    col()
        .key("sftp-error")
        .grow(1.)
        .center()
        .gap(12.)
        .child(icon(&WARN, 26.).color(color(0xf87171)))
        .child(label(name).font(TextStyle::new(15., 600.)))
        .child(label("SFTP connection failed").color(color(0xf87171)))
        .child(meta(error))
        .child(
            row()
                .gap(8.)
                .items_center()
                .child(session::action("Retry").on_press(State::sftp_remote_refresh))
                .child(
                    session::action("Choose host").on_press(|s: &mut State| s.sftp.picker = true),
                ),
        )
}

fn local_actions(s: &State) -> Option<El> {
    s.sftp.actions_local.then(|| {
        let mut menu = col()
            .key("local-actions-menu")
            .gap(2.)
            .px(6.)
            .py(6.)
            .radius(10.)
            .fill(color(PANEL))
            .border(1., color(BORDER));
        menu =
            menu.child(session::action("Refresh").key("refresh-local").on_press(
                |s: &mut State| {
                    s.sftp.actions_local = false;
                    s.sftp_local_refresh();
                },
            ))
            .child(
                session::action("Home")
                    .key("home-local")
                    .on_press(|s: &mut State| {
                        s.sftp.actions_local = false;
                        let home = s.sftp.home.clone();
                        s.sftp_local_goto(home, true);
                    }),
            )
            .child(
                session::action("Upload selected")
                    .key("upload-local")
                    .on_press(|s: &mut State| {
                        s.sftp.actions_local = false;
                        s.sftp_upload();
                    }),
            );
        menu
    })
}

fn local_pane(s: &State, width: f32) -> El {
    let mut pane = col()
        .key("sftp-local")
        .w(width)
        .min_w(0.)
        .h_full()
        .fill(color(PANEL))
        .border_sides([0., 0., 0., 1.], color(SLATE))
        .child(pane_header(s, true));
    if let Some(filter) = filter_row(s, true) {
        pane = pane.child(filter);
    }
    if let Some(menu) = local_actions(s) {
        pane = pane.child(menu);
    }
    pane.child(breadcrumb(s, true))
        .child(columns_header(width))
        .child(listing(s, true, width))
}

fn remote_pane(s: &State, width: f32) -> El {
    let mut pane = col()
        .key("sftp-remote")
        .w(width)
        .min_w(0.)
        .h_full()
        .fill(color(PANEL));
    if s.sftp.picker {
        return pane.child(host_picker(s));
    }
    if s.sftp.remote.is_none() {
        return pane.child(pane_header(s, false)).child(empty_remote(s));
    }
    pane = pane.child(pane_header(s, false));
    if let Some(filter) = filter_row(s, false) {
        pane = pane.child(filter);
    }
    if s.sftp.connecting {
        return pane.child(connecting_remote(s));
    }
    let error = s
        .sftp
        .remote
        .as_ref()
        .map(|pane| pane.error.clone())
        .unwrap_or_default();
    if !error.is_empty() {
        return pane.child(remote_error(s, &error));
    }
    pane.child(breadcrumb(s, false))
        .child(columns_header(width))
        .child(listing(s, false, width))
        .children((!s.sftp.status.is_empty()).then(|| {
            row()
                .h(28.)
                .px(12.)
                .items_center()
                .fill(color(PANEL))
                .border_sides([1., 0., 0., 0.], color(SLATE))
                .child(meta(&s.sftp.status).min_w(0.).shrink())
        }))
}

pub fn view(s: &State, (width, _height): (f32, f32)) -> El {
    let half = (width / 2.).max(280.);
    row()
        .key("sftp-view")
        .grow(1.)
        .min_h(0.)
        .fill(color(BG))
        .child(local_pane(s, half))
        .child(remote_pane(s, width - half))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = "sftp> pwd\nRemote working directory: /home/demo\nsftp> ls -la\ndrwxr-xr-x ? deploy staff 96 Dec 25 10:19 .\ndrwxr-xr-x ? root admin 160 Sep 17 22:25 ..\n-rw-r--r-- 1 deploy staff 1840 Dec 24 16:10 release notes.txt\nlrwxr-xr-x 1 deploy staff 11 Dec 24 16:10 latest -> releases/2\ndrwxr-xr-x ? deploy staff 64 Dec 25 10:19 logs\nsftp> ";

    #[test]
    fn parses_openssh_batch_listing_with_spaces_and_links() {
        let (cwd, entries) = parse_listing(LISTING, Some("/home/demo")).unwrap();
        assert_eq!(cwd, "/home/demo");
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["..", "logs", "latest", "release notes.txt"]);
        let notes = entries
            .iter()
            .find(|e| e.name == "release notes.txt")
            .unwrap();
        assert_eq!(notes.path, "/home/demo/release notes.txt");
        assert_eq!(notes.size, Some(1840));
        assert_eq!(notes.modified, "Dec 24 16:10");
        let link = entries.iter().find(|e| e.name == "latest").unwrap();
        assert!(link.is_link);
        assert_eq!(link.path, "/home/demo/latest");
    }

    #[test]
    fn empty_folder_listing_is_valid() {
        let out = "sftp> pwd\nRemote working directory: /home/demo/empty\nsftp> ls -la\ndrwxr-xr-x ? deploy staff 64 Dec 25 10:19 .\ndrwxr-xr-x ? deploy staff 192 Dec 25 10:19 ..\nsftp> ";
        let (cwd, entries) = parse_listing(out, None).unwrap();
        assert_eq!(cwd, "/home/demo/empty");
        assert_eq!(entries.len(), 1);
        assert!(entries[0].parent);
        assert_eq!(entries[0].path, "/home/demo");
    }

    #[test]
    fn root_listing_has_no_parent_entry() {
        let out = "sftp> pwd\nRemote working directory: /\nsftp> ls -la\ndrwxr-xr-x ? root admin 64 Dec 25 10:19 .\ndrwxr-xr-x ? root admin 64 Dec 25 10:19 ..\nsftp> ";
        let (cwd, entries) = parse_listing(out, None).unwrap();
        assert_eq!(cwd, "/");
        assert!(entries.is_empty());
    }

    #[test]
    fn malformed_listing_is_rejected() {
        assert_eq!(
            parse_listing("Permission denied\n", None).unwrap_err(),
            "No SFTP listing returned"
        );
    }

    #[test]
    fn batch_quoting_escapes_quotes_and_rejects_newlines() {
        assert_eq!(quote("/home/demo/a b").unwrap(), "\"/home/demo/a b\"");
        assert_eq!(quote("a\"b\\c").unwrap(), "\"a\\\"b\\\\c\"");
        assert!(quote("").is_err());
        assert!(quote("a\nb").is_err());
        assert!(quote("a\rb").is_err());
        assert!(quote("a\0b").is_err());
    }

    #[test]
    fn sizes_and_modes_are_readable() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2.0 KB");
        assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
        assert_eq!(format_mode(0o755, true, false), "drwxr-xr-x");
        assert_eq!(format_mode(0o644, false, false), "-rw-r--r--");
        assert_eq!(format_mode(0o777, false, true), "lrwxrwxrwx");
    }
}
