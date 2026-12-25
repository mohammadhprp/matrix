use crate::{app::State, core, ui::*};
use alacritty_terminal::{
    Term,
    event::{Event, EventListener},
    grid::{Dimensions, Scroll},
    term::{TermMode, cell::Flags, test::TermSize},
    vte::ansi::{Color as Ink, CursorShape, Processor},
};
use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use rune::{AppHandle, El, Key, KeyEvent, TextStyle, col, row, text};
use std::{
    io::{Read, Write},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI32, Ordering},
        mpsc::{SyncSender, sync_channel},
    },
    thread,
};

struct Replies(SyncSender<Vec<u8>>);
impl EventListener for Replies {
    fn send_event(&self, event: Event) {
        // Never allow terminal output to access the local clipboard or rewrite tab titles.
        if let Event::PtyWrite(msg) = event {
            let _ = self.0.try_send(msg.into_bytes());
        }
    }
}

pub struct Terminal {
    master: Box<dyn MasterPty + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
    input: SyncSender<Vec<u8>>,
    grid: Arc<Mutex<Term<Replies>>>,
    status: Arc<AtomicI32>,
    marker: Option<tempfile::TempDir>,
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if self.exit().is_none() {
            let _ = self.killer.kill();
        }
    }
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        cols,
        rows,
        pixel_width: 0,
        pixel_height: 0,
    }
}

