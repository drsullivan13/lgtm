//! One puzzle, from the library or downloaded. Downloads come from outside the app, so everything the screens rely on
//! is checked here, once.

use rune::rune_json::{Value, parse_owned};

/// No real puzzle is near this big.
const MOST_BYTES: usize = 64 * 1024;

#[derive(Debug, PartialEq)]
pub enum Bad {
    /// Made for a newer version of the app.
    New,
    Broken,
}

#[derive(Debug, PartialEq)]
pub struct Puzzle {
    pub topic: String,
    pub title: String,
    pub hook: String,
    pub idea: [String; 2],
    pub cue: String,
    pub viz: Vec<Frame>,
    pub cost: Question,
    pub race: Race,
    pub tip: String,
    pub kind: Kind,
    /// What to keep about the pattern.
    pub card: Option<Card>,
    /// The page to read next.
    pub more: Option<Link>,
    /// A quick question for a later day.
    pub recall: Option<Question>,
    /// The principle behind the puzzle, for work beyond it.
    pub takeaway: Option<Takeaway>,
}

/// What to remember from a puzzle once it's done.
#[derive(Debug, PartialEq)]
pub struct Takeaway {
    pub say: String,
    pub why: String,
    /// Real systems that use it.
    pub place: String,
}

/// The pattern on one card, to use at work.
#[derive(Debug, PartialEq)]
pub struct Card {
    pub say: String,
    pub when: Vec<String>,
    pub code: Vec<String>,
    pub time: String,
    pub space: String,
    pub trap: String,
    pub more: Option<Link>,
}

/// A web page. It always starts with https.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub name: String,
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub enum Kind {
    Build(Build),
    Review(Pull, Reply),
    Case(Symptom, Hands, Reply),
}

/// Five lines to put in order, then one thing to catch the agent on.
#[derive(Debug, PartialEq)]
pub struct Build {
    pub task: String,
    pub code: Vec<(usize, Line)>,
    /// The first five are the answer in order. The last three are traps.
    pub tiles: Vec<String>,
    pub no: Vec<String>,
    pub say: String,
    /// The options are lines of code to tap.
    pub lines: bool,
    pub steer: Question,
}

#[derive(Debug, PartialEq)]
pub enum Line {
    Given(String),
    Slot(usize),
}

/// The agent's pull request, with one line to find.
#[derive(Debug, PartialEq)]
pub struct Pull {
    pub name: String,
    pub say: String,
    pub ask: String,
    pub code: Vec<String>,
    pub answer: u8,
    pub why: String,
}

#[derive(Debug, PartialEq)]
pub struct Symptom {
    pub say: String,
    pub bars: Vec<Bar>,
}

#[derive(Debug, PartialEq)]
pub struct Bar {
    pub name: String,
    pub before: String,
    pub after: String,
    /// Length before the fix, from 0 to 1.
    pub part: f32,
}

/// One step of the algorithm, done by tapping things.
#[derive(Debug, PartialEq)]
pub struct Hands {
    pub ask: String,
    pub say: String,
    pub things: Vec<String>,
    /// What the things are.
    pub row: Option<String>,
    /// A name for each thing, or nothing.
    pub names: Vec<String>,
    /// One for each miss.
    pub hints: Vec<String>,
    /// The one that is still arriving, or was looked at already. It can't be tapped.
    pub open: Option<usize>,
    pub answer: Vec<u8>,
    /// Tapped things leave, instead of staying.
    pub drop: bool,
    pub on: String,
    pub off: String,
    pub why: String,
}

/// What to tell the agent, in three parts, and the code it sends back.
#[derive(Debug, PartialEq)]
pub struct Reply {
    pub parts: [Part; 3],
    pub why: String,
    pub say: String,
    pub code: Vec<String>,
    pub ok: bool,
    pub verdict: String,
    /// The line with the bug, and that line corrected.
    pub bug: Option<(u8, String)>,
}

#[derive(Debug, PartialEq)]
pub struct Part {
    pub options: Vec<String>,
    pub answer: u8,
}

