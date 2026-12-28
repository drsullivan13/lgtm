//! The screens. `app/app.js` and `app/style.css` are the reference for wording, colors and sizes.

mod account;
mod pages;
mod result;
mod rounds;
mod settings;
#[cfg(test)]
pub use settings::credits;

use crate::puzzle::{Kind, Puzzle};
use crate::game::{APP_NAME, Game, Screen};
use crate::remind;
use crate::motion::Show;
use rune::{
    Align, Beat, Color, Cx, Easing, El, Haptic, HapticOutcome, LiveRegion, ScrollSpec, Sequence, Shape, Share, TextStyle,
    Transition, Tx, col, el, row, text,
};

/// Everything a tap can do. Every button goes through `act`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Goes back to where the screen was opened from. A past result goes home.
    Close,
    /// Leaves a result, back to the history if that's where it was opened.
    Done,
    Library,
    History,
    Month(i32),
    Again,
    ReadDaily,
    PlayDaily,
    Practice(usize),
    Play,
    Result(u32),
    /// The lesson again, from its result or from a puzzle.
    Review,
    Turn(isize),
    Slot(usize),
    Tile(u8),
    Check,
    Line(u8),
    Cost(u8),
    Hold(u8),
    Try,
    Steer(u8),
    Pick(usize, u8),
    Post,
    Judge(bool),
    Hunt(u8),
    Stage,
    Size(usize),
    Race,
    Answers,
    /// These two are about the prompt for an agent, or else the score.
    Share(bool),
    Copy(bool),
    Prompt,
    /// Opens the prompt in one of `AGENTS`.
    Agent(usize),
    /// The card of the pattern played on this day.
    Card(u32),
    /// One of the choices for the recall question.
    Recall(u8),
    /// The page to read next.
    Deeper,
    Account,
    LogIn(crate::account::Provider),
    LogOut,
    /// Deletes the account, on the second tap.
    Remove,
    Settings,
    /// Turns the morning reminder on or off.
    Remind(bool),
    /// Moves it earlier or later.
    Shift(i32),
    /// Opens the phone's own settings for this app.
    PhoneSettings,
    /// Opens one of `PAGES` on the website.
    Site(usize),
    Credits,
    /// Opens or closes one license.
    Credit(usize),
}

const PAGES: [&str; 2] = ["privacy.html", "support.html"];

const AGENTS: [(&str, &str); 2] = [("Claude", "https://claude.ai/new?q="), ("ChatGPT", "https://chatgpt.com/?q=")];

