mod agent;
mod app;
mod core;
mod credentials;
mod hosts;
mod icons;
mod import;
mod known_hosts;
mod library;
mod new_tab;
mod search;
mod session;
mod settings;
mod sftp;
mod ssh;
mod storage;
mod sync;
mod terminal;
#[cfg(test)]
mod tests;
mod ui;

use app::State;
use rune::{App, AppSpec, Titlebar};

fn main() {
    if std::env::var_os("MATRIX_ASKPASS_SOCKET").is_some() {
        std::process::exit(agent::askpass())
    }
    let app = App::new(AppSpec {
        min_size: Some((780., 480.)),
        fonts: &[include_bytes!("../assets/fonts/OpenMono-Regular.ttf")],
        families: ("system-ui", "OpenMono"),
        on_key: Some(app::key),
        ..AppSpec::new("matrix", (1160., 740.), State::launch, ui::view)
    })
    .titlebar(Titlebar::new(46.));
    let handle = app.handle();
    app.handle().update(move |s, _| s.handle = Some(handle));
    settings::install(app).run();
}
