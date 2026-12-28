//! What is being played and what is saved. The rules themselves are in the Blood engine.

use crate::account::{self, Account};
use crate::dates::{self, no};
use crate::engine;
use crate::lessons;
use crate::motion::Motion;
use crate::net::SITE;
use crate::remind::{self, Bell, Choice as Remind, Says};
use crate::puzzle::{Bad, Reply, Card, Hands, Kind, Puzzle, Symptom};
use crate::shelf::{Answer, Shelf};
use rune::Tx;
use rune::prefs::Prefs;
use rune::rune_json::{Value, parse_owned};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

pub const APP_NAME: &str = "LGTM";
const ANSWER: [u8; 5] = [0, 1, 2, 3, 4];
const SAVE: &str = "progress";
const REMIND: &str = "remind";
/// How many mornings are downloaded early, so they also work without a connection.
const AHEAD: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Home,
    Library,
    History,
    Lesson,
    Play,
    Result,
    Card,
    Account,
    Settings,
    Credits,
}

/// How getting today's puzzle went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Got {
    Loading,
    Ready,
    Offline,
    /// The puzzle needs a newer app.
    Update,
}

/// The moves in one puzzle. Which lists are used depends on the kind of puzzle.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Moves {
    /// The library lesson, for practice and for days before the shared puzzles.
    pub id: Option<usize>,
    pub day: u32,
    pub stage: usize,
    pub cost: Vec<u8>,
    // Build.
    pub slots: [Option<u8>; 5],
    pub next: Option<usize>,
    pub tries: Vec<[u8; 5]>,
    pub steer: Vec<u8>,
    pub bank: Vec<u8>,
    pub opts: Vec<u8>,
    // Review.
    pub find: Vec<u8>,
    // Case.
    pub hands: Vec<Vec<u8>>,
    pub held: Vec<u8>,
    // Review and case.
    pub sends: Vec<[u8; 3]>,
    pub pick: [Option<u8>; 3],
    pub verdict: Option<bool>,
    /// The lines tapped to find the bug. Saves from before there was a hunt have none.
    pub hunt: Option<Vec<u8>>,
}

/// How many tries there are to find the bug.
const HUNTS: usize = 2;

/// A pattern someone has played.
#[derive(Clone, Debug)]
pub struct Kept {
    /// The latest puzzle with this pattern.
    pub day: u32,
    pub p: Arc<Puzzle>,
    /// The puzzle that the card comes from.
    from: Arc<Puzzle>,
}

impl Kept {
    pub fn card(&self) -> &Card { self.from.card.as_ref().expect("the deck only has puzzles with a card") }
}

/// Moves together with the puzzle they were made in.
#[derive(Clone, Debug)]
pub struct Play {
    pub m: Moves,
    pub p: Arc<Puzzle>,
    pub practice: bool,
    /// A practice run that has been scored.
    pub done: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Open,
    Right,
    Wrong,
    /// Another choice was right.
    Late,
}

pub struct Entry {
    pub day: u32,
    pub score: u8,
    pub title: String,
    /// Missing if the save was damaged. The score still counts.
    pub moves: Option<Moves>,
}

impl Entry {
    /// It was that day's shared puzzle, not a library lesson from before those.
    fn shared(&self) -> bool { self.moves.as_ref().is_none_or(|m| m.id.is_none()) }
}

/// A run through a library lesson.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Run {
    pub lesson: usize,
    pub score: u8,
    /// The same on every device, so an account keeps each run once.
    pub key: String,
}

impl Run {
    fn new(lesson: usize, score: u8) -> Run { Run { lesson, score, key: account::unique() } }
    /// One from an account or a save, unless it's about a lesson this app doesn't have.
    pub fn known(lesson: usize, score: u8, key: &str) -> Option<Run> {
        (lesson < lessons::all().lessons.len() && score <= 100 && account::is_unique(key)).then(|| Run { lesson, score, key: key.to_owned() })
    }
}

/// How well the player remembers an older puzzle.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Recall {
    /// The day it was last asked about.
    pub on: u32,
    /// Right answers in a row.
    pub right: u32,
    /// It was right at least once.
    pub ever: bool,
}

/// The one recall question of a day, once it's answered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Asked {
    pub on: u32,
    /// The day of the puzzle it was about.
    pub day: u32,
    pub pick: u8,
}

/// Something that just happened, for the screen to react to once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Just {
    Right(u8),
    Wrong(u8),
    /// Three answers in one go.
    Sent,
    Solved,
    Judged,
}

/// Plans these reminders in place of the last ones. Asks for permission first if the second value is true.
pub type Ring = Box<dyn Fn(&[Bell], bool)>;