/// Text for a link, as `encodeURIComponent` writes it.
pub fn encoded(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn act(s: &mut Game, act: Act, tx: &mut Tx) {
    if s.motion.busy() { return }
    match act {
        Act::Close => s.close(),
        Act::Done => if s.from_history { s.history() } else { s.close() },
        Act::Library => s.library(),
        Act::History => s.history(),
        Act::Month(by) => {
            s.turn_month(by);
            tx.haptic(Haptic::Selection);
        }
        Act::Again => s.open(),
        Act::ReadDaily => s.read_daily(),
        Act::PlayDaily => s.play_daily(),
        Act::Practice(id) => s.practice(id),
        Act::Play => s.play(),
        Act::Result(day) => {
            s.result(day);
            s.play_motion(Show::Count, tx);
        }
        Act::Review => s.review(),
        Act::Turn(by) => {
            let Some(p) = s.cur.as_ref().map(|c| c.p.clone()) else { return };
            s.frame = s.frame.saturating_add_signed(by).min(p.viz.len() - 1);
            tx.haptic(Haptic::Selection);
            say(tx, &p.viz[s.frame].text);
        }
        Act::Slot(slot) => {
            s.clear_slot(slot);
            tx.haptic(Haptic::Selection);
        }
        Act::Tile(tile) => if s.place(tile).is_some() { tx.haptic(Haptic::Selection) },
        Act::Check => {
            let Some((guess, marks, fresh)) = s.check() else { return };
            if s.calm.get() { return marked(s, tx) }
            s.play_motion(Show::Flip { guess, marks, fresh }, tx);
        }
        Act::Line(line) => {
            let Some(heat) = s.find(line) else { return };
            answered(s, heat == 2, ["Cold.", "Close.", "Found it."][usize::from(heat)], tx);
        }
        Act::Cost(option) => {
            let Some(right) = s.cost(option) else { return };
            answered(s, right, right_or_not(right), tx);
            if s.cur.as_ref().is_some_and(|c| c.over() && !matches!(c.p.kind, Kind::Case(..))) { s.play_when_seen(Show::Race) }
        }
        Act::Hold(thing) => if s.hold(thing).is_some() { tx.haptic(Haptic::Selection) },
        Act::Try => {
            let Some(right) = s.try_hands() else { return };
            answered(s, right, if right { "Right." } else { "Not quite." }, tx);
            if s.cur.as_ref().is_some_and(|c| c.over()) { s.play_when_seen(Show::Race) }
        }
        Act::Steer(option) => {
            let Some(right) = s.steer(option) else { return };
            answered(s, right, right_or_not(right), tx);
        }
        Act::Pick(part, option) => if s.pick(part, option).is_some() { tx.haptic(Haptic::Selection) },
        Act::Post => {
            let Some(hits) = s.post() else { return };
            buzz(tx, hits == 3);
            if hits == 3 { return say(tx, "Sent. That works.") }
            say(tx, &format!("{hits} of 3 right."));
            tx.scroll_to_y("scroll", 0.0);
        }
        Act::Judge(merge) => {
            if s.judge(merge).is_none() { return }
            if !s.cur.as_ref().is_some_and(|c| c.hunting()) { return settled(s, tx) }
            if !merge || s.calm.get() { return alarm(s, tx) }
            // It looks fine for a moment. Then it doesn't.
            s.play_motion(Show::Stamp, tx);
            buzz(tx, true);
        }
        Act::Hunt(line) => {
            if s.hunt(line).is_none() { return }
            if !s.cur.as_ref().is_some_and(|c| c.hunting()) { return settled(s, tx) }
            buzz(tx, false);
            say(tx, "That line is fine. One try left.");
        }
        Act::Stage => {
            s.next_stage();
            if s.screen == Screen::Result { s.play_motion(Show::Count, tx) }
        }
        Act::Size(size) => if s.size != size {
            s.size = size;
            s.motion.stop();
            tx.haptic(Haptic::Selection);
        },
        Act::Race => s.play_motion(Show::Race, tx),
        Act::Answers => s.answers = !s.answers,
        Act::Share(prompt) => if let Some(t) = if prompt { s.prompt_text() } else { s.share_text() } {
            tx.share(Share::new().text(t), if prompt { "hand" } else { "share" }, move |s: &mut Game, result, tx| {
                s.shared = match result {
                    Ok(Some(_)) => Some((prompt, "Shared")),
                    Ok(None) => None,
                    Err(_) => Some((prompt, "Sharing didn’t work. Try again.")),
                };
                if let Some((_, t)) = s.shared { say(tx, t) }
            });
        },
        Act::Prompt => s.prompt = !s.prompt,
        Act::Agent(i) => if let Some(t) = s.prompt_text() { visit(&format!("{}{}", AGENTS[i].1, encoded(&t)), tx) },
        Act::Card(day) => s.open_card(day),
        Act::Recall(option) => {
            let Some(right) = s.answer_recall(option) else { return };
            buzz(tx, right);
            say(tx, right_or_not(right));
        }
        Act::Deeper => {
            let link = if s.screen == Screen::Card { s.card.as_ref().and_then(|x| x.card().more.as_ref()) } else { s.cur.as_ref().and_then(|c| c.p.more.as_ref()) };
            if let Some(link) = link { visit(&link.url, tx) }
        }
        Act::Account => s.open_account(),
        Act::LogIn(with) => s.account.log_in(with),
        Act::LogOut => s.account.log_out(),
        Act::Remove => {
            s.account.remove();
            if !s.account.busy { say(tx, "Tap again to delete it for good.") }
        }
        Act::Settings => s.settings(),
        Act::Remind(on) => {
            s.remind(on);
            tx.haptic(Haptic::Selection);
            say(tx, if on { "Morning reminder on." } else { "Morning reminder off." });
        }
        Act::Shift(by) => if let Some(at) = s.shift(by) {
            tx.haptic(Haptic::Selection);
            say(tx, &remind::clock(at));
        },
        Act::PhoneSettings => remind::phone_settings(),
        Act::Site(page) => visit(&format!("{}{}", crate::net::SITE, PAGES[page]), tx),
        Act::Credits => s.credits(),
        Act::Credit(i) => s.credit = if s.credit == Some(i) { None } else { Some(i) },
        Act::Copy(prompt) => if let Some(t) = if prompt { s.prompt_text() } else { s.share_text() } {
            tx.copy(t);
            s.copied = Some(prompt);
            tx.haptic(Haptic::Selection);
            say(tx, "Copied.");
        },
    }
}

/// Runs at the start of a frame while something moves.
pub fn tick(s: &mut Game, now: f64, tx: &mut Tx) -> bool {
    let (changed, done) = s.tick(now, tx);
    match done {
        Some(Show::Flip { .. }) => marked(s, tx),
        Some(Show::Stamp) => alarm(s, tx),
        _ => {}
    }
    changed
}

/// There's a bug in the code they just decided on.
fn alarm(s: &mut Game, tx: &mut Tx) {
    s.alarm();
    let blocked = s.cur.as_ref().is_some_and(|c| c.m.verdict == Some(false));
    if blocked { tx.haptic(Haptic::Selection) } else { buzz(tx, false) }
    let start = if blocked { "Good call." } else { "Not so fast." };
    say(tx, &format!("{start} {} {}", rounds::SNEAKY, rounds::hint(false)));
}

/// The last round is over: stamp the code, say what happened, and show the app recovering.
fn settled(s: &mut Game, tx: &mut Tx) {
    let Some(c) = &s.cur else { return };
    let case = matches!(c.p.kind, Kind::Case(..));
    buzz(tx, c.won());
    say(tx, rounds::judged(c));
    tx.scroll_into_view("note");
    if case { s.play_when_seen(Show::Recover) }
}

/// Opens a web page. Only `https` addresses get here.
fn visit(url: &str, tx: &mut Tx) {
    if tx.open_url(url).is_err() { say(tx, "That page didn’t open.") }
}

/// The lines of a try have turned over.
fn marked(s: &mut Game, tx: &mut Tx) {
    let Some(c) = &s.cur else { return };
    if c.over() {
        s.just = Some(crate::game::Just::Solved);
        buzz(tx, c.won());
        say(tx, if c.won() { "Solved." } else { "Out of tries." });
        tx.scroll_into_view("tries");
    } else if let Some(marks) = c.m.marks().last() {
        let count = |k| marks.iter().filter(|m| **m == k).count();
        say(tx, &format!("{} right, {} in another slot, {} not used.", count(2), count(1), count(0)));
        s.just = Some(crate::game::Just::Sent);
        tx.scroll_into_view("tries");
    }
}

fn say(tx: &mut Tx, what: &str) { tx.announce(what, LiveRegion::Polite) }
fn buzz(tx: &mut Tx, right: bool) { tx.haptic(Haptic::Notify(if right { HapticOutcome::Success } else { HapticOutcome::Error })) }
fn right_or_not(right: bool) -> &'static str { if right { "Right." } else { "Not that one." } }
fn answered(s: &Game, right: bool, what: &str, tx: &mut Tx) {
    buzz(tx, right);
    say(tx, what);
    // Brings the explanation into view.
    if s.cur.as_ref().is_some_and(|c| c.over()) { tx.scroll_into_view("note") }
}

const GLIDE: Easing = Easing::cubic(0.2, 0.8, 0.3, 1.0);
const FORWARD: &[Beat] = &[Beat::new(0.0).opacity(0.0).translate(28.0, 0.0), Beat::new(0.26).easing(GLIDE)];
const BACK: &[Beat] = &[Beat::new(0.0).opacity(0.0).translate(-28.0, 0.0), Beat::new(0.26).easing(GLIDE)];
const POP: &[Beat] = &[Beat::new(0.0).scale(0.94), Beat::new(0.34).easing(Easing::cubic(0.2, 1.4, 0.4, 1.0))];
const SHAKE: &[Beat] = &[
    Beat::new(0.0), Beat::new(0.076).translate(-7.0, 0.0), Beat::new(0.171).translate(6.0, 0.0),
    Beat::new(0.266).translate(-4.0, 0.0), Beat::new(0.38),
];
const ARRIVE: &[Beat] = &[Beat::new(0.0).opacity(0.0).translate(0.0, 14.0), Beat::new(0.4).easing(GLIDE)];
const RISE: &[Beat] = &[Beat::new(0.0).opacity(0.0).translate(0.0, 60.0), Beat::new(0.7).easing(GLIDE)];
const SLAM: &[Beat] = &[Beat::new(0.0).opacity(0.0).scale(2.6), Beat::new(0.25).scale(0.94), Beat::new(0.42)];

/// Moves an element once, now, if `on`.
fn play(e: El, frames: &'static [Beat], on: bool) -> El { if on { e.sequence(Sequence::new(frames).release()) } else { e } }

/// Colors and sizes for one build of the view.
struct Look {
    bg: Color,
    ink: Color,
    soft: Color,
    boxed: Color,
    line: Color,
    key: Color,
    hit: Color,
    miss: Color,
    sun: Color,
    on_sun: Color,
    disc: Color,
    white: Color,
    /// Behind a line of code that goes, and one that comes.
    minus: Color,
    plus: Color,
    /// The user's text size.
    zoom: f32,
    /// Safe areas: top, right, bottom, left.
    safe: [f32; 4],
    /// Room for content between the side margins.
    width: f32,
    vw: f32,
    vh: f32,
    turn: i8,
}

const SIDE: f32 = 18.0;

impl Look {
    fn new(s: &Game, cx: &Cx<Game>) -> Look {
        let pick = |light, dark| Color::srgb(if cx.system_dark() { dark } else { light });
        let (safe, (vw, vh)) = (cx.safe_area(), cx.window_size());
        Look {
            bg: pick(0xffffff, 0x17161c),
            ink: pick(0x17161c, 0xf6f4ef),
            soft: pick(0x5d5a68, 0xb3afbf),
            boxed: pick(0xf3f2f6, 0x24222c),
            line: pick(0xd5d2de, 0x423f4e),
            key: pick(0xffffff, 0x302e3a),
            // A little darker than the web's dark green, so white text on it is easy to read.
            hit: pick(0x0f7a55, 0x157f5a),
            miss: pick(0x777482, 0x5e5b69),
            sun: Color::srgb(0xffd23f),
            on_sun: Color::srgb(0x17161c),
            disc: Color::srgb(0xff5a36),
            white: Color::srgb(0xffffff),
            minus: pick(0xffd9cf, 0x5a2a20),
            plus: pick(0xcdeedd, 0x164a37),
            zoom: cx.system_text_scale().clamp(0.85, 1.6),
            safe,
            width: vw - safe[1].max(SIDE) - safe[3].max(SIDE),
            vw,
            vh,
            turn: s.turn,
        }
    }
    fn style(&self, size: f32, weight: f32, lines: f32) -> TextStyle {
        let size = size * self.zoom;
        TextStyle::new(size, weight).lh(size * lines)
    }
    fn body(&self, t: impl Into<String>) -> El { self.words(t, 17.0, 400.0, 1.5) }
    fn bold(&self, t: impl Into<String>) -> El { self.words(t, 17.0, 700.0, 1.5) }
    fn soft(&self, t: impl Into<String>) -> El { self.body(t).color(self.soft) }
    fn words(&self, t: impl Into<String>, size: f32, weight: f32, lines: f32) -> El {
        text(t.into()).font(self.style(size, weight, lines)).color(self.ink).wrap()
    }
    fn title(&self, t: impl Into<String>, size: f32) -> El { self.words(t, size, 800.0, 1.15).role("heading") }
    fn mono(&self, t: impl Into<String>, size: f32) -> El {
        let style = self.style(size, 500.0, 1.4).mono().features("'liga' 0, 'calt' 0");
        text(t.into()).font(style).color(self.ink).wrap_anywhere()
    }
    /// The page heading: `clamp(28px, 7.4vw, 38px)`.
    fn h1(&self, t: impl Into<String>) -> El { self.title(t, (self.vw * 0.074).clamp(28.0, 38.0)) }
    /// The heading of a round: `clamp(23px, 6vw, 30px)`.
    fn ask(&self, t: impl Into<String>) -> El { self.title(t, (self.vw * 0.06).clamp(23.0, 30.0)) }
    fn sides(&self, e: El) -> El { e.pl(self.safe[3].max(SIDE)).pr(self.safe[1].max(SIDE)) }
    fn button(&self, label: impl Into<String>, to: Act, fill: Color, ink: Color) -> El {
        let label = label.into();
        press(row(), to)
            .label(label.clone())
            .min_h(52.0).px(16.0).py(10.0).radius(14.0).center().fill(fill)
            .child(text(label).font(self.style(18.0, 700.0, 1.25)).color(ink).wrap().align(Align::Center).shrink())
    }
    fn outline(&self, label: &str, to: Act, ink: Color) -> El {
        self.button(label, to, Color::srgba(0), ink).border(2.0, ink)
    }
    /// An underlined word to tap.
    fn link(&self, label: &str, to: Act, ink: Color) -> El {
        press(row(), to).label(label).min_h(44.0).min_w(44.0).items_center()
            .child(self.bold(label).color(ink).spans(vec![rune::Span::new(0, label.len()).underline(ink)]).shrink())
    }
    /// Slides in the way the screen arrives.
    fn slide(&self, e: El) -> El { play(e, if self.turn < 0 { BACK } else { FORWARD }, self.turn != 0) }
}

/// Makes any element a button.
fn press(e: El, to: Act) -> El {
    e.role("button").focusable(true).press_scale(0.965).on_press(move |s: &mut Game, tx: &mut Tx| act(s, to, tx))
}

pub fn view(s: &Game, cx: &mut Cx<Game>) -> El {
    s.calm.set(cx.is_reduced_motion());
    let k = Look::new(s, cx);
    let page = match (&s.cur, s.screen) {
        (Some(c), Screen::Lesson) => pages::lesson(s, c, &k),
        (Some(c), Screen::Play) => rounds::round(s, c, &k),
        (Some(c), Screen::Result) => result::result(s, c, &k),
        (_, Screen::Library) => pages::library(s, &k),
        (_, Screen::Settings) => settings::settings(s, &k),
        (_, Screen::Credits) => settings::credit_list(s, &k),
        (_, Screen::History) => pages::history(s, &k),
        (_, Screen::Account) => account::account(s, &k),
        (_, Screen::Card) if s.card.is_some() => pages::card(s, &k),
        _ => pages::home(s, &k),
    };
    // Every visit has its own key, so each screen opens at the top.
    el().w_full().h_full().fill(k.bg).child(page.key(format!("visit-{}", s.visit)).w_full().h_full().transition(Transition::none()))
}

fn screen(bar: El, body: El, dock: Option<El>) -> El {
    col().child(bar).child(col().key("scroll").grow(1.0).min_h(0.0).scroll(ScrollSpec::default()).scroll_margin(12.0).child(body)).children(dock)
}

/// `steps` is the round, from 1, and how many there are.
fn bar(k: &Look, title: &str, steps: Option<(usize, usize)>) -> El {
    let cross = Shape::new()
        .stroke([[3.0, 3.0], [17.0, 17.0]], 3.0, k.on_sun)
        .stroke([[17.0, 3.0], [3.0, 17.0]], 3.0, k.on_sun);
    let close = press(el(), Act::Close).key("close").label("Close").size(44.0, 44.0).ml(-12.0).center()
        .child(el().size(20.0, 20.0).shape(cross));
    let steps = steps.map(|(at, all)| {
        row().gap(5.0).role("image").label(format!("Step {at} of {all}")).children((1..=all).map(|i| {
            el().size(22.0, 6.0).radius(3.0).fill(if i <= at { k.on_sun } else { k.on_sun.alpha(0.2) })
        }))
    });
    k.sides(row()).pt(k.safe[0]).fill(k.sun).min_h(54.0 + k.safe[0]).items_center().gap(12.0)
        .child(close)
        .child(k.words(title, 17.0, 700.0, 1.3).color(k.on_sun).grow(1.0).min_w(0.0))
        .children(steps)
}

fn dock_with(k: &Look, buttons: El) -> El {
    k.sides(col()).fill(k.bg).pt(10.0).pb(10.0 + k.safe[2]).border_sides([1.0, 0.0, 0.0, 0.0], k.line).child(k.slide(buttons))
}
fn dock(k: &Look, label: impl Into<String>, to: Act, on: bool) -> El {
    let (fill, ink) = if on { (k.ink, k.bg) } else { (k.line, k.soft) };
    dock_with(k, k.button(label, to, fill, ink).key("next").disabled(!on))
}

fn page(k: &Look) -> El { k.slide(k.sides(col()).pt(22.0).pb(24.0).gap(18.0)) }
fn note(k: &Look) -> El { col().fill(k.boxed).radius(16.0).padding(16.0).gap(6.0) }
/// The explanation after a round. It arrives a moment after the answer.
fn why(k: &Look, title: impl Into<String>, words: &str, now: bool) -> El {
    let e = note(k).key("note").transition(Transition::none()).child(k.title(title, 20.0)).child(k.body(words));
    if now { e.sequence(Sequence::new(ARRIVE).delay(0.12)) } else { e }
}
fn tip(k: &Look, title: &str, words: &str) -> El {
    note(k).fill(k.sun).child(k.title(title, 20.0).color(k.on_sun)).child(k.body(words).color(k.on_sun))
}
/// A line to tap that shows more under it, or less.
fn opener(k: &Look, label: &'static str, open: bool, to: Act, ink: Color) -> El {
    let arrow = if open { [[2.0, 5.0], [7.0, 10.0], [12.0, 5.0]] } else { [[5.0, 2.0], [10.0, 7.0], [5.0, 12.0]] };
    press(row(), to).label(label).expanded(open).min_h(48.0).gap(10.0).items_center()
        .child(el().size(14.0, 14.0).a11y_hidden().shape(Shape::new().stroke(arrow, 2.5, ink)))
        .child(k.words(label, 18.0, 700.0, 1.4).color(ink).shrink())
}
/// The habit from a puzzle, and a prompt to use its pattern in their own code.
fn to_agent(s: &Game, k: &Look, words: &str) -> El {
    let ink = k.on_sun;
    let prompt = s.prompt.then(|| s.prompt_text()).flatten()
        .map(|t| el().fill(k.white.alpha(0.35)).radius(12.0).padding(12.0).child(k.words(t, 16.0, 400.0, 1.5).color(ink).shrink()).key("prompt-text"));
    let copy = if s.copied == Some(true) { "Copied" } else { "Copy" };
    let agents = AGENTS.iter().enumerate().map(|(i, (name, _))| k.link(name, Act::Agent(i), ink).key(format!("agent-{i}")).role("link").label(format!("Open it in {name}")));
    let mut open = row().flex_wrap().items_center().gaps(0.0, 6.0).child(k.body("Or open it in").color(ink));
    for (i, link) in agents.enumerate() { open = open.children((i > 0).then(|| k.body("or").color(ink))).child(link) }
    tip(k, "Take this to your agent", words)
        .child(opener(k, "Get a prompt for your own code", s.prompt, Act::Prompt, ink).key("prompt"))
        .children(prompt)
        .child(row().key("prompt-send").gap(10.0).mt(4.0)
            .child(k.button("Send to your agent", Act::Share(true), ink, k.white).key("hand").grow(1.6).flex_basis(0.0))
            .child(k.outline(copy, Act::Copy(true), ink).key("copy-prompt").grow(1.0).flex_basis(0.0)))
        .children(s.shared.filter(|x| x.0).map(|x| k.body(x.1).color(ink).align(Align::Center).key("prompt-sent")))
        .child(open.key("agents"))
}
/// The page to read next.
fn deeper(k: &Look, link: &crate::puzzle::Link) -> El {
    col().child(k.body("Go deeper:")).child(k.link(&link.name, Act::Deeper, k.ink).key("deeper").role("link"))
}
/// When to think of the pattern.
fn cue(k: &Look, p: &Puzzle) -> El {
    let lead = if matches!(p.kind, Kind::Review(..)) { "Look for it when" } else { "Reach for it when" };
    k.body(format!("{lead} {}.", p.cue)).spans(vec![rune::Span::new(0, lead.len()).weight(700.0)])
}
/// What someone said, or what people see.
fn said(k: &Look, who: &str) -> El {
    col().fill(k.boxed).corners([4.0, 18.0, 18.0, 18.0]).px(16.0).py(14.0).child(k.words(who, 15.0, 700.0, 1.5).color(k.soft))
}

/// A line of code, set in by its own leading spaces.
fn code_line(k: &Look, line: &str) -> El {
    let words = line.trim_start();
    // With large text, deep lines move in less, so that there's room left for the code.
    let inset = ((line.len() - words.len()) as f32 * 7.8 * k.zoom).min(k.width * 0.47 / k.zoom.max(1.0));
    k.mono(if words.is_empty() { " " } else { words }, 13.0).ml(inset)
}
/// Code to read. One line can stand out.
fn code(k: &Look, lines: &[String], hot: Option<usize>) -> El {
    col().fill(k.boxed).radius(16.0).padding(12.0).children(lines.iter().enumerate().map(|(i, x)| {
        let line = row().px(6.0).py(1.5).radius(6.0);
        if hot == Some(i) { line.fill(k.sun).child(code_line(k, x).color(k.on_sun).shrink()) } else { line.child(code_line(k, x).shrink()) }
    }))
}

/// How full a pattern's sun is.
fn fullness(lines: usize) -> String { if lines == 5 { "Full sun. You own this one.".into() } else { format!("{lines} of 5 lines filled.") } }
/// The front of a pattern card, to tap. The sun in its corner fills up.
fn front(k: &Look, topic: &str, words: &str, lines: usize, day: u32) -> El {
    press(row(), Act::Card(day)).label(format!("{topic}. {}", if words.starts_with(&fullness(lines)) { words.to_owned() } else { format!("{} {words}", fullness(lines)) }))
        .radius(16.0).fill(k.sun).border_sides([0.0, 0.0, 10.0, 0.0], k.disc).pl(16.0).pr(14.0).pb(10.0).gap(12.0)
        .child(col().py(16.0).gap(4.0).grow(1.0).min_w(0.0).child(k.words(topic, 20.0, 700.0, 1.3).color(k.on_sun)).child(k.body(words).color(k.on_sun)))
        .child(col().self_end().child(sun(k, lines, 66.0, false)))
}

fn days(n: u32) -> String { if n == 1 { "1 day".into() } else { format!("{n} days") } }
/// How many of the sun's five lines a score lights.
fn lit(score: u32) -> usize { ((score as f32 / 20.0).round() as usize).max(1) }

/// A disc cut into five lines. `lit` of them are filled, from the bottom.
fn sun(k: &Look, lit: usize, w: f32, rise: bool) -> El {
    let scale = w / 260.0;
    let bands = [(0.0, 30.0), (36.0, 26.0), (68.0, 22.0), (96.0, 17.0), (119.0, 11.0)];
    el().size(w, w * 132.0 / 260.0).self_center().a11y_hidden().children(bands.into_iter().enumerate().map(|(i, (top, tall))| {
        // Walk the circle's edge down the right side of the band and back up the left.
        let edge = |j: usize| {
            let y = tall * j as f32 / 24.0;
            (y, (130.0_f32.powi(2) - (130.0 - top - y).powi(2)).max(0.0).sqrt())
        };
        let right = (0..=24).map(edge).map(|(y, x)| [(130.0 + x) * scale, y * scale]);
        let left = (0..=24).rev().map(edge).map(|(y, x)| [(130.0 - x) * scale, y * scale]);
        let color = k.disc.alpha(if 5 - i <= lit { 1.0 } else { 0.28 });
        let band = el().absolute(0.0, top * scale).size(w, tall * scale).shape(Shape::new().fill(right.chain(left).collect::<Vec<_>>(), color));
        if rise { band.sequence(Sequence::new(RISE).delay((4 - i) as f64 * 0.09)) } else { band }
    }))
}

const MARKS: [&str; 3] = ["×", "↕", "✓"];

fn squares(marks: &[u8], pop: bool, k: &Look) -> El {
    let label = marks.iter().map(|m| ["no", "close", "right"][usize::from(*m)]).collect::<Vec<_>>().join(", ");
    row().gap(4.0).role("image").label(label).children(marks.iter().map(|m| {
        let (fill, ink) = [(k.miss, k.white), (k.sun, k.on_sun), (k.hit, k.white)][usize::from(*m)];
        play(el().size(26.0, 26.0).radius(6.0).center().fill(fill).a11y_hidden(), POP, pop)
            .child(text(MARKS[usize::from(*m)]).font(TextStyle::new(15.0, 800.0)).color(ink))
    }))
}
