//! What is being played and what is saved. The rules themselves are in the Blood engine.

use crate::engine;
use crate::lessons::{self, Lesson};
use rune::LocalTime;
use rune::prefs::Prefs;
use rune::rune_json::{Value, parse_owned};
use std::cell::RefCell;
use std::collections::HashMap;

/// The name may still change. The one on the home screen of the phone is set in `run-sim.sh`.
pub const APP_NAME: &str = "LGTM";
pub const TRIES: usize = 5;
const ANSWER: [u8; 5] = [0, 1, 2, 3, 4];
const SAVE: &str = "progress";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Home,
    Lesson,
    Play,
    Result,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Play {
    pub id: usize,
    pub day: u32,
    pub practice: bool,
    /// 0 is build, 1 is cost, 2 is agent.
    pub stage: u8,
    pub slots: [Option<u8>; 5],
    pub next: Option<usize>,
    pub tries: Vec<[u8; 5]>,
    pub cost: Vec<u8>,
    pub steer: Vec<u8>,
    pub bank: Vec<u8>,
    pub opts: Vec<u8>,
}

pub struct Entry {
    pub score: u8,
    pub play: Play,
}

pub struct Game {
    /// One entry per day played, oldest first.
    pub log: Vec<Entry>,
    /// Today's puzzle in progress.
    pub daily: Option<Play>,
    /// The puzzle on screen: the daily one, or a practice run, which isn't saved.
    pub cur: Option<Play>,
    pub screen: Screen,
    pub frame: usize,
    /// Which race size is picked.
    pub size: usize,
    /// Set after a check, so the new marks can pop in.
    pub just: bool,
    pub shared: Option<&'static str>,
    pub clock: fn() -> u32,
    shown_day: u32,
    prefs: Prefs,
    races: RefCell<HashMap<(u32, u32), (u64, u64)>>,
}

/// Days since 1970 on the user's own calendar.
pub fn local_day() -> u32 {
    let now = rune::time::system_now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let offset = i64::from(LocalTime::at(now * 1000).offset);
    u32::try_from((now + offset).div_euclid(86_400)).unwrap_or(0)
}

/// The try a round was solved on, or 0.
fn solved_on(picks: &[u8], answer: u8) -> u32 {
    picks.iter().position(|p| *p == answer).map_or(0, |i| i as u32 + 1)
}

impl Play {
    pub fn lesson(&self) -> &'static Lesson {
        &lessons::all().lessons[self.id]
    }
    pub fn build_try(&self) -> u32 {
        self.tries.iter().position(|t| *t == ANSWER).map_or(0, |i| i as u32 + 1)
    }
    pub fn cost_try(&self) -> u32 {
        solved_on(&self.cost, self.lesson().cost.answer)
    }
    pub fn steer_try(&self) -> u32 {
        solved_on(&self.steer, self.lesson().steer.question.answer)
    }
    pub fn build_over(&self) -> bool {
        self.build_try() > 0 || self.tries.len() == TRIES
    }
    pub fn cost_over(&self) -> bool {
        self.cost_try() > 0 || self.cost.len() == 2
    }
    pub fn steer_over(&self) -> bool {
        self.steer_try() > 0 || self.steer.len() == 2
    }
    pub fn over(&self) -> bool {
        self.build_over() && self.cost_over() && self.steer_over()
    }
    pub fn marks(&self) -> Vec<Vec<u8>> {
        self.tries.iter().map(|t| engine::mark(t, &ANSWER)).collect()
    }
    pub fn score(&self) -> u32 {
        engine::score(self.build_try(), self.cost_try(), self.steer_try())
    }
    /// A slot stays filled once a try got it right.
    pub fn locked(&self, slot: usize) -> bool {
        self.tries.iter().any(|t| t[slot] as usize == slot)
    }
    fn next_slot(&self) -> Option<usize> {
        (0..5).find(|i| self.slots[*i].is_none() && !self.locked(*i))
    }
    pub fn ready(&self) -> bool {
        self.next_slot().is_none()
    }
}