pub struct Game {
    /// One entry per day played, oldest first.
    pub log: Vec<Entry>,
    /// Today's puzzle in progress.
    pub daily: Option<Moves>,
    /// Oldest first.
    pub runs: Vec<Run>,
    /// By the day of the puzzle.
    pub recall: BTreeMap<u32, Recall>,
    pub asked: Option<Asked>,
    /// Whose account this progress is in. It stays after a login has ended.
    pub owner: Option<String>,
    pub account: Account,
    /// The screen that led to the account.
    account_from: Screen,
    /// Puzzles that were played on another device, and older ones that still get a card and a recall question.
    /// The current one is last.
    topping: Vec<u32>,
    /// The puzzle on screen: today's, a past one, or a practice run, which isn't saved.
    pub cur: Option<Play>,
    pub got: Got,
    pub screen: Screen,
    /// Goes up with every new screen, so each one opens at the top.
    pub visit: u32,
    /// How the screen arrives: 1 forward, -1 back, 0 without moving.
    pub turn: i8,
    pub frame: usize,
    /// Which race size is picked.
    pub size: usize,
    /// The month in the calendar, counted from year 0.
    pub month: u32,
    pub just: Option<Just>,
    /// How sharing went: the prompt for an agent, or the score.
    pub shared: Option<(bool, &'static str)>,
    /// What was copied: the prompt for an agent, or the score.
    pub copied: Option<bool>,
    pub answers: bool,
    /// The prompt for an agent is open to read.
    pub prompt: bool,
    /// The pattern card on screen.
    pub card: Option<Kept>,
    /// The screen the card was opened from.
    card_from: Screen,
    pub from_history: bool,
    /// The lesson was opened from a result, so it leads back there.
    pub again: bool,
    pub reminder: Remind,
    /// The phone doesn't allow notifications from this app.
    pub refused: bool,
    /// They turned the reminder on from this screen.
    pub just_reminded: bool,
    /// Which license is open to read.
    pub credit: Option<usize>,
    /// The screen the settings were opened from.
    settings_from: Screen,
    pub motion: Motion,
    /// The phone asks for less motion. The view keeps this up to date.
    pub calm: Cell<bool>,
    clock: fn() -> u32,
    fetch: Box<dyn Fn(u32)>,
    ring: Ring,
    opened: bool,
    minutes: i64,
    shown_day: u32,
    prefs: Prefs,
    shelf: Shelf,
}

/// The try a round was solved on, or 0.
fn solved_on<T: PartialEq>(picks: &[T], answer: &T) -> u32 {
    picks.iter().position(|p| p == answer).map_or(0, |i| i as u32 + 1)
}

impl Play {
    fn new(m: Moves, p: Arc<Puzzle>, practice: bool) -> Option<Play> {
        fits(&m, &p).then_some(Play { m, p, practice, done: false })
    }
    /// For each round, the try it was solved on, or 0.
    pub fn solved(&self) -> Vec<u32> {
        let (m, p) = (&self.m, &self.p);
        let cost = solved_on(&m.cost, &p.cost.answer);
        let last = |r: &Reply| [solved_on(&m.sends, &r.parts.each_ref().map(|x| x.answer)), self.judged(r)];
        match &p.kind {
            Kind::Build(b) => vec![solved_on(&m.tries, &ANSWER), cost, solved_on(&m.steer, &b.steer.answer)],
            Kind::Review(pr, r) => { let [a, b] = last(r); vec![solved_on(&m.find, &pr.answer), cost, a, b] }
            Kind::Case(_, h, r) => { let [a, b] = last(r); vec![cost, solved_on(&m.hands, &h.answer), a, b] }
        }
    }
    /// The last round: 1 is right, 2 is a bug that was blocked but not found, and 0 is wrong or not finished.
    fn judged(&self, r: &Reply) -> u32 {
        if self.m.verdict != Some(r.ok) || self.hunting() { return 0 }
        if r.ok || self.m.hunt.as_ref().is_none_or(Vec::is_empty) || self.found() { 1 } else { 2 }
    }
    /// They have decided, there is a bug, and there are tries left to find its line.
    pub fn hunting(&self) -> bool {
        self.m.verdict.is_some() && self.p.reply().is_some_and(|r| !r.ok && r.bug.is_some())
            && self.m.hunt.as_ref().is_some_and(|h| h.len() < HUNTS) && !self.found()
    }
    pub fn found(&self) -> bool {
        let bug = self.p.reply().and_then(|r| r.bug.as_ref());
        self.m.hunt.as_ref().zip(bug).is_some_and(|(h, (line, _))| h.contains(line))
    }
    pub fn shipped_bug(&self) -> bool { self.m.verdict == Some(true) && self.p.reply().is_some_and(|r| !r.ok) }
    pub fn verdict(&self) -> &'static str { if self.shipped_bug() { "Shipped it, bug included" } else { verdict(self.score()) } }
    /// How each round went: its name, whether it was solved, and how.
    pub fn went(&self) -> Vec<(&'static str, bool, String)> {
        let names: &[&str] = match self.p.kind {
            Kind::Build(_) => &["Build it", "Price it", "Check your agent"],
            Kind::Review(..) => &["Find it", "Price it", "Tell your agent", "Merge it?"],
            Kind::Case(..) => &["Read the signs", "Work it out", "Brief your agent", "Merge it?"],
        };
        self.solved().into_iter().zip(self.used()).zip(names).enumerate().map(|(i, ((x, (_, most)), name))| {
            let how = match (self.p.reply().filter(|_| i == 3).map(|r| r.ok), x) {
                (Some(true), 1..) => "Shipped good code".into(),
                (Some(true), 0) => "Blocked good code".into(),
                (Some(false), 1) => "Caught the bug".into(),
                (Some(false), 0) => "Shipped a bug".into(),
                (Some(false), _) => "Blocked it, didn’t find the bug".into(),
                (None, 0) => "Missed".into(),
                (None, 1) => "First try".into(),
                (None, x) => format!("Try {x} of {most}"),
            };
            (*name, x > 0, how)
        }).collect()
    }
    /// For each round, the tries used and the tries there are.
    fn used(&self) -> Vec<(usize, usize)> {
        let m = &self.m;
        let judged = usize::from(m.verdict.is_some() && !self.hunting());
        match self.p.kind {
            Kind::Build(_) => vec![(m.tries.len(), 5), (m.cost.len(), 2), (m.steer.len(), 2)],
            Kind::Review(..) => vec![(m.find.len(), 4), (m.cost.len(), 2), (m.sends.len(), 3), (judged, 1)],
            Kind::Case(..) => vec![(m.cost.len(), 2), (m.hands.len(), 3), (m.sends.len(), 3), (judged, 1)],
        }
    }
    pub fn round_over(&self, round: usize) -> bool {
        let (used, most) = self.used()[round];
        used >= most || self.solved()[round] > 0
    }
    pub fn over(&self) -> bool { self.round_over(self.m.stage) }
    pub fn won(&self) -> bool { self.solved()[self.m.stage] > 0 }
    /// What the comments sent so far say about one choice.
    pub fn choice(&self, part: usize, option: u8) -> Choice {
        let Some(answer) = self.p.reply().and_then(|r| r.parts.get(part)).map(|x| x.answer) else { return Choice::Wrong };
        let sent = |x: u8| self.m.sends.iter().any(|s| s[part] == x);
        if sent(answer) { return if option == answer { Choice::Right } else { Choice::Late } }
        if sent(option) { Choice::Wrong } else { Choice::Open }
    }
    /// Tries left in this round.
    pub fn left(&self) -> usize { let (used, most) = self.used()[self.m.stage]; most.saturating_sub(used) }
    pub fn score(&self) -> u32 {
        let s = self.solved();
        match self.p.kind {
            Kind::Build(_) => engine::score(s[0], s[1], s[2]),
            Kind::Review(..) => engine::review_score(s[0], s[1], s[2], s[3]),
            Kind::Case(..) => engine::review_score(s[1], s[0], s[2], s[3]),
        }
    }
}

impl Moves {
    pub fn started(&self) -> bool {
        self.stage > 0 || !self.cost.is_empty() || !self.tries.is_empty() || !self.find.is_empty() || !self.held.is_empty()
            || !self.hands.is_empty() || self.slots.iter().any(Option::is_some)
    }
    /// Something is picked, and it isn't what they just tried.
    pub fn can_try(&self) -> bool { !self.held.is_empty() && self.hands.last() != Some(&self.held) }
    pub fn marks(&self) -> Vec<Vec<u8>> { self.tries.iter().map(|t| engine::mark(t, &ANSWER)).collect() }
    /// A slot stays filled once a try got it right.
    pub fn locked(&self, slot: usize) -> bool { self.tries.iter().any(|t| usize::from(t[slot]) == slot) }
    fn next_slot(&self) -> Option<usize> { (0..5).find(|i| self.slots[*i].is_none() && !self.locked(*i)) }
    pub fn ready(&self) -> bool { self.next_slot().is_none() }
}

/// The order of the tiles and the choices in a build puzzle. It's the same on every device.
fn tiles(day: u32, id: Option<usize>) -> (Vec<u8>, Vec<u8>) {
    let seed = id.map_or_else(|| (no(day) as u32).wrapping_mul(101), |id| (id as u32 * 101).wrapping_add(day));
    (engine::shuffle(seed, 8), engine::shuffle(seed.wrapping_add(7), 4))
}

/// Whether these moves could have been made in this puzzle.
fn fits(m: &Moves, p: &Puzzle) -> bool {
    let reply = |r: &Reply| {
        let hunt = m.hunt.as_deref().unwrap_or_default();
        m.sends.len() <= 3
            && m.sends.iter().flat_map(|s| s.iter().zip(&r.parts)).all(|(x, part)| usize::from(*x) < part.options.len())
            && hunt.len() <= if r.bug.is_some() && m.verdict.is_some() { HUNTS } else { 0 }
            && hunt.iter().all(|x| usize::from(*x) < r.code.len())
            && m.pick.iter().zip(&r.parts).all(|(x, part)| x.is_none_or(|x| usize::from(x) < part.options.len()))
    };
    let thing = |h: &Hands, i: &u8| usize::from(*i) < h.things.len();
    m.stage < p.rounds() && m.cost.len() <= 2 && m.cost.iter().all(|x| *x < 4) && match &p.kind {
        Kind::Build(b) => m.bank.len() == 8 && m.opts.len() == 4 && m.tries.len() <= 5 && m.tries.iter().flatten().chain(m.slots.iter().flatten()).all(|x| *x < 8)
            && m.steer.len() <= 2 && m.steer.iter().all(|x| usize::from(*x) < b.steer.options.len()),
        Kind::Review(pr, r) => reply(r) && m.find.len() <= 4 && m.find.iter().all(|x| usize::from(*x) < pr.code.len()),
        Kind::Case(_, h, r) => reply(r) && m.hands.len() <= 3 && m.hands.iter().flatten().chain(&m.held).all(|x| thing(h, x)),
    }
}

impl Game {
    /// `fetch` starts getting the puzzle for a day. What it finds goes to `arrived`.
    pub fn new(prefs: Prefs, clock: fn() -> u32, fetch: Box<dyn Fn(u32)>) -> Game {
        let saved = prefs.get::<String>(SAVE).and_then(|s| parse_owned(&s).ok());
        let (recall, asked) = saved.as_ref().map(read_recall).unwrap_or_default();
        let owner = saved.as_ref().and_then(|v| Some(v.get("owner")?.as_str()?.to_owned()));
        let (log, daily, runs) = saved.map(|v| read_save(&v)).unwrap_or_default();
        let today = clock();
        let dir = prefs.path().and_then(|p| Some(p.parent()?.join("daily")));
        let played = log.iter().filter(|e: &&Entry| e.moves.as_ref().is_some_and(|m| m.id.is_none())).map(|e| e.day);
        let shelf = Shelf::open(dir, played.chain(daily.as_ref().map(|m| m.day)).chain(today..=today + AHEAD).collect::<BTreeSet<_>>());
        Game {
            log, daily, runs, recall, asked, owner, account: Account::default(), account_from: Screen::Library, topping: vec![], cur: None, got: if shelf.get(today).is_some() { Got::Ready } else { Got::Loading },
            screen: Screen::Home, visit: 0, turn: 0, frame: 0, size: 0, month: 0, just: None, shared: None, copied: None,
            answers: false, prompt: false, card: None, card_from: Screen::Library, from_history: false, again: false,
            reminder: prefs.get::<String>(REMIND).map_or(Remind::Unasked, |t| Remind::read(&t)), refused: false, just_reminded: false,
            credit: None, settings_from: Screen::Library, ring: Box::new(|_, _| {}), motion: Motion::default(), calm: Cell::new(false),
            clock, fetch, opened: false, minutes: -1, shown_day: today, prefs, shelf,
        }
    }

