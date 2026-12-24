//! Plays the real screens with pointer events, with nothing drawn and nothing saved outside the test.

use crate::game::{Game, Screen, commas, verdict};
use crate::lessons;
use rune::prefs::Prefs;
use rune::{Env, Runtime};
use std::cell::Cell;
use std::path::PathBuf;

thread_local! { static DAY: Cell<u32> = const { Cell::new(20_000) }; }
fn clock() -> u32 { DAY.get() }

struct Phone { rt: Runtime<Game> }

impl Phone {
    fn new(prefs: Prefs) -> Phone {
        let mut rt = crate::app().init(move || Game::new(prefs, clock)).headless_runtime((402.0, 874.0), Env::new(true, 3.0));
        rt.set_safe_area([62.0, 0.0, 34.0, 0.0]);
        rt.frame(0.0);
        Phone { rt }
    }
    fn settle(&mut self) { for _ in 0..90 { self.rt.frame(1.0 / 60.0); } }
    fn find(&self, key: &str) -> Option<(f32, f32)> {
        let e = self.rt.elements().into_iter().find(|e| !e.exiting && e.key.as_deref() == Some(key))?;
        let [x, y, w, h] = e.rect;
        Some((x + w / 2.0, y + h / 2.0))
    }
    /// Scrolls the element into view, then taps the middle of it.
    fn tap(&mut self, key: &str) {
        self.settle();
        for _ in 0..40 {
            let (_, y) = self.find(key).unwrap_or_else(|| panic!("no {key} on {:?}", self.rt.state.screen));
            let by = if y > 740.0 { 300.0 } else if y < 130.0 && key != "close" { -300.0 } else { break };
            self.rt.wheel_xy(200.0, 400.0, 0.0, -by);
            self.settle();
        }
        let (x, y) = self.find(key).unwrap();
        self.rt.pointer_down(x, y);
        self.rt.pointer_up(x, y);
        self.settle();
    }
    fn tiles(&mut self, tiles: &[u8]) { for t in tiles { self.tap(&format!("tile-{t}")) } }
    fn finish(&mut self) {
        let (cost, steer) = { let l = self.rt.state.cur.as_ref().unwrap().lesson(); (l.cost.answer, l.steer.question.answer) };
        self.tiles(&[0, 1, 2, 3, 4]);
        self.tap("next");
        self.tap("next");
        self.tap(&format!("option-{cost}"));
        self.tap("next");
        self.tap(&format!("option-{steer}"));
        self.tap("next");
    }
}

fn store(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lgtm-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("prefs.json")
}

#[test]
fn a_whole_day_by_touch_is_saved_and_kept() {
    let path = store("day");
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("read");
    assert_eq!(p.rt.state.screen, Screen::Lesson);
    p.tap("forward");
    assert_eq!(p.rt.state.frame, 1);
    p.tap("next");
    p.tiles(&[0, 5, 2]);
    // The app is closed in the middle of a try.
    drop(p);
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("go");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().slots, [Some(0), Some(5), Some(2), None, None]);
    p.tiles(&[3, 4]);
    p.tap("next");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().marks(), [[2, 0, 2, 2, 2]]);
    p.tiles(&[1]);
    p.tap("next");
    p.tap("next");
    assert!(p.find("peek").is_some(), "the finished code shows above the cost question");
    p.tap("option-1");
    p.tap("next");
    p.tap("option-1");
    p.tap("next");
    assert_eq!(p.rt.state.screen, Screen::Result);
    assert_eq!(p.rt.state.log[0].score, 90);
    drop(p);
    let mut p = Phone::new(Prefs::at(&path));
    assert_eq!((p.rt.state.streak(), p.rt.state.best(0)), (1, Some(90)));
    p.tap("go");
    assert_eq!(p.rt.state.screen, Screen::Result);
    assert_eq!(p.rt.state.share_text().unwrap(), "👍 LGTM Binary search\n90/100 “Approved with one nit”\n\n🟩🪤🟩🟩🟩\n🟩🟩🟩🟩🟩\n\n💸 Priced it first try\n🤖 Caught the agent red-handed\n⚡ 1,000,000 looks down to 19");
}

#[test]
fn a_new_day_brings_the_next_lesson_and_a_streak() {
    let mut p = Phone::new(Prefs::memory());
    p.tap("go");
    p.finish();
    DAY.set(20_001);
    p.tap("done");
    p.tap("go");
    assert_eq!(p.rt.state.cur.as_ref().unwrap().id, 1);
    p.finish();
    let text = p.rt.state.share_text().unwrap();
    assert!(text.starts_with("👍 LGTM First bad commit\n100/100 “Safe to ship on a Friday”") && text.ends_with("\n🔥 2 days in a row"), "{text}");
}