impl Game {
    pub fn new(prefs: Prefs, clock: fn() -> u32) -> Game {
        let saved = prefs.get::<String>(SAVE).and_then(|s| parse_owned(&s).ok());
        let (log, daily) = saved.map(|v| read_save(&v)).unwrap_or_default();
        Game {
            log, daily, cur: None, screen: Screen::Home, frame: 0, size: 3, just: false, shared: None,
            clock, shown_day: clock(), prefs, races: RefCell::default(),
        }
    }

    pub fn today(&self) -> u32 { (self.clock)() }
    pub fn saved_ok(&self) -> bool { self.prefs.last_save_ok() && self.prefs.is_persistent() }
    pub fn played_today(&self) -> Option<&Entry> {
        let today = self.today();
        self.log.iter().find(|e| e.play.day == today)
    }
    pub fn next_id(&self) -> usize {
        let history: Vec<_> = self.log.iter().map(|e| [e.play.id as u8, e.score]).collect();
        engine::pick(&history, lessons::all().lessons.len() as u32) as usize
    }
    pub fn streak(&self) -> u32 {
        let mut days: Vec<_> = self.log.iter().map(|e| e.play.day).collect();
        days.sort();
        days.dedup();
        engine::streak(&days, self.today())
    }
    pub fn best(&self, id: usize) -> Option<u8> {
        self.log.iter().filter(|e| e.play.id == id).map(|e| e.score).max()
    }
    /// Work done by the slow way and the fast way. Each pair is worked out once.
    pub fn race(&self, lesson: usize, n: u32) -> (u64, u64) {
        let id = lesson as u32;
        *self.races.borrow_mut().entry((id, n)).or_insert_with(|| (engine::race(id, n, false), engine::race(id, n, true)))
    }

    fn save(&mut self) {
        let list = self.log.iter().map(|e| {
            let mut v = write_play(&e.play);
            v.extend_object([("score".to_owned(), Value::from(e.score))]);
            v
        });
        let json = object([
            ("log".into(), Value::Array(list.collect())),
            ("daily".into(), self.daily.as_ref().map_or(Value::Null, write_play)),
        ]);
        // A failed save shows on the home screen. The game goes on.
        let _ = self.prefs.set(SAVE, &json.to_string());
    }

    /// Keeps the daily puzzle after a move. Practice stays in memory.
    fn keep(&mut self) {
        if let Some(cur) = self.cur.as_ref().filter(|c| !c.practice) {
            self.daily = Some(cur.clone());
            self.save();
        }
    }

    fn begin(&mut self, id: usize, practice: bool) {
        let day = self.today();
        let going = if practice { &self.cur } else { &self.daily };
        if let Some(c) = going.as_ref().filter(|c| c.id == id && c.practice == practice && c.day == day) {
            self.cur = Some(c.clone());
            return;
        }
        let seed = id as u32 * 101 + day;
        self.size = 3;
        self.cur = Some(Play {
            id, day, practice, stage: 0, slots: [None; 5], next: Some(0), tries: vec![], cost: vec![], steer: vec![],
            bank: engine::shuffle(seed, 8), opts: engine::shuffle(seed + 7, 4),
        });
        self.keep();
    }

    fn show(&mut self, screen: Screen) {
        self.screen = screen;
        self.just = false;
        self.shared = None;
    }

    pub fn home(&mut self) { self.show(Screen::Home) }
    pub fn read_daily(&mut self) {
        self.begin(self.next_id(), false);
        self.frame = 0;
        self.show(Screen::Lesson);
    }
    pub fn play_daily(&mut self) {
        self.begin(self.next_id(), false);
        self.show(Screen::Play);
    }
    pub fn practice(&mut self, id: usize) {
        self.begin(id, true);
        if self.cur.as_ref().is_some_and(Play::over) {
            self.cur = None;
            self.begin(id, true);
        }
        self.frame = 0;
        self.show(Screen::Lesson);
    }
    pub fn play(&mut self) { self.show(Screen::Play) }
    pub fn todays_result(&mut self) {
        if let Some(play) = self.played_today().map(|e| e.play.clone()) {
            self.cur = Some(play);
            self.show(Screen::Result);
        }
    }