impl Terminal {
    pub fn spawn(
        cmd: CommandBuilder,
        handle: Option<AppHandle<State>>,
        mut auth: crate::agent::Auth,
        sftp: bool,
        marker: Option<tempfile::TempDir>,
    ) -> Result<Self, ()> {
        let pair = native_pty_system().openpty(size(100, 30)).map_err(|_| ())?;
        let mut reader = pair.master.try_clone_reader().map_err(|_| ())?;
        let mut writer = pair.master.take_writer().map_err(|_| ())?;
        let mut child = pair.slave.spawn_command(cmd).map_err(|_| ())?;
        auth.start(child.process_id().unwrap_or(u32::MAX), sftp);
        drop(pair.slave);
        let killer = child.clone_killer();
        let (input, rx) = sync_channel::<Vec<u8>>(128);
        let grid = Arc::new(Mutex::new(Term::new(
            Default::default(),
            &TermSize::new(100, 30),
            Replies(input.clone()),
        )));
        let status = Arc::new(AtomicI32::new(-1));
        let result = Self {
            master: pair.master,
            killer,
            input,
            grid: grid.clone(),
            status: status.clone(),
            marker,
        };
        thread::spawn(move || {
            for mut msg in rx {
                let sent = writer.write_all(&msg);
                zeroize::Zeroize::zeroize(&mut msg);
                if sent.is_err() {
                    break;
                }
            }
        });
        let wake = handle.clone();
        thread::spawn(move || {
            let code = child.wait().map_or(255, |s| s.exit_code() as i32);
            drop(auth);
            status.store(code, Ordering::Release);
            if let Some(app) = wake {
                app.update(|_, _| {});
            }
        });
        thread::spawn(move || {
            let pending = Arc::new(AtomicBool::new(false));
            let mut parser = Processor::<alacritty_terminal::vte::ansi::StdSyncHandler>::new();
            let mut bytes = [0u8; 16384];
            loop {
                let n = match reader.read(&mut bytes) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                };
                parser.advance(&mut *grid.lock().unwrap(), &bytes[..n]);
                if let Some(app) = &handle
                    && !pending.swap(true, Ordering::AcqRel)
                {
                    let flag = pending.clone();
                    app.update(move |_, _| flag.store(false, Ordering::Release));
                }
            }
        });
        Ok(result)
    }
    pub fn exit(&self) -> Option<i32> {
        let code = self.status.load(Ordering::Acquire);
        (code >= 0).then_some(code)
    }
    pub fn authenticated(&self) -> bool {
        self.exit().is_none()
            && self
                .marker
                .as_ref()
                .is_none_or(|dir| dir.path().join("ready").is_file())
    }
    pub fn cancel(&mut self) {
        if self.exit().is_none() {
            let _ = self.killer.kill();
        }
    }
    pub fn scroll(&self, n: i32) {
        self.grid.lock().unwrap().scroll_display(Scroll::Delta(n))
    }
    pub fn send(&self, data: Vec<u8>) -> bool {
        if self.exit().is_some() {
            return false;
        }
        self.grid.lock().unwrap().scroll_display(Scroll::Bottom);
        self.input.try_send(data).is_ok()
    }
    pub fn paste(&self, value: &str) -> bool {
        if value.len() > 65536
            || value
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\n' | '\t' | '\r'))
        {
            return false;
        }
        let value = value.replace("\r\n", "\n").replace('\r', "\n");
        let content = if self
            .grid
            .lock()
            .unwrap()
            .mode()
            .contains(TermMode::BRACKETED_PASTE)
        {
            format!("\x1b[200~{value}\x1b[201~")
        } else {
            value.replace('\n', "\r")
        };
        self.send(content.into_bytes())
    }
    pub fn key(&self, e: &KeyEvent) -> bool {
        if e.mods.cmd {
            return false;
        }
        let app = self
            .grid
            .lock()
            .unwrap()
            .mode()
            .contains(TermMode::APP_CURSOR);
        let sequence = match &e.key {
            Key::Text(s) if e.mods.ctrl && s.len() == 1 => {
                let c = s.as_bytes()[0].to_ascii_uppercase();
                if (b'@'..=b'_').contains(&c) || c == b' ' {
                    return self.send(vec![c & 31]);
                }
                s
            }
            Key::Text(s) => s,
            Key::Enter => "\r",
            Key::Escape => "\x1b",
            Key::Tab if e.mods.shift => "\x1b[Z",
            Key::Tab => "\t",
            Key::Backspace => "\x7f",
            Key::Delete => "\x1b[3~",
            Key::Insert => "\x1b[2~",
            Key::Up if app => "\x1bOA",
            Key::Down if app => "\x1bOB",
            Key::Right if app => "\x1bOC",
            Key::Left if app => "\x1bOD",
            Key::Up => "\x1b[A",
            Key::Down => "\x1b[B",
            Key::Right => "\x1b[C",
            Key::Left => "\x1b[D",
            Key::Home => "\x1b[H",
            Key::End => "\x1b[F",
            Key::PageUp | Key::PageDown if e.mods.shift => {
                self.scroll(if e.key == Key::PageUp { 20 } else { -20 });
                return true;
            }
            Key::PageUp => "\x1b[5~",
            Key::PageDown => "\x1b[6~",
            Key::Function(n @ 1..=12) => [
                "\x1bOP", "\x1bOQ", "\x1bOR", "\x1bOS", "\x1b[15~", "\x1b[17~", "\x1b[18~",
                "\x1b[19~", "\x1b[20~", "\x1b[21~", "\x1b[23~", "\x1b[24~",
            ][*n as usize - 1],
            _ => return false,
        };
        self.send(sequence.as_bytes().to_vec())
    }
    pub fn view(&self, width: f32, height: f32, font: f32, focused: bool) -> El {
        let advance = font * 0.6;
        let line = font + 5.;
        let cols = core::cells(width - 20., advance, 512);
        let rows = core::cells(height - 20., line, 200);
        let mut grid = self.grid.lock().unwrap();
        if (grid.columns(), grid.screen_lines()) != (cols as usize, rows as usize) {
            grid.resize(TermSize::new(cols.into(), rows.into()));
            let _ = self.master.resize(size(cols, rows));
        }
        let content = grid.renderable_content();
        let cursor = content.cursor;
        let mut pane = col()
            .min_w(0.)
            .min_h(0.)
            .grow(1.)
            .px(8.)
            .py(8.)
            .fill(color(TERMINAL_BG))
            .border(1., color(if focused { SLATE } else { PANEL }));
        let mut line_el = row().h(line).items_center();
        let mut run = String::new();
        let mut prev = (MIST, TERMINAL_BG, false);
        let mut cells = 0;
        // Batch adjacent cells of identical style into a single shaped text run.
        let draw = |s: String, (fg, bg, bold), len: usize| {
            text(s)
                .font(TextStyle::new(font, if bold { 700. } else { 400. }).mono())
                .color(color(fg))
                .w(len as f32 * advance)
                .fill(color(bg))
                .selectable(true)
        };
        for item in content.display_iter {
            let c = item.cell;
            let mut fg = ink(c.fg, MIST);
            let mut bg = ink(c.bg, TERMINAL_BG);
            if c.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg)
            }
            if focused
                && cursor.shape != CursorShape::Hidden
                && item.point == cursor.point
                && self.exit().is_none()
            {
                bg = 0x40db88;
                fg = TERMINAL_BG
            }
            let style = (fg, bg, c.flags.contains(Flags::BOLD));
            if style != prev && cells > 0 {
                line_el = line_el.child(draw(std::mem::take(&mut run), prev, cells));
                cells = 0;
            }
            prev = style;
            cells += 1;
            if c.flags.contains(Flags::HIDDEN) {
                run.push(' ')
            } else if !c.flags.contains(Flags::WIDE_CHAR_SPACER) {
                run.push(c.c);
                if let Some(chars) = c.zerowidth() {
                    run.extend(chars)
                }
            }
            if item.point.column.0 + 1 == usize::from(cols) {
                if bg == TERMINAL_BG {
                    run.truncate(run.trim_end().len())
                }
                if !run.is_empty() {
                    line_el = line_el.child(draw(std::mem::take(&mut run), prev, cells))
                }
                pane = pane.child(line_el.key(format!("line-{}", item.point.line.0)));
                line_el = row().h(line).items_center();
                cells = 0;
            }
        }
        pane
    }
}

