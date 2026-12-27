//! Debug builds only: plays the app from a script, for screenshots in a simulator, which has no way
//! to send taps from the command line. Each step goes through `ui::act`, as a tap does.
//!
//! `LGTM_DEMO="daily try:01234 next cost:1"` runs the steps one after another.

use crate::game::Game;
use crate::ui::{Act, act};
use rune::Tx;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::time::Duration;

enum Step {
    Do(Act),
    /// Scrolls until the element with this key shows.
    Show(String),
    /// Waits this many tenths of a second, for a download or a motion.
    Wait(u8),
}

/// `LGTM_DAY=2026-12-27` plays another day.
pub fn day() -> Option<u32> {
    static DAY: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *DAY.get_or_init(|| {
        let day = std::env::var("LGTM_DAY").ok()?;
        (crate::dates::FIRST - 400..).take(4000).find(|d| crate::dates::iso(*d) == day)
    })
}

type Scene = (&'static str, fn(&mut Game));

thread_local! {
    static STEPS: RefCell<Option<VecDeque<Step>>> = const { RefCell::new(None) };
    static NEXT: Cell<f64> = const { Cell::new(0.0) };
}

/// Runs one step, then asks to be woken for the next one.
pub fn poll(s: &mut Game, now: f64, tx: &mut Tx) -> bool {
    // A frame can come sooner than the wake that was asked for. A script also waits for today's puzzle.
    if now < NEXT.get() || s.motion.busy() || s.got == crate::game::Got::Loading { return false }
    let step = STEPS.with_borrow_mut(|steps| {
        steps.get_or_insert_with(|| std::env::var("LGTM_DEMO").map(|v| parse(&v)).unwrap_or_default()).pop_front()
    });
    let Some(step) = step else { return false };
    let pause = if let Step::Wait(tenths) = &step { u64::from(*tenths) * 100 } else { 60 };
    step.run(s, tx);
    NEXT.set(now + pause as f64 / 1000.0);
    tx.wake_after(Duration::from_millis(pause));
    true
}

impl Step {
    fn run(self, s: &mut Game, tx: &mut Tx) {
        match self {
            Step::Do(to) => act(s, to, tx),
            Step::Show(key) => tx.scroll_into_view(key),
            Step::Wait(_) => {}
        }
    }
}

fn parse(script: &str) -> VecDeque<Step> {
    let mut out = VecDeque::new();
    for step in script.split_whitespace() {
        let (name, arg) = step.split_once(':').unwrap_or((step, ""));
        let n = || arg.parse::<u8>().unwrap_or_else(|_| panic!("{step} needs a number"));
        let act = match name {
            "close" => Act::Close,
            "library" => Act::Library,
            "read" => Act::ReadDaily,
            "daily" => Act::PlayDaily,
            "practice" => Act::Practice(n().into()),
            "play" => Act::Play,
            "today" => Act::Result(crate::today()),
            "done" => Act::Done,
            "review" => Act::Review,
            "history" => Act::History,
            "account" => Act::Account,
            "answers" => Act::Answers,
            "line" => Act::Line(n()),
            "hold" => Act::Hold(n()),
            "check" => Act::Try,
            "send" => Act::Post,
            "merge" => Act::Judge(true),
            "block" => Act::Judge(false),
            "race" => Act::Race,
            "copy" => Act::Copy(false),
            "hunt" => Act::Hunt(n()),
            "recall" => Act::Recall(n()),
            "settings" => Act::Settings,
            "credits" => Act::Credits,
            "credit" => Act::Credit(n().into()),
            "remind" => Act::Remind(true),
            "later" => Act::Shift(1),
            "prompt" => Act::Prompt,
            "card" => Act::Card(crate::today()),
            "pick" => {
                out.extend(arg.bytes().take(3).enumerate().map(|(i, b)| Step::Do(Act::Pick(i, b - b'0'))));
                continue;
            }
            "wait" => {
                out.push_back(Step::Wait(n()));
                continue;
            }
            "turn" => Act::Turn(1),
            "cost" => Act::Cost(n()),
            "agent" => Act::Steer(n()),
            "next" => Act::Stage,
            "size" => Act::Size(n().into()),
            "share" => Act::Share(false),
            "tiles" | "try" => {
                out.extend(arg.bytes().map(|b| Step::Do(Act::Tile(b - b'0'))));
                if name == "tiles" { continue }
                Act::Check
            }
            "show" => {
                out.push_back(Step::Show(arg.to_owned()));
                continue;
            }
            _ => panic!("unknown step {step}"),
        };
        out.push_back(Step::Do(act));
    }
    out
}

fn run(s: &mut Game, script: &str) {
    for step in parse(script) { step.run(s, &mut Tx::default()) }
}

/// Named screens for off-screen renders: `lgtm --snap out.png --scene cost`.
pub const SCENES: &[Scene] = &[
    ("lesson", |s| run(s, "practice:0 turn")),
    ("grid", |s| run(s, "practice:7 turn")),
    ("tree", |s| run(s, "practice:8 turn")),
    ("build", |s| run(s, "practice:0 play tiles:01")),
    ("marked", |s| run(s, "practice:0 play try:05234 tiles:1")),
    ("built", |s| run(s, "practice:0 play try:05234 try:14")),
    ("cost", |s| run(s, "practice:0 play try:01234 next cost:2")),
    ("priced", |s| run(s, "practice:0 play try:01234 next cost:1 size:2")),
    ("agent", |s| run(s, "practice:0 play try:01234 next cost:1 next agent:3")),
    ("caught", |s| run(s, "practice:0 play try:01234 next cost:1 next agent:1")),
    ("choices", |s| run(s, "practice:1 play try:01234 next cost:0 next agent:0")),
    ("result", |s| run(s, "practice:0 play try:05234 try:14 next cost:2 cost:1 next agent:1 next")),
    ("settings", |s| run(s, "settings")),
    ("reminder", |s| run(s, "settings remind")),
    ("credits", |s| run(s, "credits credit:1")),
];