#[derive(Debug, PartialEq)]
pub struct Frame {
    pub cells: Vec<String>,
    pub marks: Vec<char>,
    pub pointers: Vec<Option<String>>,
    pub text: String,
    /// Cells per row, when the picture is a grid.
    pub grid: Option<usize>,
    pub tree: bool,
}

#[derive(Debug, PartialEq)]
pub struct Question {
    pub ask: String,
    pub options: Vec<String>,
    pub answer: u8,
    pub why: String,
    /// The options have no order from less to more.
    pub pick: bool,
}

#[derive(Debug, PartialEq)]
pub struct Race {
    pub sizes: Vec<u64>,
    pub of: String,
    pub unit: String,
    pub slow: String,
    pub fast: String,
    /// The work each way does, for each size.
    pub work: [Vec<u64>; 2],
}

impl Puzzle {
    pub fn reply(&self) -> Option<&Reply> {
        match &self.kind {
            Kind::Build(_) => None,
            Kind::Review(_, r) | Kind::Case(_, _, r) => Some(r),
        }
    }
    pub fn rounds(&self) -> usize { if matches!(self.kind, Kind::Build(_)) { 3 } else { 4 } }
}

/// Reads a downloaded puzzle.
pub fn read(text: &str) -> Result<Puzzle, Bad> {
    if text.len() > MOST_BYTES { return Err(Bad::Broken) }
    let v = parse_owned(text).map_err(|_| Bad::Broken)?;
    let version = v.get("v").and_then(Value::as_u64).ok_or(Bad::Broken)?;
    let kind = string(&v, "kind").ok_or(Bad::Broken)?;
    if version != 1 || !["build", "review", "case"].contains(&kind.as_str()) { return Err(Bad::New) }
    puzzle(&v, &kind).ok_or(Bad::Broken)
}

/// Adds what `new` has for later days to `old`, the same puzzle from before those existed. The rest stays as it was played.
pub fn topped_up(old: &str, new: &str) -> Option<String> {
    let (mut old, new) = (parse_owned(old).ok()?, parse_owned(new).ok()?);
    let entries = old.as_object_mut()?;
    for key in ["card", "more", "recall", "takeaway"] {
        let Some(value) = new.get(key) else { continue };
        entries.retain(|(k, _)| k != key);
        entries.push((key.to_owned(), value.clone()));
    }
    Some(old.to_string())
}

fn puzzle(v: &Value, kind: &str) -> Option<Puzzle> {
    let race = v.get("race")?;
    let work = [counts(race, "a")?, counts(race, "b")?];
    build(v, kind, string(v, "topic")?, work)
}

/// A lesson from the library has no topic or race numbers of its own.
pub fn lesson(v: &Value, topic: &str, work: impl Fn(u32) -> (u64, u64)) -> Option<Puzzle> {
    let (a, b) = counts(v.get("race")?, "n")?.iter().map(|n| work(*n as u32)).unzip();
    build(v, "build", topic.to_owned(), [a, b])
}

fn build(v: &Value, kind: &str, topic: String, work: [Vec<u64>; 2]) -> Option<Puzzle> {
    let race = v.get("race")?;
    let steer = v.get("steer")?;
    let race = Race {
        sizes: counts(race, "n")?,
        of: string(race, "of")?,
        unit: string(race, "unit")?,
        slow: string(race, "slow")?,
        fast: string(race, "fast")?,
        work,
    };
    let viz: Option<Vec<Frame>> = list(v, "viz", 1..=8)?.iter().map(frame).collect();
    let cost = v.get("cost")?;
    Some(Puzzle {
        topic,
        title: string(v, "title")?,
        hook: string(v, "hook")?,
        idea: strings(v, "idea", 2..=2)?.try_into().ok()?,
        cue: string(v, "cue")?,
        viz: viz?,
        cost: question(cost, strings(cost, "o", 4..=4)?)?,
        tip: string(steer, "tip")?,
        card: v.get("card").and_then(card),
        more: v.get("more").and_then(link),
        recall: v.get("recall").and_then(|x| question(x, strings(x, "o", 3..=3)?)),
        takeaway: v.get("takeaway").and_then(|x| Some(Takeaway { say: string(x, "say")?, why: string(x, "why")?, place: string(x, "where")? })),
        kind: match kind {
            "build" => Kind::Build(lines(v, steer)?),
            "review" => Kind::Review(pull(v.get("pr")?)?, reply(v, steer)?),
            _ => Kind::Case(symptom(v.get("symptom")?)?, hands(v.get("hands")?)?, reply(v, steer)?),
        },
        race: Some(race).filter(|r| r.sizes.len() >= 2 && r.work.iter().all(|w| w.len() == r.sizes.len()))?,
    })
}

