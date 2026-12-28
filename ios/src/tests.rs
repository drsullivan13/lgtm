//! Plays the real screens with pointer events, with nothing drawn, nothing downloaded and nothing saved outside the test.

mod account;

use crate::dates::{FIRST, iso};
use crate::game::{Asked, Game, Got, Just, Recall, Screen, commas, verdict};
use crate::lessons;
use crate::puzzle::{self, Bad, Kind, Puzzle};
use crate::remind::Says;
use crate::shelf::Answer;
use rune::prefs::Prefs;
use rune::{Env, Runtime};
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

thread_local! {
    static DAY: Cell<u32> = const { Cell::new(FIRST) };
    /// The days the app asked for, in order.
    static ASKED: RefCell<Vec<u32>> = const { RefCell::new(vec![]) };
}
fn clock() -> u32 { DAY.get() }
fn take_asked() -> Vec<u32> { ASKED.take() }

const REVIEW: &str = include_str!("fixtures/review.json");
const CASE: &str = include_str!("../../app/daily/2026-12-26.json");
const BUILD: &str = include_str!("../../app/daily/2026-12-27.json");

/// What the website has for a day.
fn published(day: u32) -> Answer {
    let file = format!("{}/../app/daily/{}.json", env!("CARGO_MANIFEST_DIR"), iso(day));
    std::fs::read_to_string(file).map_or(Answer::Missing, Answer::File)
}

struct Phone { rt: Runtime<Game>, height: f32 }

impl Phone {
    /// A phone with nothing downloaded yet.
    fn bare(prefs: Prefs) -> Phone { Phone::sized(prefs, (402.0, 874.0)) }
    fn sized(prefs: Prefs, size: (f32, f32)) -> Phone {
        take_asked();
        let fetch = Box::new(|day| ASKED.with_borrow_mut(|a| a.push(day)));
        let prefs = Rc::new(RefCell::new(Some(prefs)));
        let mut rt = crate::app().init(move || Game::new(prefs.take().expect("one phone"), clock, fetch)).headless_runtime(size, Env::new(true, 3.0));
        // iPhones with a home button have a small status bar and nothing at the bottom.
        rt.set_safe_area(if size.1 < 700.0 { [20.0, 0.0, 0.0, 0.0] } else { [62.0, 0.0, 34.0, 0.0] });
        rt.frame(0.0);
        Phone { rt, height: size.1 }
    }
    /// A phone that has everything on the website.
    fn new(prefs: Prefs) -> Phone {
        let mut p = Phone::bare(prefs);
        p.download(published);
        p
    }
    fn with(text: &str) -> Phone {
        let mut p = Phone::bare(Prefs::memory());
        p.s().arrived(clock(), Answer::File(text.to_owned()));
        p.settle();
        p
    }
    /// Answers every question the app has for the website.
    fn download(&mut self, site: impl Fn(u32) -> Answer) -> Vec<u32> {
        let mut all = vec![];
        loop {
            let asked = take_asked();
            if asked.is_empty() { break }
            for day in asked { all.push(day); self.s().arrived(day, site(day)); }
        }
        self.settle();
        all
    }
    /// The game, to change it without a tap. The next frame draws it again.
    fn s(&mut self) -> &mut Game {
        self.rt.invalidate();
        &mut self.rt.state
    }
    fn settle(&mut self) { for _ in 0..40 { self.rt.frame(1.0 / 60.0); } }
    fn wait(&mut self, seconds: f32) { for _ in 0..(seconds * 60.0) as usize { self.rt.frame(1.0 / 60.0); } }
    fn find(&self, key: &str) -> Option<[f32; 4]> {
        Some(self.rt.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some(key))?.rect)
    }
    fn words(&self) -> String { self.rt.elements().into_iter().filter(|e| !e.exiting).filter_map(|e| e.text).collect::<Vec<_>>().join("\n") }
    fn sees(&self, words: &str) { assert!(self.words().contains(words), "{words:?} isn't in:\n{}", self.words()) }
    /// Scrolls the element into view, then taps the middle of it.
    fn tap(&mut self, key: &str) {
        self.settle();
        let middle = |p: &Phone| { let [x, y, w, h] = p.find(key).unwrap_or_else(|| panic!("no {key} on {:?}", p.rt.state.screen)); (x + w / 2.0, y + h / 2.0) };
        for _ in 0..60 {
            let (_, y) = middle(self);
            let by = if y > self.height - 134.0 && key != "next" && key != "yes" && key != "no" { 300.0 } else if y < 130.0 && key != "close" { -300.0 } else { break };
            self.rt.wheel_xy(200.0, self.height / 2.0, 0.0, -by);
            self.settle();
        }
        let (x, y) = middle(self);
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.settle();
    }
    fn tiles(&mut self, tiles: &[u8]) { for t in tiles { self.tap(&format!("tile-{t}")) } }
    fn check(&mut self) { self.tap("next"); self.wait(2.0) }
    fn puzzle(&self) -> std::sync::Arc<Puzzle> { self.rt.state.cur.as_ref().expect("a puzzle is open").p.clone() }
    fn pick(&mut self, picks: [u8; 3]) { for (i, x) in picks.iter().enumerate() { if self.rt.state.cur.as_ref().unwrap().m.pick[i].is_none() { self.tap(&format!("pick-{i}-{x}")) } } }
    /// Plays the open puzzle without a mistake.
    fn finish(&mut self) {
        let p = self.puzzle();
        let cost = format!("option-{}", p.cost.answer);
        match &p.kind {
            Kind::Build(b) => {
                self.tiles(&[0, 1, 2, 3, 4]);
                self.check();
                self.tap("next");
                self.tap(&cost);
                self.tap("next");
                self.tap(&format!("option-{}", b.steer.answer));
            }
            Kind::Review(pr, _) => {
                self.tap(&format!("line-{}", pr.answer));
                self.tap("next");
                self.tap(&cost);
            }
            Kind::Case(_, h, _) => {
                self.tap(&cost);
                self.tap("next");
                for x in &h.answer { self.tap(&format!("thing-{x}")) }
                self.tap("next");
            }
        }
        self.tap("next");
        if let Some(r) = p.reply() {
            self.pick(r.parts.each_ref().map(|x| x.answer));
            self.tap("next");
            self.tap("next");
            self.tap(if r.ok { "yes" } else { "no" });
            if let Some((line, _)) = &r.bug { self.tap(&format!("hunt-{line}")) }
            self.tap("next");
        }
        self.wait(1.2);
        assert_eq!(self.rt.state.screen, Screen::Result);
    }
}

fn store(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lgtm-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("prefs.json")
}

#[test]
fn a_case_by_touch_is_saved_and_played_once() {
    let path = store("case");
    let mut p = Phone::new(Prefs::at(&path));
    p.sees("New here?");
    p.tap("read");
    assert_eq!(p.rt.state.screen, Screen::Lesson);
    p.tap("forward");
    assert_eq!(p.rt.state.frame, 1);
    p.tap("next");
    let puzzle = p.puzzle();
    let Kind::Case(_, h, r) = &puzzle.kind else { panic!("the first day is a case") };
    let wrong = u8::from(puzzle.cost.answer == 0);
    p.tap(&format!("option-{wrong}"));
    p.sees("One try left.");
    p.tap(&format!("option-{}", puzzle.cost.answer));
    p.tap("next");
    // Closed halfway through a step, then opened without a connection.
    p.tap(&format!("thing-{}", h.answer[0]));
    drop(p);
    let mut p = Phone::bare(Prefs::at(&path));
    assert_eq!(p.rt.state.got, Got::Ready);
    p.tap("go");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().m.held, [h.answer[0]]);
    if h.answer.len() > 1 {
        p.tap("next");
        p.sees("Right so far, but there’s more. Two tries left.");
    }
    for x in &h.answer[1..] { p.tap(&format!("thing-{x}")) }
    p.tap("next");
    p.tap("next");
    // The first comment gets one part wrong, which is crossed out while the others stay.
    let answer = r.parts.each_ref().map(|x| x.answer);
    p.pick([(answer[0] + 1) % 3, answer[1], answer[2]]);
    p.tap("next");
    p.sees("2 of 3 right. Two tries left.");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().m.pick, [None, Some(answer[1]), Some(answer[2])]);
    p.tap(&format!("pick-0-{}", (answer[0] + 1) % 3));
    assert_eq!(p.rt.state.cur.as_ref().unwrap().m.pick[0], None, "a wrong choice can't be picked again");
    p.pick(answer);
    p.tap("next");
    p.sees("Second draft, much clearer");
    p.tap("next");
    p.tap(if r.ok { "yes" } else { "no" });
    if let Some((line, _)) = &r.bug { p.tap(&format!("hunt-{line}")) }
    p.wait(2.0);
    assert!(p.find("stamp").is_some() && p.find("recovery").is_some());
    p.tap("next");
    let score = p.rt.state.log[0].score;
    assert_eq!(u32::from(score), crate::engine::review_score(if h.answer.len() > 1 { 2 } else { 1 }, 2, 2, 1));
    let shared = p.rt.state.share_text().unwrap();
    p.tap("answers");
    p.sees("What to tell your agent");
    p.tap("done");
    p.sees(&format!("{score} out of 100"));
    // It can't be played again, but it can be looked at.
    p.s().play_daily();
    assert_eq!(p.rt.state.screen, Screen::Home);
    drop(p);
    let mut p = Phone::bare(Prefs::at(&path));
    p.tap("go");
    assert_eq!((p.rt.state.screen, p.rt.state.share_text().unwrap()), (Screen::Result, shared));
}