    pub fn clear_slot(&mut self, slot: usize) {
        let Some(c) = &mut self.cur else { return };
        c.slots[slot] = None;
        c.next = Some(slot);
        self.just = false;
        self.keep();
    }

    pub fn place(&mut self, tile: u8) -> bool {
        let Some(c) = &mut self.cur else { return false };
        let Some(next) = c.next else { return false };
        c.slots[next] = Some(tile);
        c.next = c.next_slot();
        self.just = false;
        self.keep();
        true
    }

    /// Marks the five lines. Returns the marks, or nothing if a slot is still empty.
    pub fn check(&mut self) -> Option<Vec<u8>> {
        let c = self.cur.as_mut().filter(|c| c.ready() && !c.build_over())?;
        let guess = std::array::from_fn(|i| c.slots[i].unwrap_or(i as u8));
        c.tries.push(guess);
        c.slots = [None; 5];
        c.next = c.next_slot();
        self.just = true;
        self.keep();
        Some(engine::mark(&guess, &ANSWER))
    }

    /// Returns whether the pick was right.
    pub fn pick_cost(&mut self, option: u8) -> Option<bool> {
        let c = self.cur.as_mut().filter(|c| !c.cost_over() && !c.cost.contains(&option))?;
        c.cost.push(option);
        let right = option == c.lesson().cost.answer;
        self.keep();
        Some(right)
    }
    pub fn pick_steer(&mut self, option: u8) -> Option<bool> {
        let c = self.cur.as_mut().filter(|c| !c.steer_over() && !c.steer.contains(&option))?;
        c.steer.push(option);
        let right = option == c.lesson().steer.question.answer;
        self.keep();
        Some(right)
    }

    /// On to the next round, or to the score after the last one.
    pub fn next_stage(&mut self) {
        let Some(c) = &mut self.cur else { return };
        if c.stage < 2 {
            c.stage += 1;
            self.keep();
            return self.show(Screen::Play);
        }
        let done = c.clone();
        if !done.practice && !self.log.iter().any(|e| e.play.day == done.day) {
            self.log.push(Entry { score: done.score() as u8, play: done });
            self.save();
        }
        self.show(Screen::Result);
    }

    /// The app can stay open overnight, so look for a new day when it comes back.
    pub fn came_back(&mut self) {
        let today = self.today();
        if today != self.shown_day {
            self.shown_day = today;
            if matches!(self.screen, Screen::Home | Screen::Result) { self.home() }
        }
    }

    pub fn share_text(&self) -> Option<String> {
        let c = self.cur.as_ref()?;
        let (l, score) = (c.lesson(), c.score());
        let title = if score >= 60 { format!("👍 {APP_NAME} {}", l.title) } else { format!("👀 {APP_NAME}? {}", l.title) };
        let rows: Vec<String> = c.marks().iter().map(|m| m.iter().map(|x| ["🪤", "🟨", "🟩"][*x as usize]).collect()).collect();
        let cost = ["Sent the cloud bill to finance", "Priced it first try", "Priced it on the second guess"][c.cost_try() as usize];
        let agent = ["Let the agent merge to main", "Caught the agent red-handed", "Caught the agent on a second look"][c.steer_try() as usize];
        let (slow, fast) = self.race(c.id, *l.race.sizes.last()?);
        let mut text = format!(
            "{title}\n{score}/100 “{}”\n\n{}\n\n💸 {cost}\n🤖 {agent}\n⚡ {} {} down to {}",
            verdict(score), rows.join("\n"), commas(slow), l.race.unit, commas(fast),
        );
        let run = self.streak();
        if !c.practice && run > 1 { text += &format!("\n🔥 {run} days in a row") }
        Some(text)
    }
}

