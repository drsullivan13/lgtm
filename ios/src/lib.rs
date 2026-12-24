//! LGTM, a daily coding puzzle for iPhone. Screens are in Rune, and the rules are in Blood.

#[cfg(debug_assertions)]
mod demo;
mod engine;
mod game;
mod lessons;
#[cfg(test)]
mod tests;
mod ui;

use game::{APP_NAME, Game, local_day};
use rune::prefs::Prefs;
use rune::{App, AppSpec, Orientations, StatusBarStyle, SystemChrome};

/// The folder that holds the saved progress.
const STORE: &str = "five-lines";

fn app() -> App<Game> {
    let spec = AppSpec {
        fonts: &[
            include_bytes!("../../app/fonts/gabarito.woff2"),
            include_bytes!("../../app/fonts/jetbrains-mono.woff2"),
        ],
        families: ("Gabarito", "JetBrains Mono"),
        #[cfg(debug_assertions)]
        poll: Some(demo::poll),
        #[cfg(debug_assertions)]
        scenes: demo::SCENES,
        ..AppSpec::new(APP_NAME, (402.0, 874.0), || Game::new(Prefs::open(STORE), local_day), ui::view)
    };
    App::new(spec)
        .system_chrome(SystemChrome::new().status_bar_style(StatusBarStyle::Dark).orientations(Orientations::PORTRAIT))
        .on_visibility(|s, shows, _| if shows { s.came_back() })
}

pub fn start() {
    app().run();
}