#[test]
fn a_build_by_touch() {
    DAY.set(FIRST + 1);
    let mut p = Phone::with(BUILD);
    p.tap("go");
    p.tiles(&[0, 5, 2, 3, 4]);
    p.tap("next");
    assert!(p.rt.state.motion.busy(), "the lines turn over");
    p.wait(2.0);
    assert_eq!(p.rt.state.cur.as_ref().unwrap().m.marks(), [[2, 0, 2, 2, 2]]);
    p.sees("Trap");
    p.tiles(&[1]);
    p.check();
    p.sees("Solved in 2 tries");
    p.tap("next");
    assert!(p.find("peek").is_some(), "the finished code shows above the question");
    let puzzle = p.puzzle();
    let Kind::Build(b) = &puzzle.kind else { panic!("the second day is a build") };
    p.tap(&format!("option-{}", puzzle.cost.answer));
    p.tap("next");
    p.tap(&format!("option-{}", b.steer.answer));
    p.tap("next");
    let text = p.rt.state.share_text().unwrap();
    assert!(text.starts_with(&format!("👍 LGTM #2 {}\n90/100 “Approved with one nit”\n\n🟩🪤🟩🟩🟩\n🟩🟩🟩🟩🟩\n\n💸 Priced it first try\n🤖 Caught the agent red-handed\n⚡ ", puzzle.title)), "{text}");
    assert!(text.ends_with("\nhttps://drsullivan13.github.io/lgtm/"), "{text}");
}

#[test]
fn a_review_by_touch() {
    let mut p = Phone::with(REVIEW);
    p.tap("go");
    let puzzle = p.puzzle();
    let Kind::Review(pr, r) = &puzzle.kind else { panic!("the fixture is a review") };
    let cold = (0..pr.code.len() as u8).find(|i| i.abs_diff(pr.answer) > 2 && !pr.code[usize::from(*i)].trim().is_empty()).unwrap();
    p.tap(&format!("line-{cold}"));
    p.sees("3 tries left. “Close” means within two lines.");
    p.tap(&format!("line-{}", pr.answer));
    p.sees("Got it on the second look");
    p.tap("next");
    p.tap(&format!("option-{}", puzzle.cost.answer));
    p.tap("next");
    p.pick(r.parts.each_ref().map(|x| x.answer));
    p.tap("next");
    p.tap("next");
    p.tap(if r.ok { "no" } else { "yes" });
    assert_eq!(p.rt.state.just, Some(Just::Judged));
    p.tap("next");
    let text = p.rt.state.share_text().unwrap();
    let ship = if r.ok { "🛑 Blocked perfectly good code" } else { "🐛 Shipped a sneaky bug" };
    assert!(text.contains(&format!("\n\n🔍 ⬛🟩\n💸 🟩\n💬 🟩🟩🟩\n{ship}\n\n⚡ ")), "{text}");
}

#[test]
fn a_miss_by_hand_gets_a_hint_and_keeps_what_was_picked() {
    let mut p = Phone::with(include_str!("../../app/daily/2026-12-28.json"));
    p.tap("go");
    let q = p.puzzle();
    let Kind::Case(_, h, _) = &q.kind else { panic!("Monday is a case") };
    p.tap(&format!("option-{}", q.cost.answer));
    p.tap("next");
    p.sees(h.row.as_ref().unwrap());
    for name in &h.names { p.sees(name) }
    p.sees("with a hint after each miss");
    p.tap("thing-0");
    p.tap("thing-2");
    p.tap("next");
    p.sees(&h.hints[0]);
    // The same answer can't be sent again by accident.
    p.tap("next");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().m.hands, [[0, 2]]);
    // The lesson is one tap away, and the puzzle is as it was after it.
    p.tap("review");
    assert_eq!(p.rt.state.screen, Screen::Lesson);
    p.sees("Back to the puzzle");
    p.tap("next");
    assert_eq!((p.rt.state.screen, &p.rt.state.cur.as_ref().unwrap().m.held[..]), (Screen::Play, &[0, 2][..]));
    p.tap("thing-3");
    p.tap("next");
    p.sees(&h.hints[1]);
    assert!(!p.words().contains(&h.hints[0]));
    for x in [2, 3, 4] { p.tap(&format!("thing-{x}")) }
    p.tap("next");
    p.sees("Got there");
}

#[test]
fn every_kind_can_be_lost() {
    for text in [CASE, BUILD, REVIEW] {
        let mut p = Phone::with(text);
        p.tap("go");
        let q = p.puzzle();
        let wrong: Vec<u8> = (0..4).filter(|i| *i != q.cost.answer).collect();
        let costs = |p: &mut Phone| { for x in &wrong[..2] { p.tap(&format!("option-{x}")) } p.tap("next") };
        match &q.kind {
            Kind::Build(b) => {
                for _ in 0..5 { p.tiles(&[1, 0, 5, 6, 7]); p.check() }
                p.sees("Out of tries. Here’s how it goes");
                p.tap("next");
                costs(&mut p);
                for x in (0..b.steer.options.len() as u8).filter(|x| *x != b.steer.answer).take(2) { p.tap(&format!("option-{x}")) }
                p.tap("next");
            }
            Kind::Review(pr, _) => {
                for i in (0..pr.code.len()).filter(|i| *i != usize::from(pr.answer) && !pr.code[*i].trim().is_empty()).take(4) { p.tap(&format!("line-{i}")) }
                p.sees("It slipped past you");
                p.tap("next");
                costs(&mut p);
            }
            Kind::Case(_, h, _) => {
                costs(&mut p);
                assert_eq!((&h.answer[..], h.open), (&[0, 1][..], Some(4)));
                for x in [3, 2, 1] { p.tap(&format!("thing-{x}")); p.tap("next") }
                p.sees("Here’s how it goes");
                p.tap("next");
            }
        }
        if let Some(r) = q.reply() {
            // Three choices and three tries, so the third always lands.
            for n in 1..=3 { p.pick(r.parts.each_ref().map(|x| (x.answer + n) % 3)); p.tap("next") }
            p.sees("Third draft, but it lands");
            p.tap("next");
            p.tap(if r.ok { "no" } else { "yes" });
            p.wait(1.2);
            if let Some((bug, _)) = &r.bug {
                for i in (0..r.code.len()).filter(|i| *i != usize::from(*bug) && !r.code[*i].trim().is_empty()).take(2) { p.tap(&format!("hunt-{i}")) }
                p.sees("× You shipped a bug");
            }
            p.tap("next");
        }
        let score = p.rt.state.log[0].score;
        assert!(score < 40, "{score}");
        let start = if q.reply().is_some_and(|r| !r.ok) { "🐛 LGTM #" } else { "👀 LGTM #" };
        assert!(p.rt.state.share_text().unwrap().starts_with(start));
    }
}