fn ink(value: Ink, default: u32) -> u32 {
    let n = match value {
        Ink::Spec(c) => return u32::from_be_bytes([0, c.r, c.g, c.b]),
        Ink::Named(v) => v as usize,
        Ink::Indexed(v) => v as usize,
    };
    match n {
        0..16 => [
            0x17191b, 0xf87171, 0x68d391, 0xfbbf24, 0x72a7ff, 0xd398ff, 0x59d0d9, 0xdddddd,
            0x727780, 0xff9595, 0x93f1ae, 0xffdf83, 0x9ec5ff, 0xe3b5ff, 0x86edf2, WHITE,
        ][n],
        16..232 => {
            let part = |n: usize| [0, 95, 135, 175, 215, 255][n % 6];
            let i = n - 16;
            u32::from_be_bytes([0, part(i / 36), part(i / 6), part(i)])
        }
        232..256 => (8 + (n as u32 - 232) * 10) * 0x010101,
        _ => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn pty_output_is_not_authentication_and_exit_clears_readiness() {
        let marker = tempfile::tempdir().unwrap();
        let ready = marker.path().join("ready");
        let mut cmd = CommandBuilder::new("/bin/sh");
        cmd.args(["-c", "printf 'Password: '; read input; exec sleep 30"]);
        let mut term = Terminal::spawn(
            cmd,
            None,
            crate::agent::Auth::default(),
            false,
            Some(marker),
        )
        .unwrap();
        thread::sleep(Duration::from_millis(100));
        assert!(term.exit().is_none());
        assert!(!term.authenticated());
        assert!(term.send(b"fixture\n".to_vec()));
        std::fs::write(&ready, []).unwrap();
        assert!(term.authenticated());
        term.cancel();
        let deadline = Instant::now() + Duration::from_secs(3);
        while term.exit().is_none() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(term.exit().is_some());
        assert!(!term.authenticated());
    }
}