pub fn verdict(score: u32) -> &'static str {
    match score {
        100.. => "Safe to ship on a Friday",
        80.. => "Approved with one nit",
        60.. => "Works on my machine",
        40.. => "Passed after I re-ran CI",
        _ => "Rolled back before standup",
    }
}

pub fn commas(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) { out.push(',') }
        out.push(d);
    }
    out
}

fn numbers<'a>(list: impl IntoIterator<Item = &'a u8>) -> Value {
    Value::Array(list.into_iter().map(|n| Value::from(*n)).collect())
}

fn write_play(c: &Play) -> Value {
    object([
        ("id".into(), Value::from(c.id as u64)),
        ("day".into(), Value::from(u64::from(c.day))),
        ("stage".into(), Value::from(c.stage)),
        ("slots".into(), Value::Array(c.slots.iter().map(|s| s.map_or(Value::Null, Value::from)).collect())),
        ("next".into(), c.next.map_or(Value::Null, |n| Value::from(n as u64))),
        ("tries".into(), Value::Array(c.tries.iter().map(numbers).collect())),
        ("cost".into(), numbers(&c.cost)),
        ("steer".into(), numbers(&c.steer)),
        ("bank".into(), numbers(&c.bank)),
        ("opts".into(), numbers(&c.opts)),
    ])
}

/// Numbers under `limit`, or nothing if any entry is something else.
fn read_numbers(v: Option<&Value>, limit: u64) -> Option<Vec<u8>> {
    v?.as_array()?.iter().map(|n| n.as_u64().filter(|n| *n < limit).map(|n| n as u8)).collect()
}

/// A damaged entry is skipped, so it can't take the rest of the progress with it.
fn read_play(v: &Value) -> Option<Play> {
    let small = |key: &str, limit: u64| v.get(key).and_then(Value::as_u64).filter(|n| *n < limit);
    let tries: Option<Vec<[u8; 5]>> =
        v.get("tries")?.as_array()?.iter().map(|t| read_numbers(Some(t), 8)?.try_into().ok()).collect();
    let slots: Vec<Option<u8>> =
        v.get("slots")?.as_array()?.iter().map(|s| s.as_u64().filter(|n| *n < 8).map(|n| n as u8)).collect();
    let mut play = Play {
        id: small("id", lessons::all().lessons.len() as u64)? as usize,
        day: small("day", u64::from(u32::MAX))? as u32,
        practice: false,
        stage: small("stage", 3)? as u8,
        slots: slots.try_into().ok()?,
        next: None,
        tries: tries.filter(|t| t.len() <= TRIES)?,
        cost: read_numbers(v.get("cost"), 4).filter(|p| p.len() <= 2)?,
        steer: read_numbers(v.get("steer"), 8).filter(|p| p.len() <= 2)?,
        bank: read_numbers(v.get("bank"), 8).filter(|p| p.len() == 8)?,
        opts: read_numbers(v.get("opts"), 4).filter(|p| p.len() == 4)?,
    };
    play.next = small("next", 5).map(|n| n as usize).filter(|n| !play.locked(*n)).or_else(|| play.next_slot());
    Some(play)
}

fn read_save(v: &Value) -> (Vec<Entry>, Option<Play>) {
    let log = v.get("log").and_then(Value::as_array).unwrap_or_default();
    let entry = |e: &Value| {
        let score = e.get("score")?.as_u64().filter(|s| *s <= 100)? as u8;
        Some(Entry { score, play: read_play(e)? })
    };
    (log.iter().filter_map(entry).collect(), v.get("daily").and_then(read_play))
}

fn object<const N: usize>(entries: [(String, Value); N]) -> Value {
    Value::Object(entries.into_iter().collect())
}