#[test]
fn a_streak_history_and_past_results() {
    let mut p = Phone::new(Prefs::memory());
    for n in 0..3 {
        DAY.set(FIRST + n);
        p.s().came_back();
        p.download(published);
        p.tap("go");
        p.finish();
        p.tap("done");
    }
    assert_eq!((p.rt.state.streak(), p.rt.state.best_streak()), (3, 3));
    p.sees("3 days in a row");
    p.sees("3 puzzles played");
    p.tap("history");
    p.sees("3 puzzles played");
    p.sees("December 2026");
    p.tap(&format!("day-{}", FIRST + 1));
    assert_eq!((p.rt.state.screen, p.rt.state.cur.as_ref().unwrap().m.day), (Screen::Result, FIRST + 1));
    let text = p.rt.state.share_text().unwrap();
    assert!(text.starts_with("👍 LGTM #2 ") && !text.contains("in a row"), "{text}");
    p.tap("done");
    assert_eq!(p.rt.state.screen, Screen::History);
    p.sees("What you’ve learned");
    p.tap(&format!("learned-{FIRST}"));
    assert_eq!((p.rt.state.screen, p.rt.state.cur.as_ref().unwrap().m.day), (Screen::Result, FIRST));
    p.tap("done");
    assert_eq!(p.rt.state.screen, Screen::History);
    // December is the first month, and January hasn't come.
    p.tap("forward");
    p.tap("back");
    p.sees("December 2026");
    p.tap("close");
    assert_eq!(p.rt.state.screen, Screen::Home);
    DAY.set(FIRST + 7);
    p.tap("history");
    p.sees("January 2027");
    p.tap("back");
    p.sees("December 2026");
}

#[test]
fn a_past_result_starts_with_what_to_take_away() {
    let mut p = Phone::new(Prefs::memory());
    DAY.set(FIRST);
    p.s().came_back();
    p.download(published);
    p.tap("go");
    p.finish();
    p.tap("done");
    p.tap("history");
    p.tap(&format!("day-{FIRST}"));
    let q = p.puzzle();
    let t = q.takeaway.as_ref().unwrap();
    for words in [&t.say, &t.why, &t.place] { p.sees(words) }
    // It comes after the score, and before everything else.
    let y = |p: &Phone, key: &str| p.find(key).unwrap()[1];
    assert!(y(&p, "score") < y(&p, "takeaway") && y(&p, "takeaway") < y(&p, "bubble") && y(&p, "bubble") < y(&p, "answers"));
    // The lesson leads back to the result, and the result still leads back to the history.
    for back in ["next", "close"] {
        p.tap("review");
        assert_eq!((p.rt.state.screen, p.rt.state.frame), (Screen::Lesson, 0));
        p.sees("Back to your result");
        p.tap(back);
        assert_eq!(p.rt.state.screen, Screen::Result);
    }
    assert_eq!(p.rt.state.entry(FIRST).unwrap().score, 100);
    p.tap("done");
    assert_eq!(p.rt.state.screen, Screen::History);
}

#[test]
fn a_puzzle_without_a_takeaway_shows_its_idea() {
    // A day with no puzzle gets a lesson from the library, which has no takeaway and is never asked for again.
    DAY.set(FIRST);
    let mut p = Phone::bare(Prefs::memory());
    p.download(|_| Answer::Missing);
    p.tap("go");
    p.finish();
    let q = p.puzzle();
    assert!(q.takeaway.is_none());
    p.sees("What to take away");
    p.sees(&q.idea[0]);
    p.sees("See the lesson again");
    p.tap("done");
    p.tap("history");
    assert!(!p.words().contains("What you’ve learned"));
    p.s().open();
    assert!(!p.download(published).contains(&FIRST));
    // Half a takeaway is left out.
    assert!(puzzle::read(&CASE.replacen("\"where\"", "\"were\"", 1)).unwrap().takeaway.is_none());
}

#[test]
fn practice_counts_for_the_library_only() {
    let path = store("practice");
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("library");
    p.tap("lesson-7");
    p.tap("close");
    assert_eq!(p.rt.state.screen, Screen::Library);
    p.tap("lesson-7");
    p.tap("next");
    p.tap("close");
    assert_eq!(p.rt.state.screen, Screen::Library);
    p.tap("lesson-7");
    p.tap("next");
    p.finish();
    assert!(p.rt.state.log.is_empty());
    assert_eq!((p.rt.state.best(7), p.rt.state.streak()), (Some(100), 0));
    let text = p.rt.state.share_text().unwrap();
    assert!(!text.contains("in a row") && !text.contains('#'), "{text}");
    p.tap("done");
    assert_eq!(p.rt.state.screen, Screen::Library);
    p.sees("1 of 14 lessons done");
    p.tap("close");
    assert_eq!(p.rt.state.screen, Screen::Home);
    drop(p);
    let p = Phone::bare(Prefs::at(&path));
    assert_eq!(p.rt.state.best(7), Some(100));
}

#[test]
fn mornings_work_offline() {
    let path = store("offline");
    let mut p = Phone::bare(Prefs::at(&path));
    p.sees("Getting today’s puzzle.");
    assert_eq!(p.download(published), [FIRST, FIRST + 1, FIRST + 2, FIRST + 3]);
    drop(p);
    // Three mornings later, with no connection.
    DAY.set(FIRST + 3);
    let mut p = Phone::bare(Prefs::at(&path));
    p.download(|_| Answer::Failed);
    assert_eq!(p.rt.state.got, Got::Ready);
    p.tap("go");
    p.finish();
    p.tap("done");
    // The fourth isn't there.
    DAY.set(FIRST + 4);
    p.s().came_back();
    p.download(|_| Answer::Failed);
    p.sees("No puzzle yet");
    assert!(p.find("go").is_none());
    p.tap("again");
    p.sees("Getting today’s puzzle.");
    p.download(published);
    assert_eq!(p.rt.state.got, Got::Ready);
    // Coming back to the app tries again too.
    DAY.set(FIRST + 8);
    p.s().came_back();
    p.download(|_| Answer::Failed);
    p.s().came_back();
    assert_eq!(take_asked(), [FIRST + 8]);
}

#[test]
fn a_missing_day_is_the_same_lesson_for_everyone() {
    let path = store("spare");
    DAY.set(FIRST + 20);
    let mut p = Phone::bare(Prefs::at(&path));
    p.download(|_| Answer::Missing);
    let lesson = lessons::all().lessons[21 % 14].puzzle();
    p.sees(&lesson.title);
    p.tap("go");
    p.finish();
    assert!(p.rt.state.share_text().unwrap().starts_with(&format!("👍 LGTM #21 {}", lesson.title)));
    drop(p);
    let p = Phone::bare(Prefs::at(&path));
    assert_eq!(p.rt.state.past(FIRST + 20).unwrap().p.title, lesson.title);
}

#[test]
fn a_correction_arrives_until_someone_starts() {
    let fixed = CASE.replacen("\"title\":\"", "\"title\":\"New ", 1);
    let site = |text: String| move |day| if day == FIRST { Answer::File(text.clone()) } else { Answer::Failed };
    let mut p = Phone::new(Prefs::memory());
    // Looking at the lesson doesn't start it.
    p.tap("read");
    p.tap("close");
    p.s().open();
    p.download(site(fixed.clone()));
    p.sees("New ");
    p.tap("go");
    // It's open, so it stays, even before the first move.
    p.s().open();
    p.s().arrived(FIRST, Answer::File(CASE.to_owned()));
    assert!(p.puzzle().title.starts_with("New ") && p.rt.state.puzzle(FIRST).unwrap().title.starts_with("New "));
    take_asked();
    p.tap("option-0");
    p.tap("close");
    p.s().open();
    assert!(!take_asked().contains(&FIRST), "a puzzle that was started isn't downloaded again");
    p.s().arrived(FIRST, Answer::File(CASE.to_owned()));
    assert!(p.rt.state.puzzle(FIRST).unwrap().title.starts_with("New "));
}

#[test]
fn puzzles_for_a_newer_app_ask_for_an_update() {
    for text in [CASE.replacen("\"v\":1", "\"v\":2", 1), CASE.replacen("\"kind\":\"case\"", "\"kind\":\"duel\"", 1)] {
        assert_eq!(puzzle::read(&text), Err(Bad::New));
        let p = Phone::with(&text);
        p.sees("Time to update");
        assert!(p.find("go").is_none() && p.find("again").is_none());
    }
}