    /// `ring` plans the reminders. What the phone says goes to `rang`.
    pub fn with_reminders(self, ring: Ring) -> Game { Game { ring, ..self } }

    pub fn today(&self) -> u32 { (self.clock)() }
    /// Nobody has finished a daily puzzle on this phone yet, so the rounds explain themselves.
    pub fn newcomer(&self) -> bool { self.log.is_empty() }
    pub fn saved_ok(&self) -> bool { self.prefs.last_save_ok() && self.prefs.is_persistent() }
    pub fn entry(&self, day: u32) -> Option<&Entry> { self.log.iter().find(|e| e.day == day) }
    pub fn puzzle(&self, day: u32) -> Option<&Arc<Puzzle>> { self.shelf.get(day) }
    /// A past day with its puzzle, unless either is gone.
    pub fn past(&self, day: u32) -> Option<Play> {
        let m = self.entry(day)?.moves.clone()?;
        let p = match m.id { Some(id) => lessons::all().lessons.get(id)?.puzzle(), None => self.shelf.get(day)? };
        Play::new(m, p.clone(), false)
    }

    // Getting puzzles.

    /// Runs now and then while the app is open: starts the first download, then keeps the time left and the day right.
    pub fn minute(&mut self, tx: &mut Tx) -> bool {
        if !std::mem::replace(&mut self.opened, true) {
            self.open();
            self.account.open();
        }
        let left = dates::minutes_left();
        if left == self.minutes { return false }
        self.minutes = left;
        tx.wake_after(Duration::from_secs(20));
        if self.today() != self.shown_day { self.came_back() }
        true
    }
    /// Someone has started or finished this day's puzzle, so it must not change.
    fn begun(&self, day: u32) -> bool {
        self.shelf.get(day).is_some() && (self.entry(day).is_some() || self.daily.as_ref().is_some_and(|m| m.day == day && m.started()))
    }
    #[cfg(test)]
    pub fn set_ring(&mut self, ring: Ring) { self.ring = ring }
    #[cfg(test)]
    pub fn stocked(&mut self, day: u32, text: &str) { self.shelf.put(day, text).expect("a good puzzle") }
    /// Gets today's puzzle, then the next few mornings.
    pub fn open(&mut self) {
        let day = self.today();
        self.shown_day = day;
        self.got = if self.shelf.get(day).is_some() { Got::Ready } else { Got::Loading };
        self.want(day);
        self.ring(false);
    }
    fn want(&mut self, day: u32) {
        // Today's puzzle can't change any more, so go on to the mornings after it.
        if self.begun(day) { self.next_morning(day) } else { (self.fetch)(day) }
    }
    fn next_morning(&mut self, after: u32) {
        if after < self.today() + AHEAD { self.want(after + 1) } else { self.top_up() }
    }
    /// Results that just came from an account also need their puzzles.
    pub fn stock_played(&mut self) {
        // A download that's under way goes on to the next one by itself.
        if self.topping.is_empty() && self.log.iter().any(|e| e.shared() && self.shelf.get(e.day).is_none()) { self.top_up() }
    }
    /// Puzzles played before takeaways, cards and recall questions existed get them now, and ones played elsewhere are downloaded.
    fn top_up(&mut self) {
        self.topping = self.log.iter().filter(|e| match self.shelf.get(e.day) {
            Some(_) => self.shelf.lacks(e.day),
            None => e.shared(),
        }).map(|e| e.day).collect();
        self.top_up_next();
        self.ring(false); // Now with the titles of the next mornings.
    }
    fn top_up_next(&self) {
        if let Some(day) = self.topping.last() { (self.fetch)(*day) }
    }
    /// A download has finished, one way or another.
    pub fn arrived(&mut self, day: u32, answer: Answer) {
        if self.topping.last() == Some(&day) {
            self.topping.pop();
            match answer {
                // One this app can't read shows only its score.
                Answer::File(text) if self.shelf.get(day).is_none() => { let _ = self.shelf.put(day, &text); }
                Answer::File(text) => self.shelf.top_up(day, &text),
                Answer::Missing if self.shelf.get(day).is_none() => self.shelf.put_spare(day),
                Answer::Missing => {}
                Answer::Failed => self.topping.clear(),
            }
            return self.top_up_next();
        }
        let today = day == self.today();
        // They started while it was loading.
        let playing = matches!(self.screen, Screen::Lesson | Screen::Play) && self.cur.as_ref().is_some_and(|c| !c.practice && c.m.id.is_none() && c.m.day == day);
        let before = self.shelf.get(day).cloned();
        let had = if before.is_some() { Got::Ready } else { Got::Offline };
        let got = if self.begun(day) || playing { had } else {
            match answer {
                Answer::File(text) => match self.shelf.put(day, &text) {
                    Ok(()) => Got::Ready,
                    Err(Bad::New) => Got::Update,
                    Err(Bad::Broken) => had,
                },
                Answer::Missing if today => { self.shelf.put_spare(day); Got::Ready }
                Answer::Missing => Got::Offline,
                Answer::Failed => had,
            }
        };
        if today {
            self.got = got;
            // The puzzle was corrected after someone looked at it, so deal it again.
            if self.shelf.get(day).map(Arc::as_ptr) != before.as_ref().map(Arc::as_ptr) {
                self.daily = self.daily.take().filter(|m| m.day != day || m.started());
            }
        }
        if got == Got::Ready { self.next_morning(day) } else if !today { self.top_up() }
    }
    /// The app can stay open overnight, so look for a new day when it comes back.
    pub fn came_back(&mut self) {
        let new = self.today() != self.shown_day;
        if new && !matches!(self.screen, Screen::Lesson | Screen::Play) { self.show(Screen::Home, 0) }
        if new || self.got == Got::Offline { self.open() }
        else if self.refused { self.ring(false) } // They may have just allowed it in the phone's settings.
        self.account.came_back();
    }