fn lines(v: &Value, steer: &Value) -> Option<Build> {
    let code: Option<Vec<_>> = list(v, "code", 5..=30)?.iter().map(|line| {
        let depth = line.index(0)?.as_u64().filter(|d| *d <= 8)? as usize;
        let what = line.index(1)?;
        Some((depth, match what.as_u64() {
            Some(slot) => Line::Slot(slot as usize),
            None => Line::Given(what.as_str()?.to_owned()),
        }))
    }).collect();
    let code = code?;
    let mut slots: Vec<_> = code.iter().filter_map(|(_, x)| if let Line::Slot(i) = x { Some(*i) } else { None }).collect();
    slots.sort_unstable();
    if slots != [0, 1, 2, 3, 4] { return None }
    let shown = steer.get("code").is_some();
    // Other options are shown in a mixed order of four.
    let options = if shown { strings(steer, "code", 2..=8)? } else { strings(steer, "o", 4..=4)? };
    Some(Build {
        task: string(v, "task")?,
        code,
        tiles: strings(v, "tiles", 8..=8)?,
        no: strings(v, "no", 3..=3)?,
        say: string(steer, "say")?,
        lines: shown,
        steer: question(steer, options)?,
    })
}

fn pull(v: &Value) -> Option<Pull> {
    let code = strings(v, "code", 1..=40)?;
    let answer = below(v, "a", code.len())?;
    if code[answer as usize].trim().is_empty() { return None }
    Some(Pull { name: string(v, "name")?, say: string(v, "say")?, ask: string(v, "q")?, why: string(v, "why")?, code, answer })
}

fn symptom(v: &Value) -> Option<Symptom> {
    let after = strings(v, "after", 1..=6)?;
    let bars = list(v, "bars", after.len()..=after.len())?;
    let length = |bar: &Value| bar.index(2)?.as_f64().filter(|x| x.is_finite() && *x >= 0.0);
    let most = length(bars.last()?).filter(|x| *x > 0.0)?;
    let bars: Option<Vec<_>> = bars.iter().zip(after).map(|(b, after)| Some(Bar {
        name: b.index(0)?.as_str()?.to_owned(),
        before: b.index(1)?.as_str()?.to_owned(),
        after,
        part: (length(b)? / most).min(1.0) as f32,
    })).collect();
    Some(Symptom { say: string(v, "say")?, bars: bars? })
}

fn hands(v: &Value) -> Option<Hands> {
    let things = strings(v, "c", 2..=8)?;
    let open = match v.get("open") {
        Some(x) if !x.is_null() => Some(x.as_u64().filter(|i| (*i as usize) < things.len())? as usize),
        _ => None,
    };
    let answer: Vec<u8> = counts(v, "a")?.into_iter().map(|i| (i < things.len() as u64 && Some(i as usize) != open).then_some(i as u8)).collect::<Option<_>>()?;
    if answer.is_empty() || !answer.is_sorted_by(|a, b| a < b) { return None }
    Some(Hands {
        row: string(v, "row"),
        names: strings(v, "names", things.len()..=things.len()).unwrap_or_default(),
        hints: strings(v, "hint", 2..=2).unwrap_or_default(),
        ask: string(v, "q")?,
        say: string(v, "say")?,
        things,
        open,
        answer,
        drop: truthy(v, "drop"),
        on: string(v, "on")?,
        off: string(v, "off")?,
        why: string(v, "why")?,
    })
}