#[test]
fn broken_downloads_never_crash() {
    let p = Phone::with("<!DOCTYPE html>");
    p.sees("No puzzle yet");
    // With a good copy on the phone, a broken one changes nothing.
    let mut p = Phone::with(CASE);
    p.s().arrived(FIRST, Answer::File("{\"v\":1".into()));
    assert_eq!(p.rt.state.got, Got::Ready);

    for text in [CASE, BUILD, REVIEW] {
        // Cut short anywhere.
        for (i, _) in text.char_indices().step_by(7) { assert!(i == text.trim_end().len() || puzzle::read(&text[..i]).is_err()) }
        // Every value replaced by something else, one at a time. What still reads must be playable.
        let whole = rune::rune_json::parse_owned(text).unwrap();
        let mut n = 0;
        while let Some(changed) = replaced(&whole, n) {
            for bad in changed {
                if puzzle::read(&bad).is_ok() { walk(&bad) }
            }
            n += 1;
        }
        assert!(n > 60, "{n}");
    }
}

/// The JSON with its `n`th value replaced in several ways.
fn replaced(v: &rune::rune_json::Value, n: usize) -> Option<Vec<String>> {
    use rune::rune_json::Value;
    fn put(v: &mut Value, n: &mut usize, new: &Value) -> bool {
        if *n == 0 { *v = new.clone(); return true }
        *n -= 1;
        if let Some(list) = v.as_array_mut() { return list.iter_mut().any(|x| put(x, n, new)) }
        v.as_object_mut().is_some_and(|list| list.iter_mut().any(|(_, x)| put(x, n, new)))
    }
    [Value::Null, Value::from(99_u64), Value::from(-1_i64), Value::from(""), Value::Array(vec![]), Value::from(u64::MAX)].iter().map(|new| {
        let mut v = v.clone();
        let mut n = n;
        put(&mut v, &mut n, new).then(|| v.to_string())
    }).collect()
}

/// Draws every screen of a puzzle.
fn walk(text: &str) {
    let mut p = Phone::with(text);
    tour(&mut p, |_, _| {});
}

/// Goes through a puzzle, first wrong and then right, and stops at every screen.
fn tour(p: &mut Phone, mut look: impl FnMut(&mut Phone, &str)) {
    let mut at = |p: &mut Phone, name: &str| { p.rt.frame(1.0 / 60.0); look(p, name) };
    at(p, "home");
    if p.rt.state.cur.is_none() { p.s().read_daily() }
    let q = p.puzzle();
    for f in 0..q.viz.len() { p.s().frame = f; p.rt.frame(0.0); at(p, "lesson") }
    p.s().play();
    let cost = |p: &mut Phone, at: &mut dyn FnMut(&mut Phone, &str)| {
        at(p, "cost");
        p.s().cost((q.cost.answer + 1) % 4);
        at(p, "cost, one wrong");
        p.s().cost(q.cost.answer);
        at(p, "cost, solved");
        p.s().next_stage();
    };
    match &q.kind {
        Kind::Build(b) => {
            at(p, "build");
            for t in [1, 0, 5, 6, 7] { p.s().place(t); }
            at(p, "full");
            p.s().check();
            at(p, "marked");
            for t in 0..5 { p.s().place(t); }
            p.s().check();
            at(p, "built");
            p.s().next_stage();
            cost(p, &mut at);
            at(p, "agent");
            p.s().steer((b.steer.answer + 1) % b.steer.options.len() as u8);
            at(p, "agent, one wrong");
            p.s().steer(b.steer.answer);
            at(p, "agent, solved");
            p.s().next_stage();
        }
        Kind::Review(pr, _) => {
            at(p, "find");
            for i in (0..pr.code.len() as u8).filter(|i| *i != pr.answer).take(3) { p.s().find(i); }
            at(p, "find, wrong");
            p.s().find(pr.answer);
            at(p, "found");
            p.s().next_stage();
            cost(p, &mut at);
        }
        Kind::Case(_, h, _) => {
            cost(p, &mut at);
            at(p, "hands");
            for i in 0..h.things.len() as u8 { p.s().hold(i); }
            at(p, "hands, all held");
            p.s().try_hands();
            at(p, "hands, wrong");
            for i in 0..h.things.len() as u8 { if !h.answer.contains(&i) { p.s().hold(i); } }
            p.s().try_hands();
            at(p, "hands, solved");
            p.s().next_stage();
        }
    }
    if let Some(r) = q.reply() {
        at(p, "comment");
        for n in [1, 2, 0] {
            for (i, x) in r.parts.iter().enumerate() { p.s().pick(i, (x.answer + n) % 3); }
            p.s().post();
            at(p, "comment, sent");
        }
        p.s().next_stage();
        at(p, "verdict");
        p.s().judge(!r.ok);
        if let Some((bug, _)) = &r.bug {
            p.s().alarm();
            at(p, "alarm");
            p.s().hunt((0..r.code.len() as u8).find(|i| i != bug && !r.code[usize::from(*i)].trim().is_empty()).unwrap());
            at(p, "alarm, one wrong");
            p.s().hunt(*bug);
        }
        at(p, "judged");
        p.s().next_stage();
    }
    at(p, "result");
    if p.rt.state.due().is_some() {
        p.s().answer_recall(0);
        at(p, "recall, answered");
    }
    p.s().answers = true;
    p.s().prompt = true;
    p.rt.frame(0.0);
    at(p, "answers");
    if let Some(day) = p.rt.state.deck().first().map(|x| x.day) {
        p.s().open_card(day);
        p.s().prompt = true;
        at(p, "card");
        p.s().close();
        assert_eq!(p.rt.state.screen, Screen::Result);
    }
}

/// The home screen shows everything at once, down to its two buttons.
fn all_in_view(p: &Phone, height: f32, name: &str) {
    let [_, y, _, h] = p.find("history").unwrap();
    assert!((y + h - height).abs() < 60.0 && y + h <= height, "{name}: the buttons end at {} of {height}", y + h);
}

/// Everything stays on the screen, and everything to tap is big enough. Eight things in a row may be narrower.
fn fits(p: &mut Phone, width: f32, name: &str) {
    p.settle();
    let all = p.rt.elements();
    for e in all.iter().filter(|e| !e.exiting) {
        let r = e.rect;
        let rays = r[2] > 1000.0;
        assert!(rays || r[0] >= -0.5 && r[0] + r[2] <= width + 0.5, "{name}: {:?} {:?} is off the side at {r:?}", e.key, e.text);
        if e.role == "button" || e.role == "slider" || e.role == "link" {
            // On the narrowest phone, seven days in a row can't reach 44 points either.
            let narrow = e.key.as_deref().is_some_and(|k| k.starts_with("thing-") || k.starts_with("day-") && width < 375.0);
            assert!(r[3] >= 43.9 && r[2] >= if narrow { 31.0 } else { 43.9 }, "{name}: {:?} is only {r:?}", e.key);
            assert!(e.accessible_name.as_ref().is_some_and(|n| !n.trim().is_empty()), "{name}: {:?} has no name", e.key);
        }
    }
}

#[test]
fn every_screen_fits_with_big_enough_targets() {
    let mut texts: Vec<_> = (0..).map_while(|n| if let Answer::File(t) = published(FIRST + n) { Some(t) } else { None }).collect();
    assert!(texts.len() >= 9);
    texts.push(REVIEW.to_owned());
    // More puzzles to try, in development.
    if let Ok(dir) = std::env::var("LGTM_MORE") { texts.extend(std::fs::read_dir(dir).unwrap().map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())) }
    // The approved phone, and the narrowest one that iOS 15 runs on.
    for (width, height) in [(320.0, 568.0), (375.0, 667.0), (402.0, 874.0)] {
        for text in &texts {
            // They also played it two days ago, so its recall question is due.
            DAY.set(FIRST + 2);
            let mut p = Phone::sized(saved(&format!("{}}}", scores(&[(FIRST, 90)]))), (width, height));
            p.s().stocked(FIRST, text);
            p.s().arrived(FIRST + 2, Answer::File(text.clone()));
            let title = puzzle::read(text).unwrap().title;
            tour(&mut p, |p, at| {
                fits(p, width, &format!("{title}, {at}, {width}"));
                if at == "home" { all_in_view(p, height, &title) }
            });
            p.s().close();
            fits(&mut p, width, "home, played");
            all_in_view(&p, height, "played");
            p.s().library();
            fits(&mut p, width, "library");
            p.s().history();
            fits(&mut p, width, "history");
        }
        for (id, l) in lessons::all().lessons.iter().enumerate() {
            let mut p = Phone::sized(Prefs::memory(), (width, height));
            p.s().practice(id);
            tour(&mut p, |p, at| fits(p, width, &format!("{}, {at}, {width}", l.title)));
        }
    }
}