#[test]
fn coming_back_on_a_new_day_leaves_yesterdays_result() {
    let mut p = Phone::new(Prefs::memory());
    p.tap("go");
    p.finish();
    p.rt.state.came_back();
    assert_eq!(p.rt.state.screen, Screen::Result, "the same day stays put");
    DAY.set(20_001);
    p.rt.state.came_back();
    assert_eq!(p.rt.state.screen, Screen::Home);
}

#[test]
fn practice_is_never_saved() {
    let path = store("practice");
    let mut p = Phone::new(Prefs::at(&path));
    p.tap("lesson-7");
    p.tap("next");
    p.finish();
    assert_eq!(p.rt.state.screen, Screen::Result);
    assert!(p.rt.state.log.is_empty() && !path.exists());
    assert!(!p.rt.state.share_text().unwrap().contains("in a row"));
    p.tap("done");
    assert_eq!(p.rt.state.screen, Screen::Home);
}

#[test]
fn missing_everything_reads_as_a_miss() {
    let mut p = Phone::new(Prefs::memory());
    p.tap("go");
    for _ in 0..5 { p.tiles(&[1, 0, 5, 6, 7]); p.tap("next"); }
    p.tap("next");
    p.tap("option-0");
    p.tap("option-2");
    p.tap("next");
    p.tap("option-0");
    p.tap("option-2");
    p.tap("next");
    let text = p.rt.state.share_text().unwrap();
    assert!(text.starts_with("👀 LGTM? Binary search\n0/100 “Rolled back before standup”\n\n🟨🟨🪤🪤🪤\n"), "{text}");
    assert!(text.contains("💸 Sent the cloud bill to finance\n🤖 Let the agent merge to main\n"));
}

#[test]
fn every_screen_of_every_lesson_fits_the_phone_with_big_enough_targets() {
    for (id, l) in lessons::all().lessons.iter().enumerate() {
        let mut p = Phone::new(Prefs::memory());
        let check = |p: &mut Phone, at: &str| {
            p.settle();
            for e in p.rt.elements().into_iter().filter(|e| !e.exiting) {
                let r = e.rect;
                assert!(r[0] >= -0.5 && r[0] + r[2] <= 402.5, "{} {at}: {:?} is off the side at {r:?}", l.title, e.key);
                if e.role == "button" { assert!(r[3] >= 43.9 && r[2] >= 43.9, "{} {at}: {:?} is only {r:?}", l.title, e.key) }
            }
        };
        p.rt.state.practice(id);
        for f in 0..l.viz.len() { p.rt.state.frame = f; p.rt.frame(0.0); check(&mut p, "lesson"); }
        p.rt.state.play();
        check(&mut p, "build");
        for t in [1, 0, 5, 6, 7] { p.rt.state.place(t); }
        p.rt.state.check();
        check(&mut p, "marked");
        for t in 0..5 { p.rt.state.place(t); }
        p.rt.state.check();
        check(&mut p, "built");
        p.rt.state.next_stage();
        check(&mut p, "cost");
        p.rt.state.pick_cost(l.cost.answer);
        check(&mut p, "priced");
        p.rt.state.next_stage();
        check(&mut p, "agent");
        p.rt.state.pick_steer(l.steer.question.answer);
        check(&mut p, "caught");
        p.rt.state.next_stage();
        check(&mut p, "result");
    }
}

#[test]
fn a_damaged_save_starts_fresh() {
    let mut prefs = Prefs::memory();
    prefs.set("progress", "{\"log\":[{\"id\":99}],\"daily\":{\"id\":0,\"tries\":[[9]]}}").unwrap();
    let g = Game::new(prefs, clock);
    assert!(g.log.is_empty() && g.daily.is_none());
}

#[test]
fn words_and_numbers() {
    assert_eq!([commas(20), commas(1_000), commas(1_000_000)], ["20", "1,000", "1,000,000"]);
    assert_eq!([100, 90, 80, 79, 60, 59, 40, 39].map(verdict), [
        "Safe to ship on a Friday", "Approved with one nit", "Approved with one nit", "Works on my machine",
        "Works on my machine", "Passed after I re-ran CI", "Passed after I re-ran CI", "Rolled back before standup",
    ]);
}