    // Scores.

    pub fn next_id(&self) -> usize {
        let from = self.runs.len().saturating_sub(100);
        let history: Vec<_> = self.runs[from..].iter().map(|r| [r.lesson as u8, r.score]).collect();
        engine::pick(&history, lessons::all().lessons.len() as u32) as usize
    }
    fn days(&self) -> Vec<u32> {
        let mut days: Vec<_> = self.log.iter().map(|e| e.day).collect();
        days.sort_unstable();
        days.dedup();
        days
    }
    pub fn streak(&self) -> u32 { engine::streak(&self.days(), self.today()) }
    pub fn best_streak(&self) -> u32 { engine::best_streak(&self.days()) }
    pub fn best(&self, id: usize) -> Option<u8> { self.runs.iter().filter(|r| r.lesson == id).map(|r| r.score).max() }
    /// The habits from finished puzzles, latest first.
    pub fn habits(&self) -> Vec<String> {
        let all = &lessons::all().lessons;
        let played = self.log.iter().rev().filter_map(|e| match e.moves.as_ref()?.id {
            Some(id) => all.get(id).map(|l| l.puzzle()),
            None => self.shelf.get(e.day),
        });
        let learned = all.iter().enumerate().filter(|(i, _)| self.best(*i).is_some()).map(|(_, l)| l.puzzle());
        let mut tips: Vec<String> = vec![];
        for p in played.chain(learned) { if !tips.contains(&p.tip) { tips.push(p.tip.clone()) } }
        tips.truncate(6);
        tips
    }

    // Saving.

    pub fn save(&mut self) {
        let log = self.log.iter().map(|e| object([
            ("day", Value::from(u64::from(e.day))), ("title", Value::from(e.title.as_str())), ("score", Value::from(e.score)),
            ("play", e.moves.as_ref().map_or(Value::Null, write_moves)),
        ])).collect();
        let runs = self.runs.iter().map(|r| Value::Array(vec![Value::from(r.lesson as u64), Value::from(r.score), Value::from(r.key.as_str())])).collect();
        let whole = |n: u32| Value::from(u64::from(n));
        let recall = self.recall.iter().map(|(day, r)| (day.to_string(), object([("on", whole(r.on)), ("right", whole(r.right)), ("ever", Value::from(r.ever))]))).collect();
        let asked = self.asked.map_or(Value::Null, |a| object([("on", whole(a.on)), ("day", whole(a.day)), ("pick", Value::from(a.pick))]));
        let json = object([("log", Value::Array(log)), ("daily", self.daily.as_ref().map_or(Value::Null, write_moves)), ("runs", Value::Array(runs)), ("recall", Value::Object(recall)), ("asked", asked),
            ("owner", self.owner.as_deref().map_or(Value::Null, Value::from))]);
        // A failed save shows on the home screen. The game goes on.
        let _ = self.prefs.set(SAVE, &json.to_string());
    }
    /// Forgets everything that was played.
    pub fn clear(&mut self) {
        (self.log, self.daily, self.runs, self.recall, self.asked, self.owner) = (vec![], None, vec![], BTreeMap::new(), None, None);
    }
    /// The login on this phone is over, and everything is in the account.
    pub fn logged_out(&mut self) {
        self.clear();
        self.save();
        self.ring(false);
        self.show(Screen::Home, -1);
    }
    /// The account is gone, and what's on this phone is only here now.
    pub fn disown(&mut self) {
        self.owner = None;
        self.save();
    }
    /// Keeps today's puzzle after a move. Practice stays in memory.
    fn keep(&mut self) {
        if let Some(cur) = self.cur.as_ref().filter(|c| !c.practice) {
            self.daily = Some(cur.m.clone());
            self.save();
        }
    }

    // Moving around.

    fn show(&mut self, screen: Screen, turn: i8) {
        self.screen = screen;
        self.turn = turn;
        self.visit += 1;
        self.again = false;
        self.just = None;
        self.just_reminded = false;
        self.credit = None;
        self.shared = None;
        self.copied = None;
        self.answers = false;
        self.prompt = false;
        self.motion.stop();
        self.size = self.cur.as_ref().map_or(0, |c| c.p.race.sizes.len() - 1);
    }
    /// Goes back to where people came from: the library for its lessons, the result for a lesson read again,
    /// where a card was opened, or else home.
    pub fn close(&mut self) {
        let to = match self.screen {
            Screen::Card => self.card_from,
            Screen::Account => self.account_from,
            Screen::Settings => self.settings_from,
            Screen::Credits => Screen::Settings,
            Screen::Lesson if self.again => Screen::Result,
            Screen::Lesson | Screen::Play | Screen::Result if self.cur.as_ref().is_some_and(|c| c.practice) => Screen::Library,
            _ => Screen::Home,
        };
        if to != Screen::Result { self.from_history = false }
        self.show(to, -1);
    }
    pub fn library(&mut self) { self.show(Screen::Library, 1) }
    pub fn history(&mut self) {
        let back = self.screen == Screen::Result && self.from_history;
        if !back { self.month = dates::month_of(self.today()) }
        self.from_history = false;
        self.show(Screen::History, if back { -1 } else { 1 });
    }
    pub fn open_account(&mut self) {
        self.account.visit();
        if self.screen != Screen::Account { self.account_from = self.screen }
        self.show(Screen::Account, 1);
    }
    /// Whether the calendar can go back a month, and on a month.
    pub fn months(&self) -> (bool, bool) {
        (dates::month_start(self.month) > dates::FIRST, dates::month_start(self.month + 1) <= self.today())
    }
    pub fn turn_month(&mut self, by: i32) {
        let (back, on) = self.months();
        if if by < 0 { back } else { on } { self.month = self.month.saturating_add_signed(by) }
    }

