//! Short-lived per-session agents and one-shot OpenSSH askpass replies.
use crate::credentials::{self, Secret};
use portable_pty::CommandBuilder;
use std::{
    io::{self, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;
use zeroize::Zeroizing;

const SOCKET: &str = "MATRIX_ASKPASS_SOCKET";
pub fn askpass() -> i32 {
    let prompt = std::env::args().nth(1).unwrap_or_default();
    if std::env::var_os("SSH_ASKPASS_PROMPT").is_some()
        || !(prompt.trim_end().ends_with("'s password:")
            || prompt.starts_with("Enter passphrase for "))
    {
        return 1;
    }
    let Ok(stream) = UnixStream::connect(std::env::var_os(SOCKET).unwrap()) else {
        return 1;
    };
    let mut bytes = Zeroizing::new(Vec::new());
    if stream.take(4097).read_to_end(&mut bytes).is_err() || bytes.is_empty() || bytes.len() > 4096
    {
        return 1;
    }
    if io::stdout().write_all(&bytes).is_ok() {
        0
    } else {
        1
    }
}

#[cfg(target_os = "macos")]
fn parent(pid: i32) -> Option<u32> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = std::mem::size_of_val(&info) as i32;
    // SAFETY: proc_pidinfo fills exactly one proc_bsdinfo; reject short reads.
    unsafe {
        if libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        ) != size
        {
            return None;
        }
        Some(info.assume_init().pbi_ppid)
    }
}
#[cfg(target_os = "macos")]
fn authorized(stream: &UnixStream, child: u32, sftp: bool) -> bool {
    use std::os::fd::AsRawFd;
    let mut pid = 0i32;
    let mut size = std::mem::size_of_val(&pid) as libc::socklen_t;
    // SAFETY: the OS writes a pid_t into a pid_t-sized buffer.
    if unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERPID,
            (&mut pid as *mut i32).cast(),
            &mut size,
        )
    } != 0
    {
        return false;
    }
    let Some(ppid) = parent(pid) else {
        return false;
    };
    if sftp {
        parent(ppid as i32) == Some(child)
    } else {
        ppid == child
    }
}

// Production credential access is intentionally macOS-only.
#[cfg(not(target_os = "macos"))]
fn authorized(_: &UnixStream, _: u32, _: bool) -> bool {
    false
}

pub fn short_temp_dir() -> &'static str {
    if cfg!(target_os = "macos") {
        "/private/tmp"
    } else {
        "/tmp"
    }
}

struct Reply {
    dir: TempDir,
    listener: UnixListener,
    password: Zeroizing<String>,
}
impl Reply {
    fn new(password: &str) -> io::Result<Self> {
        let dir = tempfile::Builder::new()
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir_in(short_temp_dir())?;
        let listener = UnixListener::bind(dir.path().join("ask"))?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            dir,
            listener,
            password: Zeroizing::new(password.into()),
        })
    }
    fn path(&self) -> PathBuf {
        self.dir.path().join("ask")
    }
    fn serve(self, pid: u32, sftp: bool, done: Arc<AtomicBool>) {
        thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(60);
            while Instant::now() < deadline && !done.load(Ordering::Acquire) {
                match self.listener.accept() {
                    Ok((mut stream, _)) => {
                        if authorized(&stream, pid, sftp) && !done.load(Ordering::Acquire) {
                            let _ = stream.write_all(self.password.as_bytes());
                            break;
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(25))
                    }
                    Err(_) => break,
                }
            }
            drop(self.dir);
        });
    }
}

pub struct Agent {
    child: Child,
    dir: TempDir,
}
impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Agent {
    pub fn load(secret: &Secret) -> io::Result<Self> {
        let dir = tempfile::Builder::new()
            .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .tempdir_in(short_temp_dir())?;
        let path = dir.path().join("agent");
        let child = Command::new("/usr/bin/ssh-agent")
            .args(["-D", "-a"])
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let mut agent = Self { child, dir };
        let deadline = Instant::now() + Duration::from_secs(2);
        while !path.exists() {
            if Instant::now() > deadline || agent.child.try_wait()?.is_some() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            thread::sleep(Duration::from_millis(10))
        }
        let reply = Reply::new(&secret.password)?;
        let mut add = Command::new("/usr/bin/ssh-add")
            .args(["-t", "120", "-"])
            .env("SSH_AUTH_SOCK", &path)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env("SSH_ASKPASS", std::env::current_exe()?)
            .env(SOCKET, reply.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let done = Arc::new(AtomicBool::new(false));
        reply.serve(add.id(), false, done.clone());
        let written = add
            .stdin
            .take()
            .unwrap()
            .write_all(secret.private_key.as_bytes());
        let status = add.wait();
        done.store(true, Ordering::Release);
        written?;
        if !status?.success() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(agent)
    }
    pub fn public_key(&self) -> Option<String> {
        let path = self.dir.path().join("agent");
        let out = Command::new("/usr/bin/ssh-add")
            .arg("-L")
            .env("SSH_AUTH_SOCK", path)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::trim)
            .find(|line| {
                line.starts_with("ssh-") || line.starts_with("ecdsa-") || line.starts_with("sk-")
            })
            .map(str::to_string)
    }
}

#[derive(Default)]
pub struct Auth {
    agent: Option<Agent>,
    reply: Option<Reply>,
    done: Arc<AtomicBool>,
}
impl Drop for Auth {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Release)
    }
}
impl Auth {
    fn configure(set: &mut dyn FnMut(&str, &str), id: Option<u64>) -> credentials::Result<Self> {
        let mut auth = Self::default();
        let Some(id) = id else { return Ok(auth) };
        let secret = credentials::read(id)?;
        if !secret.private_key.is_empty() {
            let agent =
                Agent::load(&secret).map_err(|_| "Could not load SSH key · Check passphrase")?;
            let socket = agent.dir.path().join("agent");
            set("SSH_AUTH_SOCK", &socket.to_string_lossy());
            auth.agent = Some(agent);
        } else {
            let reply =
                Reply::new(&secret.password).map_err(|_| "Cannot start authentication helper")?;
            let exe = std::env::current_exe().map_err(|_| "Missing authentication helper")?;
            set("SSH_ASKPASS", &exe.to_string_lossy());
            set("SSH_ASKPASS_REQUIRE", "force");
            set(SOCKET, &reply.path().to_string_lossy());
            auth.reply = Some(reply);
        }
        Ok(auth)
    }
    pub fn prepare(cmd: &mut CommandBuilder, id: Option<u64>) -> credentials::Result<Self> {
        Self::configure(&mut |key, value| cmd.env(key, value), id)
    }
    pub fn prepare_std(
        cmd: &mut std::process::Command,
        id: Option<u64>,
    ) -> credentials::Result<Self> {
        Self::configure(
            &mut |key, value| {
                cmd.env(key, value);
            },
            id,
        )
    }
    pub fn start(&mut self, pid: u32, sftp: bool) {
        if let Some(reply) = self.reply.take() {
            reply.serve(pid, sftp, self.done.clone())
        }
    }
}