/// What version 0.1 saved: the moves next to the score, a lesson number, and no list of runs.
const OLD: &str = r#"{"log":[{"id":0,"day":20810,"stage":2,"slots":[null,null,null,null,null],"next":null,"tries":[[0,5,2,3,4],[0,1,2,3,4]],"cost":[1],"steer":[1],"bank":[0,1,2,3,4,5,6,7],"opts":[0,1,2,3],"score":90},
{"id":1,"day":20811,"stage":2,"slots":[null,null,null,null,null],"next":null,"tries":[[0,1,2,3,4]],"cost":[0],"steer":[0],"bank":[0,1,2,3,4,5,6,7],"opts":[0,1,2,3],"score":100},
{"id":2,"day":20812,"stage":2,"slots":[null,null,null,null,null],"next":null,"tries":[[0,1,2,3,4]],"cost":[1],"steer":[0],"bank":[0,1,2,3,4,5,6,7],"opts":[0,1,2,3],"score":80}],
"daily":{"id":3,"day":20813,"stage":0,"slots":[0,null,null,null,null],"next":1,"tries":[],"cost":[],"steer":[],"bank":[0,1,2,3,4,5,6,7],"opts":[0,1,2,3],"score":0}}"#;

fn saved(text: &str) -> Prefs {
    let mut prefs = Prefs::memory();
    prefs.set("progress", text).unwrap();
    prefs
}

#[test]
fn old_saves_still_count() {
    let mut p = Phone::new(saved(OLD));
    assert_eq!((p.rt.state.streak(), p.rt.state.best(0), p.rt.state.best(2)), (3, Some(90), Some(80)));
    assert!(p.rt.state.daily.is_none(), "today is the shared puzzle now");
    p.tap("history");
    p.tap("day-20810");
    p.sees("Before puzzle 1");
    p.sees("Binary search");
    let text = p.rt.state.share_text().unwrap();
    assert!(text.starts_with("👍 LGTM Binary search\n90/100 "), "{text}");
    p.tap("done");
    p.tap("close");
    p.tap("go");
    p.finish();
    assert!(p.rt.state.share_text().unwrap().contains("\n🔥 4 days in a row\n"));
    p.tap("done");
    p.tap("history");
    // The numbers are about the shared puzzles, as on the web.
    p.sees("One puzzle played");
}

#[test]
fn damaged_saves_keep_what_they_can() {
    for text in ["", "[]", "{", "{\"log\":7,\"daily\":[],\"runs\":{}}", "{\"log\":[{\"id\":99}],\"daily\":{\"id\":0,\"tries\":[[9]]}}"] {
        let p = Phone::new(saved(text));
        assert!(p.rt.state.log.is_empty() && p.rt.state.daily.is_none() && p.rt.state.got == Got::Ready);
    }
    // One entry lost its moves. Its score still counts, and the others are whole.
    let mut p = Phone::new(saved(&OLD.replacen("[[0,1,2,3,4]]", "[[0,1,2,3,4],[7]]", 1)));
    assert_eq!((p.rt.state.log.len(), p.rt.state.streak()), (3, 3));
    p.tap("history");
    p.tap("day-20811");
    assert_eq!(p.rt.state.screen, Screen::History);
    // Moves that don't belong to the puzzle are dropped, and it's dealt again.
    let case = r#"{"log":[],"daily":{"id":null,"day":20813,"stage":1,"cost":[9,9],"held":[77]},"runs":[]}"#;
    let mut p = Phone::new(saved(case));
    p.tap("go");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().m.stage, 0);
    // Every number of a real save changed, one at a time.
    for (i, _) in OLD.match_indices(|c: char| c.is_ascii_digit()) {
        for x in ["9", "null", "-1"] { drop(Phone::new(saved(&format!("{}{x}{}", &OLD[..i], &OLD[i + 1..])))) }
    }
}

#[test]
fn motion_runs_once_and_lands() {
    let mut p = Phone::with(CASE);
    p.tap("go");
    let q = p.puzzle();
    let Kind::Case(_, h, r) = &q.kind else { unreachable!() };
    p.s().cost(q.cost.answer);
    p.s().next_stage();
    for i in &h.answer { p.s().hold(*i); }
    p.rt.frame(0.0);
    p.tap("next");
    p.wait(3.5);
    assert!((p.rt.state.motion.race() - 1.0).abs() < 1e-9);
    p.tap("again");
    assert!(p.rt.state.motion.race() < 1.0, "it runs again when asked");
    p.wait(3.0);
    assert!((p.rt.state.motion.race() - 1.0).abs() < 1e-9);
    p.tap("next");
    p.pick(r.parts.each_ref().map(|x| x.answer));
    p.tap("next");
    p.tap("next");
    p.tap(if r.ok { "yes" } else { "no" });
    if let Some((line, _)) = &r.bug { p.tap(&format!("hunt-{line}")) }
    // The chart waits until it's on screen.
    p.rt.wheel_xy(200.0, 400.0, 0.0, -900.0);
    p.wait(3.0);
    assert_eq!(p.rt.state.motion.recover(2), (1.0, 0.0, 1.0));
    p.tap("next");
    p.wait(1.5);
    assert!(p.rt.state.motion.glow);
}

#[test]
fn coming_back_on_a_new_day() {
    let mut p = Phone::new(Prefs::memory());
    p.tap("go");
    p.finish();
    p.s().came_back();
    assert_eq!(p.rt.state.screen, Screen::Result, "the same day stays put");
    DAY.set(FIRST + 1);
    p.s().came_back();
    assert_eq!(p.rt.state.screen, Screen::Home);
    // In the middle of a puzzle, it stays, and the score goes to the day it was started.
    p.download(published);
    p.tap("go");
    DAY.set(FIRST + 2);
    p.s().came_back();
    assert_eq!(p.rt.state.screen, Screen::Play);
    p.finish();
    assert_eq!(p.rt.state.log.last().unwrap().day, FIRST + 1);
}

#[test]
fn words_and_numbers() {
    assert_eq!([commas(20), commas(1_000), commas(3_200_000_000)], ["20", "1,000", "3,200,000,000"]);
    assert_eq!([100, 90, 80, 79, 60, 59, 40, 39].map(verdict), [
        "Safe to ship on a Friday", "Approved with one nit", "Approved with one nit", "Works on my machine",
        "Works on my machine", "Passed after I re-ran CI", "Passed after I re-ran CI", "Rolled back before standup",
    ]);
}

#[test]
fn less_motion_and_larger_text() {
    let mut p = Phone::with(BUILD);
    p.rt.set_system_reduced_motion(true);
    p.settle();
    p.tap("go");
    p.tiles(&[0, 5, 2, 3, 4]);
    p.tap("next");
    assert!(!p.rt.state.motion.busy());
    p.sees("Trap");

    for text in [CASE, BUILD, REVIEW] {
        let mut p = Phone::with(text);
        p.rt.set_system_text_scale(1.6);
        tour(&mut p, |p, at| fits(p, 402.0, &format!("large text, {at}")));
        p.s().history();
        fits(&mut p, 402.0, "large text, history");
        p.s().library();
        fits(&mut p, 402.0, "large text, library");
        // On a small phone the home screen is taller than the phone then, and scrolls to its buttons.
        let mut p = Phone::sized(Prefs::memory(), (320.0, 568.0));
        p.rt.set_system_text_scale(1.6);
        p.s().arrived(FIRST, Answer::File(text.to_owned()));
        fits(&mut p, 320.0, "large text, small phone");
        assert!(p.find("history").unwrap()[1] > 568.0);
        p.rt.wheel_xy(160.0, 300.0, 0.0, -2000.0);
        p.settle();
        all_in_view(&p, 568.0, "large text, scrolled");
        p.tap("library");
        assert_eq!(p.rt.state.screen, Screen::Library);
    }
}

/// Goes to the last round of a puzzle.
fn last_round(p: &mut Phone) -> std::sync::Arc<Puzzle> {
    p.tap("go");
    let q = p.puzzle();
    let r = q.reply().unwrap();
    match &q.kind {
        Kind::Case(_, h, _) => {
            p.s().cost(q.cost.answer);
            p.s().next_stage();
            for i in &h.answer { p.s().hold(*i); }
            p.s().try_hands();
        }
        Kind::Review(pr, _) => {
            p.s().find(pr.answer);
            p.s().next_stage();
            p.s().cost(q.cost.answer);
        }
        Kind::Build(_) => unreachable!(),
    }
    p.s().next_stage();
    for (i, x) in r.parts.iter().enumerate() { p.s().pick(i, x.answer); }
    p.s().post();
    p.s().next_stage();
    p.settle();
    q
}