/// Extras: a puzzle is still worth playing without them.
fn card(v: &Value) -> Option<Card> {
    Some(Card {
        say: string(v, "say")?,
        when: strings(v, "when", 1..=5)?,
        code: strings(v, "code", 1..=12)?,
        time: string(v, "time")?,
        space: string(v, "space")?,
        trap: string(v, "trap")?,
        more: v.get("more").and_then(link),
    })
}
fn link(v: &Value) -> Option<Link> {
    let (name, url) = (v.index(0)?.as_str()?, v.index(1)?.as_str()?);
    let safe = url.len() <= 500 && url.strip_prefix("https://").is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_alphanumeric()))
        && url.chars().all(|c| c.is_ascii_graphic());
    (safe && !name.trim().is_empty()).then(|| Link { name: name.to_owned(), url: url.to_owned() })
}

fn reply(v: &Value, steer: &Value) -> Option<Reply> {
    let fix = v.get("fix")?;
    let code = strings(fix, "code", 1..=40)?;
    let ok = fix.get("ok")?.as_bool()?;
    let bug = match fix.get("a") {
        Some(a) if !ok && !a.is_null() => {
            let line = below(fix, "a", code.len())?;
            if code[usize::from(line)].trim().is_empty() { return None }
            Some((line, string(fix, "now")?))
        }
        _ => None,
    };
    let parts: Option<Vec<Part>> = list(steer, "parts", 3..=3)?.iter().map(|x| {
        let options = strings(x, "o", 3..=3)?;
        Some(Part { answer: below(x, "a", options.len())?, options })
    }).collect();
    Some(Reply {
        parts: parts?.try_into().ok()?,
        why: string(steer, "why")?,
        say: string(fix, "say")?,
        code,
        ok,
        bug,
        verdict: string(fix, "why")?,
    })
}

fn question(v: &Value, options: Vec<String>) -> Option<Question> {
    Some(Question { ask: string(v, "q")?, answer: below(v, "a", options.len())?, why: string(v, "why")?, pick: truthy(v, "pick"), options })
}

fn frame(v: &Value) -> Option<Frame> {
    let cells = strings(v, "c", 1..=40)?;
    let marks: Vec<char> = string(v, "m")?.chars().collect();
    let tree = truthy(v, "tree");
    if marks.len() != cells.len() || tree && cells.len() != 7 { return None }
    Some(Frame {
        marks,
        pointers: (0..cells.len()).map(|i| v.get("p").and_then(|p| p.get(&i.to_string())).and_then(show)).collect(),
        text: string(v, "t")?,
        grid: v.get("g").and_then(Value::as_u64).filter(|g| (1..=10).contains(g)).map(|g| g as usize),
        tree,
        cells,
    })
}

fn list<'a>(v: &'a Value, key: &str, len: std::ops::RangeInclusive<usize>) -> Option<&'a [Value]> {
    v.get(key)?.as_array().filter(|l| len.contains(&l.len()))
}
fn string(v: &Value, key: &str) -> Option<String> { show(v.get(key)?) }
fn strings(v: &Value, key: &str, len: std::ops::RangeInclusive<usize>) -> Option<Vec<String>> {
    list(v, key, len)?.iter().map(show).collect()
}
fn counts(v: &Value, key: &str) -> Option<Vec<u64>> { list(v, key, 1..=8)?.iter().map(Value::as_u64).collect() }
fn below(v: &Value, key: &str, most: usize) -> Option<u8> { v.get(key)?.as_u64().filter(|n| (*n as usize) < most).map(|n| n as u8) }
fn truthy(v: &Value, key: &str) -> bool { v.get(key).is_some_and(|x| x.as_bool() == Some(true) || x.as_u64().is_some_and(|n| n > 0)) }
/// Cells hold numbers as well as text.
fn show(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned).or_else(|| v.as_f64().map(|_| v.to_string()))
}