    fn deal(day: u32, id: Option<usize>, p: &Puzzle) -> Moves {
        let mut m = Moves { id, day, ..Moves::default() };
        if matches!(p.kind, Kind::Build(_)) {
            m.next = Some(0);
            (m.bank, m.opts) = tiles(day, id);
        } else {
            m.hunt = Some(vec![]);
        }
        m
    }
    /// Puts today's puzzle on screen where it was left. Returns false if there is none to play.
    fn begin_daily(&mut self) -> bool {
        let day = self.today();
        let Some(p) = self.shelf.get(day).cloned().filter(|_| self.entry(day).is_none()) else { return false };
        let going = self.daily.clone().filter(|m| m.day == day && m.id.is_none()).and_then(|m| Play::new(m, p.clone(), false));
        let fresh = going.is_none();
        self.cur = going.or_else(|| Play::new(Self::deal(day, None, &p), p, false));
        if fresh { self.keep() }
        true
    }
    pub fn read_daily(&mut self) {
        if !self.begin_daily() { return }
        self.frame = 0;
        self.show(Screen::Lesson, 1);
    }
    pub fn play_daily(&mut self) {
        if self.begin_daily() { self.show(Screen::Play, 1) }
    }
    pub fn practice(&mut self, id: usize) {
        let Some(lesson) = lessons::all().lessons.get(id) else { return };
        if !self.cur.as_ref().is_some_and(|c| c.practice && !c.done && c.m.id == Some(id)) {
            let p = lesson.puzzle().clone();
            self.cur = Play::new(Self::deal(self.today(), Some(id), &p), p, true);
        }
        self.frame = 0;
        self.show(Screen::Lesson, 1);
    }
    pub fn play(&mut self) { self.show(Screen::Play, 1) }
    pub fn result(&mut self, day: u32) {
        let Some(play) = self.past(day) else { return };
        self.from_history = self.screen == Screen::History;
        self.cur = Some(play);
        self.show(Screen::Result, 1);
    }
    /// Opens the lesson from its result, or in the middle of the puzzle.
    pub fn review(&mut self) {
        let again = self.screen == Screen::Result;
        self.frame = 0;
        self.show(Screen::Lesson, 1);
        self.again = again;
    }
    /// The latest days with something to take away, newest first.
    pub fn learned(&self) -> Vec<(u32, &Arc<Puzzle>)> {
        self.log.iter().rev().filter(|e| e.day >= dates::FIRST && self.past(e.day).is_some_and(|c| c.p.takeaway.is_some()))
            .filter_map(|e| Some((e.day, self.shelf.get(e.day)?))).take(5).collect()
    }

    // Moves. Each returns nothing if the move can't be made now.

    pub fn clear_slot(&mut self, slot: usize) {
        let Some(c) = self.cur.as_mut().filter(|c| c.m.stage == 0 && !c.over() && !c.m.locked(slot)) else { return };
        c.m.slots[slot] = None;
        c.m.next = Some(slot);
        self.just = None;
        self.keep();
    }
    pub fn place(&mut self, tile: u8) -> Option<()> {
        let m = &mut self.cur.as_mut().filter(|c| !c.over())?.m;
        if m.slots.contains(&Some(tile)) || usize::from(tile) < 5 && m.locked(tile.into()) { return None }
        m.slots[m.next?] = Some(tile);
        m.next = m.next_slot();
        self.just = None;
        self.keep();
        Some(())
    }
    /// Marks the five lines. Returns the lines, their marks and which slots were new.
    pub fn check(&mut self) -> Option<([u8; 5], Vec<u8>, Vec<usize>)> {
        let c = self.cur.as_mut().filter(|c| c.m.ready() && !c.over())?;
        let fresh = (0..5).filter(|i| c.m.slots[*i].is_some()).collect();
        let guess = std::array::from_fn(|i| c.m.slots[i].unwrap_or(i as u8));
        c.m.tries.push(guess);
        c.m.slots = [None; 5];
        c.m.next = c.m.next_slot();
        self.just = None;
        self.keep();
        Some((guess, engine::mark(&guess, &ANSWER), fresh))
    }

    fn answered(&mut self, pick: u8, right: bool) {
        self.just = Some(if right { Just::Right(pick) } else { Just::Wrong(pick) });
        self.keep();
    }
    /// Returns how close the line is, as `engine::near` does.
    pub fn find(&mut self, line: u8) -> Option<u8> {
        let c = self.cur.as_mut().filter(|c| !c.over() && !c.m.find.contains(&line))?;
        let Kind::Review(pr, _) = &c.p.kind else { return None };
        let heat = engine::near(line, pr.answer);
        c.m.find.push(line);
        self.answered(line, heat == 2);
        Some(heat)
    }
    pub fn cost(&mut self, option: u8) -> Option<bool> {
        let c = self.cur.as_mut().filter(|c| !c.over() && !c.m.cost.contains(&option))?;
        let right = option == c.p.cost.answer;
        c.m.cost.push(option);
        self.answered(option, right);
        Some(right)
    }
    pub fn steer(&mut self, option: u8) -> Option<bool> {
        let c = self.cur.as_mut().filter(|c| !c.over() && !c.m.steer.contains(&option))?;
        let Kind::Build(b) = &c.p.kind else { return None };
        let right = option == b.steer.answer;
        c.m.steer.push(option);
        self.answered(option, right);
        Some(right)
    }
    /// Picks one thing up, or puts it back.
    pub fn hold(&mut self, thing: u8) -> Option<()> {
        let c = self.cur.as_mut().filter(|c| !c.over())?;
        let Kind::Case(_, h, _) = &c.p.kind else { return None };
        if h.open == Some(thing.into()) { return None }
        let held = &mut c.m.held;
        match held.binary_search(&thing) { Ok(i) => { held.remove(i); } Err(i) => held.insert(i, thing) }
        self.just = None;
        self.keep();
        Some(())
    }
    pub fn try_hands(&mut self) -> Option<bool> {
        // The things stay picked after a miss, so that only the wrong ones need a change.
        let c = self.cur.as_mut().filter(|c| !c.over() && c.m.can_try())?;
        c.m.hands.push(c.m.held.clone());
        let right = c.won();
        self.answered(0, right);
        Some(right)
    }
    pub fn pick(&mut self, part: usize, option: u8) -> Option<()> {
        let c = self.cur.as_mut().filter(|c| !c.over())?;
        if c.choice(part, option) != Choice::Open { return None }
        *c.m.pick.get_mut(part)? = Some(option);
        self.just = None;
        self.keep();
        Some(())
    }
    /// Sends the comment. Returns how many of the three parts are right.
    /// Three choices and three tries, and a wrong choice is crossed out, so the third try always lands.
    pub fn post(&mut self) -> Option<usize> {
        let c = self.cur.as_mut().filter(|c| !c.over())?;
        let [Some(x), Some(y), Some(z)] = c.m.pick else { return None };
        let right = c.p.reply()?.parts.each_ref().map(|p| p.answer);
        c.m.sends.push([x, y, z]);
        c.m.pick = std::array::from_fn(|i| c.m.pick[i].filter(|x| *x == right[i]));
        let hits = c.m.pick.iter().flatten().count();
        if hits == 3 { self.keep(); self.show(Screen::Play, 1) } else { self.just = Some(Just::Sent); self.keep() }
        Some(hits)
    }
    pub fn judge(&mut self, merge: bool) -> Option<()> {
        let c = self.cur.as_mut().filter(|c| !c.over() && c.m.verdict.is_none() && c.p.reply().is_some())?;
        c.m.verdict = Some(merge);
        self.just = Some(Just::Judged);
        self.keep();
        Some(())
    }
    /// There's a bug, so the next job is to find it.
    pub fn alarm(&mut self) {
        self.show(Screen::Play, 0);
        self.just = Some(Just::Judged);
    }
    pub fn hunt(&mut self, line: u8) -> Option<()> {
        let c = self.cur.as_mut().filter(|c| c.hunting())?;
        let blank = c.p.reply()?.code.get(usize::from(line))?.trim().is_empty();
        c.m.hunt.as_mut().filter(|h| !blank && !h.contains(&line))?.push(line);
        self.just = Some(if c.hunting() { Just::Wrong(line) } else { Just::Judged });
        self.keep();
        Some(())
    }

