//! LGTM, a daily coding puzzle for iPhone. Screens are in Rune, and the rules are in Blood.

mod account;
#[cfg(debug_assertions)]
mod demo;
mod dates;
mod engine;
mod game;
mod lessons;
mod motion;
mod net;
mod puzzle;
mod remind;
mod shelf;
#[cfg(test)]
mod tests;
#[cfg(feature = "timing")]
mod timing;
mod ui;

use game::{APP_NAME, Game};
use rune::prefs::Prefs;
use rune::{App, AppSpec, Orientations, StatusBarStyle, SystemChrome, Tx};

/// The folder that holds the saved progress.
const STORE: &str = "five-lines";

/// Runs at the start of a frame that something asked for.
fn poll(s: &mut Game, now: f64, tx: &mut Tx) -> bool {
    #[cfg(debug_assertions)]
    let played = demo::poll(s, now, tx);
    #[cfg(not(debug_assertions))]
    let played = false;
    ui::tick(s, now, tx) | s.minute(tx) | played
}

#[cfg(not(feature = "timing"))]
use ui::view;
#[cfg(feature = "timing")]
fn view(s: &Game, cx: &mut rune::Cx<Game>) -> rune::El { timing::step(("view.begin", "view.end"), || ui::view(s, cx)) }

fn app() -> App<Game> {
    let spec = AppSpec {
        fonts: &[
            include_bytes!("../../app/fonts/gabarito.woff2"),
            include_bytes!("../../app/fonts/jetbrains-mono.woff2"),
        ],
        families: ("Gabarito", "JetBrains Mono"),
        poll: Some(poll),
        #[cfg(debug_assertions)]
        scenes: demo::SCENES,
        ..AppSpec::new(APP_NAME, (402.0, 874.0), || unreachable!("`init` below makes the game"), view)
    };
    let app = App::new(spec);
    let handle = app.handle();
    let fetch = move |day| {
        let handle = handle.clone();
        net::puzzle(day, move |answer| handle.update(move |s, _| s.arrived(day, answer)));
    };
    let handle = app.handle();
    let ring = move |bells: &[remind::Bell], ask| {
        let handle = handle.clone();
        remind::plan(bells, ask, move |allowed| handle.update(move |s, _| s.rang(allowed)));
    };
    let handle = app.handle();
    let new = move || {
        let mut s = Game::new(Prefs::open(STORE), today, Box::new(fetch)).with_reminders(Box::new(ring));
        s.account = account::start(move |change| handle.update(move |s, _| change(s)));
        s
    };
    #[cfg(feature = "timing")]
    let new = move || timing::step(("game.begin", "game.end"), new);
    app.init(new)
        .system_chrome(SystemChrome::new().status_bar_style(StatusBarStyle::Dark).orientations(Orientations::PORTRAIT))
        .on_visibility(|s, shows, _| if shows { s.came_back() })
        .on_network_change(|s, network, _| if network.online { s.came_back() })
}

fn today() -> u32 {
    #[cfg(debug_assertions)]
    if let Some(day) = demo::day() { return day }
    dates::today()
}

pub fn start() {
    #[cfg(feature = "timing")]
    rune::marks::mark("main");
    let app = app();
    #[cfg(feature = "timing")]
    let app = app.on_ready(|_| timing::report());
    app.run();
}
