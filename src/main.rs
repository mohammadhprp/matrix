mod app;
mod core;
mod hosts;
mod icons;
mod library;
mod new_tab;
mod settings;
mod ssh;
mod storage;
mod sync;
#[cfg(test)]
mod tests;
mod ui;

use app::State;
use rune::{App, AppSpec, Titlebar};

fn main() {
    let app = App::new(AppSpec {
        min_size: Some((780., 480.)),
        fonts: &[include_bytes!("../assets/fonts/OpenMono-Regular.ttf")],
        families: ("system-ui", "OpenMono"),
        on_key: Some(app::key),
        ..AppSpec::new("matrix", (1160., 740.), State::launch, ui::view)
    })
    .titlebar(Titlebar::new(46.));
    settings::install(app).run();
}