    // The morning reminder.

    /// Plans the next two weeks, without today if it's been played. The phone skips a time that has passed.
    pub fn ring(&self, ask: bool) {
        let Remind::At(at) = self.reminder else { return };
        let today = self.today();
        let bells: Vec<_> = (today..today + remind::DAYS).filter(|day| self.entry(*day).is_none()).map(|day| {
            let body = self.shelf.get(day).map_or_else(|| format!("{APP_NAME} #{} is waiting for you.", no(day)), |p| format!("{}. {}", p.title, p.hook));
            Bell { day, at, body }
        }).collect();
        (self.ring)(&bells, ask);
    }
    /// The phone has said whether it allows reminders.
    pub fn rang(&mut self, says: Says) {
        match says {
            Says::Refused => self.refused = true,
            Says::Allowed => self.refused = false,
            Says::Waiting => {}
            // Nothing will ring, so offer it again.
            Says::Unasked => if matches!(self.reminder, Remind::At(_)) {
                self.reminder = Remind::Unasked;
                let _ = self.prefs.set(REMIND, &self.reminder.write());
            },
        }
    }
    fn choose(&mut self, to: Remind, ask: bool) {
        self.reminder = to;
        // If it can't be saved, it's right until the app closes.
        let _ = self.prefs.set(REMIND, &to.write());
        if to == Remind::Off { (self.ring)(&[], false) } else { self.ring(ask) }
    }
    pub fn remind(&mut self, on: bool) {
        self.just_reminded = on;
        self.choose(if on { Remind::At(remind::USUAL) } else { Remind::Off }, on);
    }
    pub fn can_shift(&self, by: i32) -> bool { self.shifted(by).is_some() }
    fn shifted(&self, by: i32) -> Option<u32> {
        let Remind::At(at) = self.reminder else { return None };
        at.checked_add_signed(by * remind::STEP as i32).filter(|at| *at < 1440)
    }
    /// Moves the reminder half an hour earlier or later.
    pub fn shift(&mut self, by: i32) -> Option<u32> {
        let at = self.shifted(by)?;
        self.choose(Remind::At(at), false);
        Some(at)
    }
    pub fn settings(&mut self) {
        self.settings_from = self.screen;
        self.show(Screen::Settings, 1);
    }
    pub fn credits(&mut self) { self.show(Screen::Credits, 1) }

    // Pattern cards.

    /// One card for each pattern people have played, latest first.
    pub fn deck(&self) -> Vec<Kept> {
        let mut deck: Vec<Kept> = vec![];
        for e in self.log.iter().rev().filter(|e| e.shared()) {
            let Some(p) = self.shelf.get(e.day).filter(|p| deck.iter().all(|x| x.p.topic != p.topic)) else { continue };
            if let Some(from) = self.shelf.card(&p.topic) { deck.push(Kept { day: e.day, p: p.clone(), from: from.clone() }) }
        }
        deck
    }
    /// Lines filled on a pattern's sun, out of five: one for each day at 90 or more, and one for each puzzle recalled later.
    pub fn filled(&self, topic: &str) -> usize {
        let days = self.log.iter().filter(|e| e.shared() && self.shelf.get(e.day).is_some_and(|p| p.topic == topic && matches!(p.kind, Kind::Case(..))));
        days.map(|e| usize::from(e.score >= 90) + usize::from(self.recall.get(&e.day).is_some_and(|r| r.ever))).sum::<usize>().min(5)
    }

    // Recall.

    /// The day of the earlier puzzle to ask about today. Each right answer makes the next wait longer.
    pub fn due(&self) -> Option<u32> {
        let today = self.today();
        if let Some(a) = self.asked.filter(|a| a.on == today) { return Some(a.day) }
        let late = self.log.iter().filter(|e| e.shared() && e.day < today && self.shelf.get(e.day).is_some_and(|p| p.recall.is_some())).filter_map(|e| {
            let r = self.recall.get(&e.day);
            let late = i64::from(today) - i64::from(r.map_or(e.day, |r| r.on)) - i64::from(engine::gap(r.map_or(0, |r| r.right)));
            (late >= 0).then_some((late, e.day))
        });
        late.max_by_key(|(late, day)| (*late, std::cmp::Reverse(*day))).map(|(_, day)| day)
    }
    /// One question a day, and one try. The score stays as it is.
    pub fn answer_recall(&mut self, option: u8) -> Option<bool> {
        let (today, day) = (self.today(), self.due()?);
        if self.asked.is_some_and(|a| a.on == today) { return None }
        let right = option == self.shelf.get(day)?.recall.as_ref()?.answer;
        let was = self.recall.get(&day).copied().unwrap_or_default();
        self.asked = Some(Asked { on: today, day, pick: option });
        self.recall.insert(day, Recall { on: today, right: if right { was.right.saturating_add(1) } else { 0 }, ever: right || was.ever });
        self.save();
        self.account.sync();
        self.just = Some(if right { Just::Right(option) } else { Just::Wrong(option) });
        Some(right)
    }