#[test]
fn a_bug_has_to_be_found() {
    let review = REVIEW.replacen("\"ok\":true", "\"ok\":false,\"a\":2,\"now\":\"  ids = [1]\"", 1);
    // Merge or block, the lines tapped as an offset from the bug, the round's score, what it says and what's shared.
    type Way = (bool, &'static [u8], u32, &'static str, &'static str);
    let ways: [Way; 6] = [
        (false, &[0], 1, "✓ You caught it", "🛡️ Caught a sneaky bug"),
        (false, &[1, 0], 1, "✓ You caught it", "🛡️ Caught a sneaky bug"),
        (false, &[1, 2], 2, "✓ You blocked it, but the bug hid from you", "🛡️ Blocked a bug I couldn’t find"),
        (true, &[0], 0, "× You found it, but it had already shipped", "🐛 Shipped a sneaky bug, then found it"),
        (true, &[1, 0], 0, "× You found it, but it had already shipped", "🐛 Shipped a sneaky bug, then found it"),
        (true, &[1, 2], 0, "× You shipped a bug", "🐛 Shipped a sneaky bug"),
    ];
    for text in [CASE, &review] {
        for (merge, taps, points, said, shared) in ways {
            let mut p = Phone::with(text);
            let q = last_round(&mut p);
            let (bug, fixed) = q.reply().unwrap().bug.as_ref().unwrap();
            let n = q.reply().unwrap().code.len() as u8;
            p.tap(if merge { "yes" } else { "no" });
            if merge {
                // The stamp stays for a second, and nothing can be tapped.
                assert!(p.rt.state.motion.busy() && p.find("stamp").is_some() && p.find("alarm").is_none());
                p.wait(1.2);
            }
            p.sees(if merge { "Not so fast" } else { "Good call" });
            p.sees("There’s one sneaky bug in here");
            p.sees("Tap the line it’s on. You have two tries.");
            assert!(p.find("next").is_none() && !p.rt.state.cur.as_ref().unwrap().over());
            for (i, by) in taps.iter().enumerate() {
                p.tap(&format!("hunt-{}", (bug + by) % n));
                if i + 1 < taps.len() { p.sees("That line is fine. One try left."); p.sees("Fine") }
            }
            p.sees(said);
            p.sees(fixed.trim());
            let c = p.rt.state.cur.clone().unwrap();
            assert_eq!((c.solved()[3], c.score()), (points, crate::engine::review_score(1, 1, 1, points)), "{said}");
            p.tap("next");
            p.wait(1.5);
            p.sees("How it went");
            let text = p.rt.state.share_text().unwrap();
            assert!(text.contains(&format!("\n{shared}\n")), "{text}");
            assert_eq!((text.starts_with("🐛 LGTM #1 "), text.contains("“Shipped it, bug included”")), (merge, merge), "{text}");
            p.sees(if merge { "Shipped a bug" } else if points == 1 { "Caught the bug" } else { "Blocked it, didn’t find the bug" });
            assert_eq!(p.rt.state.motion.glow, !merge && c.score() >= 80, "no party for a bug");
        }
    }
}

#[test]
fn the_hunt_goes_on_after_closing_the_app() {
    let path = store("hunt");
    let mut p = Phone::new(Prefs::at(&path));
    let q = last_round(&mut p);
    let bug = q.reply().unwrap().bug.as_ref().unwrap().0;
    p.tap("yes");
    // Closed while the stamp was still down.
    drop(p);
    let mut p = Phone::bare(Prefs::at(&path));
    p.tap("go");
    p.sees("Not so fast");
    p.tap(&format!("hunt-{}", bug - 1));
    drop(p);
    let mut p = Phone::bare(Prefs::at(&path));
    p.tap("go");
    p.sees("That line is fine. One try left.");
    p.tap(&format!("hunt-{bug}"));
    p.sees("× You found it, but it had already shipped");
    p.tap("next");
    p.tap("done");
    p.sees("Shipped it, bug included");
    drop(p);
    // Played before there was a hunt: the score stays, and there's nothing to find.
    let old = std::fs::read_to_string(&path).unwrap().replace(&format!("\\\"hunt\\\":[{},{bug}]", bug - 1), "\\\"hunt\\\":null").replace("\\\"verdict\\\":true", "\\\"verdict\\\":false");
    assert!(old.contains("hunt\\\":null"), "{old}");
    std::fs::write(&path, old).unwrap();
    let p = Phone::bare(Prefs::at(&path));
    let c = p.rt.state.past(FIRST).unwrap();
    assert!(!c.hunting() && c.over());
    assert_eq!(c.solved()[3], 1);
}

#[test]
fn pattern_cards_and_a_prompt_for_any_agent() {
    let path = store("cards");
    let mut p = Phone::new(Prefs::at(&path));
    assert!(p.rt.state.deck().is_empty());
    p.tap("read");
    p.tap("deeper");
    p.tap("next");
    p.finish();
    let topic = p.puzzle().topic.clone();
    let text = p.rt.state.prompt_text().unwrap();
    assert!(text.starts_with(&format!("I just practiced this pattern: {topic}. Keep one stretch of the list")) && text.ends_with(&p.puzzle().tip), "{text}");
    p.tap("prompt");
    p.sees("Before you change anything, ask me one question");
    p.tap("copy-prompt");
    p.sees("Copied");
    assert_eq!(p.rt.state.copied, Some(true));
    p.tap("agent-0");
    p.tap("agent-1");
    p.tap("card");
    assert_eq!(p.rt.state.screen, Screen::Card);
    p.sees("Its shape");
    p.sees("Watch out for");
    assert_eq!(p.rt.state.prompt_text().unwrap(), text);
    p.tap("deeper");
    // A card closes to where it was opened: this result, or the library.
    p.tap("close");
    assert_eq!((p.rt.state.screen, p.puzzle().topic.clone()), (Screen::Result, topic));
    p.tap("done");
    p.sees("1 card and 14 lessons");
    // The next day has the same pattern, so there's still one card.
    DAY.set(FIRST + 2);
    p.s().came_back();
    p.download(published);
    p.tap("go");
    p.finish();
    p.tap("done");
    assert_eq!(p.rt.state.deck().iter().map(|x| x.day).collect::<Vec<_>>(), [FIRST + 2]);
    p.tap("library");
    p.sees("Pattern cards");
    p.tap(&format!("card-{}", FIRST + 2));
    assert_eq!(p.rt.state.screen, Screen::Card);
    p.tap("close");
    assert_eq!(p.rt.state.screen, Screen::Library);
    drop(p);
    assert_eq!(Phone::bare(Prefs::at(&path)).rt.state.deck().len(), 1);
    assert_eq!(crate::ui::encoded("a b&c=d’é?\n(1)"), "a%20b%26c%3Dd%E2%80%99%C3%A9%3F%0A(1)");
}

/// A save with these days and scores, and nothing about how they were played.
fn scores(days: &[(u32, u8)]) -> String {
    let log: Vec<_> = days.iter().map(|(day, score)| format!(r#"{{"day":{day},"title":"","score":{score},"play":null}}"#)).collect();
    format!(r#"{{"log":[{}],"daily":null,"runs":[]"#, log.join(","))
}
/// A phone that played these days, with a case for each of them.
fn played(days: &[(u32, u8)], today: u32) -> Phone {
    DAY.set(today);
    let mut p = Phone::bare(saved(&format!("{}}}", scores(days))));
    for (day, _) in days { p.s().stocked(*day, CASE) }
    p
}

#[test]
fn an_older_puzzle_comes_back_as_one_question() {
    let path = store("recall");
    DAY.set(FIRST);
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("go");
    p.finish();
    // Nothing is due yet. Tomorrow's puzzle is already here.
    assert!(p.find("recall").is_none());
    let next = p.rt.state.puzzle(FIRST + 1).unwrap().clone();
    p.sees(&format!(": {}. {}", next.title, next.hook));
    drop(p);
    DAY.set(FIRST + 2);
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("go");
    p.finish();
    p.sees("Still got it? From 2 days ago");
    p.sees("One try. It doesn’t change today’s score.");
    let (score, text) = (p.rt.state.log[1].score, p.rt.state.share_text());
    let q = p.rt.state.puzzle(FIRST).unwrap().clone();
    let q = q.recall.as_ref().unwrap();
    p.tap(&format!("recall-{}", (q.answer + 1) % 3));
    p.sees(&format!("It slipped. {} You’ll see it again in 2 days.", q.why));
    // One try.
    p.tap(&format!("recall-{}", q.answer));
    assert_eq!(p.rt.state.recall[&FIRST], Recall { on: FIRST + 2, right: 0, ever: false });
    assert_eq!((p.rt.state.log[1].score, p.rt.state.share_text()), (score, text));
    drop(p);
    // It's still answered after the app closes, and on another day only the score shows.
    let mut p = Phone::bare(Prefs::at(&path));
    assert_eq!(p.rt.state.asked, Some(Asked { on: FIRST + 2, day: FIRST, pick: (q.answer + 1) % 3 }));
    p.tap("go");
    p.sees("It slipped.");
    p.tap("done");
    p.tap("history");
    p.tap(&format!("day-{FIRST}"));
    assert!(p.rt.state.screen == Screen::Result && p.find("recall").is_none());
}

#[test]
fn each_right_answer_makes_the_next_wait_longer() {
    let mut p = played(&[(FIRST, 100)], FIRST + 1);
    let right = p.rt.state.puzzle(FIRST).unwrap().recall.as_ref().unwrap().answer;
    let mut day = FIRST;
    for (i, wait) in [2, 7, 21, 60, 60].into_iter().enumerate() {
        DAY.set(day + wait - 1);
        assert_eq!(p.rt.state.due(), None);
        day += wait;
        DAY.set(day);
        assert_eq!(p.rt.state.due(), Some(FIRST));
        assert_eq!(p.s().answer_recall(right), Some(true));
        assert_eq!(p.s().answer_recall(right), None);
        assert_eq!(p.rt.state.recall[&FIRST], Recall { on: day, right: i as u32 + 1, ever: true });
    }
    // One wrong answer starts the wait again, but the line on the card stays.
    DAY.set(day + 60);
    assert_eq!(p.s().answer_recall((right + 1) % 3), Some(false));
    assert_eq!(p.rt.state.recall[&FIRST], Recall { on: day + 60, right: 0, ever: true });
    DAY.set(day + 61);
    assert_eq!(p.rt.state.due(), None);
    DAY.set(day + 62);
    assert_eq!(p.rt.state.due(), Some(FIRST));
}

#[test]
fn one_question_a_day_the_latest_first() {
    let mut p = played(&[(FIRST, 50), (FIRST + 1, 50), (FIRST + 2, 50), (FIRST + 9, 50)], FIRST + 9);
    p.s().recall.insert(FIRST, Recall { on: FIRST + 5, right: 0, ever: false });
    // The second day has waited longest since it was due.
    assert_eq!(p.rt.state.due(), Some(FIRST + 1));
    p.s().answer_recall(0);
    assert_eq!((p.rt.state.due(), p.s().answer_recall(1)), (Some(FIRST + 1), None));
    DAY.set(FIRST + 10);
    assert_eq!(p.rt.state.due(), Some(FIRST + 2));
    // Of two that waited as long, the older one.
    p.s().recall.insert(FIRST, Recall { on: FIRST + 2, right: 0, ever: false });
    assert_eq!(p.rt.state.due(), Some(FIRST));
}

#[test]
fn a_card_fills_up_with_strong_days_and_recalled_puzzles() {
    let days = [(FIRST, 90), (FIRST + 1, 89), (FIRST + 2, 100), (FIRST + 3, 40)];
    let mut p = played(&days, FIRST + 3);
    let topic = p.rt.state.puzzle(FIRST).unwrap().topic.clone();
    assert_eq!((p.rt.state.filled(&topic), p.rt.state.filled("Binary search")), (2, 0));
    let know = |p: &mut Phone, day, ever| { p.s().recall.insert(day, Recall { on: FIRST + 3, right: 0, ever }); p.rt.state.filled(&topic) };
    assert_eq!(know(&mut p, FIRST + 1, false), 2);
    assert_eq!(know(&mut p, FIRST + 1, true), 3);
    p.settle();
    p.tap("library");
    p.tap(&format!("card-{}", FIRST + 3));
    p.sees("3 of 5 lines filled.");
    assert_eq!(know(&mut p, FIRST, true), 4);
    assert_eq!(know(&mut p, FIRST + 2, true), 5);
    assert_eq!(know(&mut p, FIRST + 3, true), 5);
    p.settle();
    p.sees("Full sun. You own this one.");
}

#[test]
fn saves_without_recall_still_load_and_damaged_ones_keep_the_rest() {
    let start = scores(&[(FIRST, 90)]);
    let p = Phone::new(saved(&format!("{start}}}")));
    assert!(p.rt.state.log.len() == 1 && p.rt.state.recall.is_empty() && p.rt.state.asked.is_none());
    let text = format!(r#"{start},"recall":{{"x":{{"on":1,"right":0,"ever":true}},"20813":{{"on":20815,"right":1,"ever":true}},"20814":{{"on":-1,"right":0,"ever":true}},"20815":7}},"asked":{{"on":20815,"day":20813,"pick":"2"}}}}"#);
    let p = Phone::new(saved(&text));
    assert_eq!(p.rt.state.recall.iter().collect::<Vec<_>>(), [(&FIRST, &Recall { on: FIRST + 2, right: 1, ever: true })]);
    assert!(p.rt.state.log.len() == 1 && p.rt.state.asked.is_none());
    for bad in ["7", "[]", "null", "\"x\""] { assert_eq!(Phone::new(saved(&format!(r#"{start},"recall":{bad},"asked":{bad}}}"#))).rt.state.log.len(), 1) }
}

/// A puzzle as it was before there were cards, recall questions and takeaways.
fn without_extras(text: &str) -> String {
    let mut v = rune::rune_json::parse_owned(text).unwrap();
    v.as_object_mut().unwrap().retain(|(k, _)| !["card", "more", "recall", "takeaway"].contains(&k.as_str()));
    v.to_string()
}

#[test]
fn puzzles_played_before_recall_get_it_and_nothing_else() {
    let path = store("top-up");
    DAY.set(FIRST);
    let mut p = Phone::bare(Prefs::at(&path));
    p.download(|day| if day == FIRST { Answer::File(without_extras(CASE)) } else { Answer::Failed });
    p.tap("go");
    p.finish();
    assert!(p.rt.state.deck().is_empty());
    drop(p);
    DAY.set(FIRST + 1);
    let mut p = Phone::bare(Prefs::at(&path));
    // Without a connection it stays as it was, and it's asked for once.
    let asked = p.download(|_| Answer::Failed);
    assert!(p.rt.state.puzzle(FIRST).unwrap().recall.is_none() && asked.iter().filter(|d| **d == FIRST).count() <= 1);
    // The website has changed the rest of the puzzle since then.
    let site = |day| if day == FIRST { Answer::File(CASE.replacen("\"title\":\"", "\"title\":\"New ", 1)) } else { published(day) };
    p.s().open();
    let asked = p.download(site);
    assert_eq!(asked, [FIRST + 1, FIRST + 2, FIRST + 3, FIRST + 4, FIRST]);
    let whole = puzzle::read(CASE).unwrap();
    assert_eq!(**p.rt.state.puzzle(FIRST).unwrap(), whole);
    assert!(p.rt.state.deck().len() == 1);
    // It's kept, and not asked for again.
    p.s().open();
    assert!(!p.download(published).contains(&FIRST));
    drop(p);
    let p = Phone::bare(Prefs::at(&path));
    assert_eq!(**p.rt.state.puzzle(FIRST).unwrap(), whole);
}

#[test]
fn only_safe_links_and_whole_cards_are_kept() {
    let more = |url: &str| puzzle::read(&CASE.replace("https://usaco.guide/silver/two-pointers", url)).unwrap();
    assert_eq!(more("https://example.com/a?b=c#d").more.as_ref().unwrap().url, "https://example.com/a?b=c#d");
    for bad in ["http://example.com", "javascript:alert(1)", "https://", "https:///x", "https://a b", "HTTPS://example.com", "tel:123", ""] {
        let p = more(bad);
        assert!(p.more.is_none() && p.card.as_ref().unwrap().more.is_none(), "{bad}");
    }
    let p = puzzle::read(&CASE.replacen("\"trap\"", "\"trip\"", 1)).unwrap();
    assert!(p.card.is_none());
    // A bug has to be on a real line.
    assert_eq!(puzzle::read(&CASE.replacen("\"now\"", "\"then\"", 1)), Err(Bad::Broken));
}

/// What the app asked the phone to plan, in order: the reminders, and whether it may ask for permission.
type Rung = Rc<RefCell<Vec<(Vec<crate::remind::Bell>, bool)>>>;
fn with_bell(p: &mut Phone) -> Rung {
    let rung = Rung::default();
    let kept = rung.clone();
    p.s().set_ring(Box::new(move |bells, ask| kept.borrow_mut().push((bells.to_vec(), ask))));
    rung
}

#[test]
fn the_reminder_is_offered_once_and_skips_days_that_were_played() {
    use crate::remind::Choice;
    let path = store("remind");
    let mut p = Phone::new(Prefs::at(&path));
    let rung = with_bell(&mut p);
    p.tap("go");
    p.finish();
    p.sees("Want a nudge tomorrow?");
    assert!(rung.borrow().is_empty(), "nothing is planned until they ask for it");
    p.tap("remind-on");
    p.sees("See you tomorrow");
    let (bells, ask) = rung.borrow().last().unwrap().clone();
    assert!(ask, "the phone asks for permission only now");
    assert_eq!((bells.len(), bells[0].day, bells[0].at), (13, FIRST + 1, 480), "today was played");
    let next = p.rt.state.puzzle(FIRST + 1).unwrap().clone();
    assert!(bells[0].body.starts_with(&next.title), "{:?}", bells[0]);
    assert_eq!(bells[12].body, "LGTM #14 is waiting for you.");

    // The phone said no.
    p.s().rang(Says::Refused);
    p.settle();
    p.sees("No reminder yet");
    p.tap("change");
    p.sees("Notifications are off for LGTM on this phone");
    p.s().rang(Says::Allowed);
    p.settle();
    p.sees("8:00 AM");
    p.tap("sooner");
    p.sees("7:30 AM");
    let (bells, ask) = rung.borrow().last().unwrap().clone();
    assert_eq!((bells[0].at, ask), (450, false));
    for _ in 0..20 { p.s().shift(-1); }
    assert_eq!((p.rt.state.reminder, p.rt.state.can_shift(-1)), (Choice::At(0), false));
    for _ in 0..60 { p.s().shift(1); }
    assert_eq!((p.rt.state.reminder, p.rt.state.can_shift(1)), (Choice::At(1410), false));
    drop(p);

    // It's kept, and turning it off takes the planned ones away.
    let mut p = Phone::new(Prefs::at(&path));
    assert_eq!(p.rt.state.reminder, Choice::At(1410));
    let rung = with_bell(&mut p);
    p.s().came_back();
    assert!(rung.borrow().is_empty(), "nothing changed, so the plan stands");
    p.s().settings();
    p.settle();
    p.tap("remind-off");
    assert_eq!(rung.borrow().last().unwrap(), &(vec![], false));
    p.sees("Turn it on");
    drop(p);
    assert_eq!(Phone::new(Prefs::at(&path)).rt.state.reminder, Choice::Off);
}

#[test]
fn a_reminder_waits_for_the_phone_to_ask() {
    use crate::remind::Choice;
    let mut p = Phone::new(Prefs::memory());
    p.s().settings();
    p.s().remind(true);
    p.s().rang(Says::Waiting);
    p.settle();
    p.sees("Every day at");
    assert!(!p.words().contains("Notifications are off"), "they haven't answered yet");
    p.s().rang(Says::Unasked);
    p.settle();
    p.sees("Turn it on");
    p.s().remind(false);
    p.s().rang(Says::Unasked);
    assert_eq!(p.rt.state.reminder, Choice::Off, "no thanks still stands");
}

#[test]
fn no_thanks_is_the_last_word() {
    let path = store("no-thanks");
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("go");
    p.finish();
    p.tap("remind-off");
    assert!(!p.words().contains("nudge"));
    drop(p);
    DAY.set(FIRST + 1);
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("go");
    p.finish();
    assert!(!p.words().contains("nudge"));
}

#[test]
fn hints_are_for_the_first_puzzle_only() {
    let mut p = Phone::new(Prefs::memory());
    p.sees("New here?");
    p.tap("go");
    p.sees("First time?");
    let cost = format!("option-{}", p.puzzle().cost.answer);
    p.tap(&cost);
    assert!(!p.words().contains("First time?"), "a finished round needs no hint");
    p.tap("next");
    p.sees("First time? Do this step yourself");
    p.s().close();
    p.s().practice(0);
    p.s().play();
    p.settle();
    assert!(!p.words().contains("First time?"), "practice has its own words");
    drop(p);
    let mut p = Phone::new(saved(&format!("{}}}", scores(&[(FIRST - 1, 90)]))));
    assert!(!p.words().contains("New here?"));
    p.tap("go");
    assert!(!p.words().contains("First time?"));
}

#[test]
fn settings_privacy_and_credits() {
    let names: Vec<_> = crate::ui::credits().map(|c| c.0).collect();
    assert_eq!(names.len(), 16, "{names:?}");
    for (width, height) in [(402.0, 874.0), (320.0, 568.0)] {
        let mut p = Phone::sized(Prefs::memory(), (width, height));
        p.download(published);
        p.tap("library");
        p.tap("settings");
        fits(&mut p, width, "settings");
        p.s().remind(true);
        fits(&mut p, width, "settings, reminder on");
        p.s().rang(Says::Refused);
        fits(&mut p, width, "settings, refused");
        p.sees("Privacy policy");
        p.sees("Support");
        p.s().credits();
        fits(&mut p, width, "credits");
        for i in 0..names.len() {
            p.s().credit = Some(i);
            fits(&mut p, width, &format!("credits, {}", names[i]));
        }
        p.tap("close");
        assert_eq!(p.rt.state.screen, Screen::Settings);
        p.tap("close");
        assert_eq!(p.rt.state.screen, Screen::Library);
    }
}

#[test]
fn the_largest_text_fits_the_narrowest_phone() {
    let phone = |prefs| {
        let mut p = Phone::sized(prefs, (320.0, 568.0));
        p.rt.set_system_text_scale(3.0);
        p
    };
    for text in [CASE, BUILD, REVIEW, include_str!("../../app/daily/2027-01-22.json")] {
        let mut p = phone(Prefs::memory());
        p.s().arrived(FIRST, Answer::File(text.to_owned()));
        tour(&mut p, |p, at| fits(p, 320.0, &format!("large text, {at}")));
    }
    // The list of lessons in the history, on the same phone.
    let mut p = phone(Prefs::memory());
    p.download(published);
    p.s().play_daily();
    p.finish();
    p.s().history();
    fits(&mut p, 320.0, "large text, history with a lesson");
    assert!(p.find(&format!("learned-{FIRST}")).is_some());
    p.s().result(FIRST);
    p.s().review();
    fits(&mut p, 320.0, "large text, lesson again");
    let mut p = phone(saved(&format!("{}}}", scores(&[(FIRST, 90)]))));
    p.download(published);
    for (name, go) in [("home", Game::close as fn(&mut Game)), ("library", Game::library), ("history", Game::history), ("settings", Game::settings), ("credits", Game::credits)] {
        go(p.s());
        fits(&mut p, 320.0, &format!("large text, {name}"));
    }
    p.s().settings();
    p.s().remind(true);
    fits(&mut p, 320.0, "large text, reminder on");
}

#[test]
fn hints_fit_every_kind_of_puzzle() {
    for (width, height) in [(402.0, 874.0), (320.0, 568.0)] {
        for text in [CASE, BUILD, REVIEW, include_str!("../../app/daily/2026-12-29.json")] {
            let mut p = Phone::sized(Prefs::memory(), (width, height));
            p.s().arrived(FIRST, Answer::File(text.to_owned()));
            let mut hints = 0;
            tour(&mut p, |p, at| { fits(p, width, &format!("first time, {at}, {width}")); hints += usize::from(p.words().contains("First time?")) });
            assert!(hints >= 3, "{hints} hints");
        }
    }
}
