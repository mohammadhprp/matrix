mod app;
mod core;
mod hosts;
mod icons;
mod library;
mod settings;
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
        ..AppSpec::new("matrix", (1160., 740.), State::new, ui::view)
    })
    .titlebar(Titlebar::new(46.));
    settings::install(app).run();
}