    pub fn open_card(&mut self, day: u32) {
        let Some(card) = self.deck().into_iter().find(|x| x.day == day) else { return };
        self.card = Some(card);
        self.card_from = self.screen;
        self.show(Screen::Card, 1);
    }
    /// Something to paste into any coding agent, so the lesson lands in people's own code.
    pub fn prompt_text(&self) -> Option<String> {
        let kept = self.card.as_ref().filter(|_| self.screen == Screen::Card);
        let p = kept.map(|x| &x.p).or(self.cur.as_ref().map(|c| &c.p))?;
        let deck = self.deck();
        let card = kept.or(deck.iter().find(|x| x.p.topic == p.topic)).map(Kept::card);
        let say = p.card.as_ref().or(card).map_or(&p.idea[0], |c| &c.say);
        Some(format!("I just practiced this pattern: {}. {say} I reach for it when {}.

Help me use it in my own code:
1. Look for up to three places where it would help. If you can’t see my code, ask me to paste some.
2. For each one, show me the lines, how time and memory grow today, and how they would grow after the change.
3. Tell me which one matters most with realistic data. If none do, say so.
4. Before you change anything, ask me one question to check that I understand why it works.
5. Then make the change, and prove it: compare it with the old version on small random inputs, and time it at two sizes.

A habit I’m building: {}", p.topic, p.cue, p.tip))
    }

    /// On to the next round, or to the score after the last one.
    pub fn next_stage(&mut self) {
        let Some(c) = self.cur.as_mut().filter(|c| c.over()) else { return };
        if c.m.stage + 1 < c.p.rounds() {
            c.m.stage += 1;
            self.keep();
            return self.show(Screen::Play, 1);
        }
        let score = c.score() as u8;
        if c.practice {
            if !std::mem::replace(&mut c.done, true) && let Some(id) = c.m.id { self.runs.push(Run::new(id, score)) }
        } else {
            let c = c.clone();
            if self.entry(c.m.day).is_some() {
                // Another device finished it first, so that's the result that counts.
                self.cur = self.past(c.m.day).or(Some(c.clone()));
            } else {
                self.log.push(Entry { day: c.m.day, score, title: c.p.title.clone(), moves: Some(c.m.clone()) });
                self.log.sort_by_key(|e| e.day);
            }
            self.daily = self.daily.take().filter(|m| m.day != c.m.day);
            self.ring(false); // Not today any more.
        }
        self.save();
        self.account.sync();
        self.from_history = false;
        self.show(Screen::Result, 1);
    }

    /// The text people paste to friends. It never gives away an answer.
    pub fn share_text(&self) -> Option<String> {
        let c = self.cur.as_ref()?;
        let (m, p, s, score) = (&c.m, &c.p, c.solved(), c.score());
        let row = |marks: &mut dyn Iterator<Item = u8>| marks.map(|x| ["⬛", "🟨", "🟩"][usize::from(x)]).collect::<String>();
        let hit = |picks: &[u8], answer: u8| row(&mut picks.iter().map(|x| if *x == answer { 2 } else { 0 }));
        let mut out = vec![
            format!("{} {}{} {}", if c.shipped_bug() { "🐛" } else if score >= 60 { "👍" } else { "👀" }, APP_NAME, if c.practice || m.day < dates::FIRST { String::new() } else { format!(" #{}", no(m.day)) }, p.title),
            format!("{score}/100 “{}”", c.verdict()), String::new(),
        ];
        match &p.kind {
            Kind::Build(_) => {
                out.extend(m.marks().iter().map(|m| m.iter().map(|x| ["🪤", "🟨", "🟩"][usize::from(*x)]).collect()));
                out.push(String::new());
                out.push(format!("💸 {}", ["Sent the cloud bill to finance", "Priced it first try", "Priced it on the second guess"][s[1] as usize]));
                out.push(format!("🤖 {}", ["Let the agent merge to main", "Caught the agent red-handed", "Caught the agent on a second look"][s[2] as usize]));
            }
            Kind::Review(_, r) | Kind::Case(_, _, r) => {
                let price = if let Kind::Case(_, h, _) = &p.kind {
                    out.push(format!("🧠 {}", row(&mut m.hands.iter().map(|x| if *x == h.answer { 2 } else { u8::from(x.iter().any(|i| h.answer.contains(i))) }))));
                    "📈"
                } else {
                    if let Kind::Review(pr, _) = &p.kind { out.push(format!("🔍 {}", row(&mut m.find.iter().map(|x| engine::near(*x, pr.answer))))) }
                    "💸"
                };
                out.push(format!("{price} {}", hit(&m.cost, p.cost.answer)));
                let sends: Vec<_> = m.sends.iter().map(|x| row(&mut x.iter().zip(&r.parts).map(|(x, part)| if *x == part.answer { 2 } else { 0 }))).collect();
                out.push(format!("💬 {}", sends.join(" ")));
                out.push(match (s[3], r.ok) {
                    (1.., true) => "🚢 Shipped it",
                    (0, true) => "🛑 Blocked perfectly good code",
                    (1, false) => "🛡️ Caught a sneaky bug",
                    (2.., false) => "🛡️ Blocked a bug I couldn’t find",
                    (0, false) if c.found() => "🐛 Shipped a sneaky bug, then found it",
                    (0, false) => "🐛 Shipped a sneaky bug",
                }.to_owned());
                out.push(String::new());
            }
        }
        out.push(if let Kind::Case(Symptom { bars, .. }, ..) = &p.kind {
            let last = bars.last()?;
            format!("📉 {} down to {}", last.before, last.after)
        } else {
            format!("⚡ {} {} down to {}", commas(*p.race.work[0].last()?), p.race.unit, commas(*p.race.work[1].last()?))
        });
        let run = self.streak();
        if !c.practice && m.day == self.today() && run > 1 { out.push(format!("🔥 {run} days in a row")) }
        out.push(SITE.to_owned());
        Some(out.join("\n"))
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

// The save. It's one JSON text, read with care: a damaged part is skipped, so it can't take the rest with it.

pub fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(entries.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}
fn numbers(list: &[u8]) -> Value { Value::Array(list.iter().map(|n| Value::from(*n)).collect()) }
fn lists<T: AsRef<[u8]>>(all: &[T]) -> Value { Value::Array(all.iter().map(|l| numbers(l.as_ref())).collect()) }
fn maybe(list: &[Option<u8>]) -> Value { Value::Array(list.iter().map(|n| n.map_or(Value::Null, Value::from)).collect()) }

fn write_moves(m: &Moves) -> Value {
    object([
        ("id", m.id.map_or(Value::Null, |n| Value::from(n as u64))),
        ("day", Value::from(u64::from(m.day))),
        ("stage", Value::from(m.stage as u64)),
        ("cost", numbers(&m.cost)),
        ("slots", maybe(&m.slots)),
        ("next", m.next.map_or(Value::Null, |n| Value::from(n as u64))),
        ("tries", lists(&m.tries)),
        ("steer", numbers(&m.steer)),
        ("bank", numbers(&m.bank)),
        ("opts", numbers(&m.opts)),
        ("find", numbers(&m.find)),
        ("hands", lists(&m.hands)),
        ("held", numbers(&m.held)),
        ("sends", lists(&m.sends)),
        ("pick", maybe(&m.pick)),
        ("verdict", m.verdict.map_or(Value::Null, Value::from)),
        ("hunt", m.hunt.as_ref().map_or(Value::Null, |h| numbers(h))),
    ])
}

/// Small numbers. A list that isn't there is empty, and anything else in it spoils the whole.
fn read_numbers(v: Option<&Value>) -> Option<Vec<u8>> {
    let Some(v) = v else { return Some(vec![]) };
    v.as_array()?.iter().map(|n| u8::try_from(n.as_u64()?).ok()).collect()
}
fn read_lists(v: Option<&Value>) -> Option<Vec<Vec<u8>>> {
    let Some(v) = v else { return Some(vec![]) };
    v.as_array()?.iter().map(|x| read_numbers(Some(x))).collect()
}
fn read_maybe<const N: usize>(v: Option<&Value>) -> Option<[Option<u8>; N]> {
    let Some(v) = v else { return Some([None; N]) };
    let list: Option<Vec<_>> = v.as_array()?.iter().map(|n| if n.is_null() { Some(None) } else { u8::try_from(n.as_u64()?).ok().map(Some) }).collect();
    list?.try_into().ok()
}
fn fixed<const N: usize>(lists: Vec<Vec<u8>>) -> Option<Vec<[u8; N]>> { lists.into_iter().map(|t| t.try_into().ok()).collect() }
fn day(v: &Value) -> Option<u32> { v.get("day")?.as_u64().filter(|d| *d < 1_000_000).map(|d| d as u32) }

fn read_moves(v: &Value) -> Option<Moves> {
    let whole = |key: &str| v.get(key).filter(|x| !x.is_null()).map(|x| x.as_u64().map(|n| n as usize));
    let mut m = Moves {
        id: match whole("id") { Some(id) => Some(id.filter(|id| *id < lessons::all().lessons.len())?), None => None },
        day: day(v)?,
        stage: whole("stage")??,
        cost: read_numbers(v.get("cost"))?,
        slots: read_maybe(v.get("slots"))?,
        next: None,
        tries: fixed(read_lists(v.get("tries"))?)?,
        steer: read_numbers(v.get("steer"))?,
        bank: read_numbers(v.get("bank"))?,
        opts: read_numbers(v.get("opts"))?,
        find: read_numbers(v.get("find"))?,
        hands: read_lists(v.get("hands"))?,
        held: read_numbers(v.get("held"))?,
        sends: fixed(read_lists(v.get("sends"))?)?,
        pick: read_maybe(v.get("pick"))?,
        verdict: v.get("verdict").and_then(Value::as_bool),
        hunt: match v.get("hunt").filter(|x| !x.is_null()) { Some(x) => Some(read_numbers(Some(x))?), None => None },
    };
    let mixed = |list: &[u8], n: u8| { let mut l = list.to_vec(); l.sort_unstable(); l.is_empty() || l == (0..n).collect::<Vec<_>>() };
    if !mixed(&m.bank, 8) || !mixed(&m.opts, 4) || !m.held.is_sorted_by(|a, b| a < b) { return None }
    m.next = whole("next").flatten().filter(|n| *n < 5 && m.slots[*n].is_none() && !m.locked(*n)).or_else(|| m.next_slot());
    Some(m)
}

/// Saves from before there were recall questions have neither.
fn read_recall(v: &Value) -> (BTreeMap<u32, Recall>, Option<Asked>) {
    let whole = |v: &Value, key: &str| v.get(key)?.as_u64().and_then(|n| u32::try_from(n).ok());
    let recall = v.get("recall").and_then(Value::as_object).into_iter().flatten().filter_map(|(day, r)| {
        Some((day.parse().ok()?, Recall { on: whole(r, "on")?, right: whole(r, "right")?, ever: r.get("ever").and_then(Value::as_bool)? }))
    }).collect();
    let asked = v.get("asked").and_then(|a| Some(Asked { on: whole(a, "on")?, day: whole(a, "day")?, pick: whole(a, "pick")?.try_into().ok()? }));
    (recall, asked)
}

/// An account keeps a result the way the website saves it, which leaves out what only matters while playing.
impl Entry {
    pub fn shared_data(&self) -> Value {
        let mut data = vec![("title".to_owned(), Value::from(self.title.as_str()))];
        let Some(m) = &self.moves else { return Value::Object(data) };
        let mut play = vec![("stage", Value::from(m.stage as u64)), ("cost", numbers(&m.cost))];
        if m.bank.is_empty() {
            if m.find.is_empty() { play.push(("hands", lists(&m.hands))) } else { play.push(("find", numbers(&m.find))) }
            play.extend([("sends", lists(&m.sends)), ("verdict", m.verdict.map_or(Value::Null, Value::from))]);
            play.extend(m.hunt.as_ref().map(|h| ("hunt", numbers(h))));
        } else {
            play.extend([("tries", lists(&m.tries)), ("steer", numbers(&m.steer))]);
        }
        let play = play.into_iter().map(|(k, v)| (k.to_owned(), v));
        // Library lessons from before the shared puzzles have their moves next to the title.
        if let Some(id) = m.id { data.push(("id".to_owned(), Value::from(id as u64))); data.extend(play) } else { data.push(("play".to_owned(), Value::Object(play.collect()))) }
        Value::Object(data)
    }
    pub fn from_account(day: u32, score: u8, data: &Value) -> Entry {
        let moves = || {
            let mut v = data.get("play").unwrap_or(data).clone();
            let fields = v.as_object_mut()?;
            fields.retain(|(k, _)| k != "day");
            fields.push(("day".to_owned(), Value::from(u64::from(day))));
            let mut m = read_moves(&v)?;
            // The tiles aren't saved, but every device deals them the same way.
            if !m.tries.is_empty() && m.bank.is_empty() {
                (m.bank, m.opts) = tiles(day, m.id);
            }
            Some(m)
        };
        Entry { day, score, title: data.get("title").and_then(Value::as_str).unwrap_or_default().to_owned(), moves: moves() }
    }
}

type Saved = (Vec<Entry>, Option<Moves>, Vec<Run>);

fn read_save(v: &Value) -> Saved {
    let list = |key: &str| v.get(key).and_then(Value::as_array).unwrap_or_default();
    let score = |v: &Value| v.as_u64().filter(|s| *s <= 100).map(|s| s as u8);
    // Version 0.1 had the moves next to the score, and played the library in order.
    let old = v.get("runs").is_none();
    let mut log: Vec<Entry> = list("log").iter().filter_map(|e| Some(Entry {
        day: day(e)?,
        score: score(e.get("score")?)?,
        title: e.get("title").and_then(Value::as_str).unwrap_or_default().to_owned(),
        moves: read_moves(if old { e } else { e.get("play")? }),
    })).collect();
    log.sort_by_key(|e| e.day);
    let runs = if old { log.iter().filter_map(|e| Some(Run::new(e.moves.as_ref()?.id?, e.score))).collect() } else {
        list("runs").iter().filter_map(|r| {
            let id = r.index(0)?.as_u64().filter(|id| (*id as usize) < lessons::all().lessons.len())?;
            let score = score(r.index(1)?)?;
            // Runs from before there were accounts have no key.
            Some(r.index(2).and_then(Value::as_str).and_then(|key| Run::known(id as usize, score, key)).unwrap_or_else(|| Run::new(id as usize, score)))
        }).collect()
    };
    let daily = if old { None } else { v.get("daily").and_then(read_moves) };
    (log, daily, runs)
}
