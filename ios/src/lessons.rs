//! The curriculum. `lessons.json` is made from `app/lessons.js` by `tools/export_lessons.mjs`.

use rune::rune_json::{Value, parse_owned};
use std::sync::OnceLock;

pub struct Curriculum {
    pub units: Vec<String>,
    pub lessons: Vec<Lesson>,
}

pub struct Lesson {
    pub unit: usize,
    pub title: String,
    pub hook: String,
    pub idea: [String; 2],
    pub cue: String,
    pub viz: Vec<Frame>,
    pub task: String,
    pub code: Vec<(usize, Line)>,
    /// The first five are the answer in order. The last three are traps.
    pub tiles: Vec<String>,
    pub no: Vec<String>,
    pub cost: Question,
    pub race: Race,
    pub steer: Steer,
    pub system: bool,
}

pub enum Line {
    Given(String),
    Slot(usize),
}

pub struct Frame {
    pub cells: Vec<String>,
    pub marks: Vec<char>,
    pub pointers: Vec<Option<String>>,
    pub text: String,
    /// Cells per row, when the picture is a grid.
    pub grid: Option<usize>,
    pub tree: bool,
}

pub struct Question {
    pub ask: String,
    pub options: Vec<String>,
    pub answer: u8,
    pub why: String,
}

pub struct Race {
    pub sizes: Vec<u32>,
    pub of: String,
    pub unit: String,
    pub slow: String,
    pub fast: String,
}

pub struct Steer {
    pub say: String,
    pub code: Option<Vec<String>>,
    pub question: Question,
    pub tip: String,
}

pub fn all() -> &'static Curriculum {
    static ALL: OnceLock<Curriculum> = OnceLock::new();
    ALL.get_or_init(|| {
        let json = parse_owned(include_str!("lessons.json")).expect("lessons.json is valid JSON");
        Curriculum { units: strings(&json, "units"), lessons: list(&json, "lessons").iter().map(lesson).collect() }
    })
}

fn lesson(v: &Value) -> Lesson {
    let (cost, race, steer) = (field(v, "cost"), field(v, "race"), field(v, "steer"));
    let code = steer.get("code").map(|_| strings(steer, "code"));
    let options = code.clone().unwrap_or_else(|| strings(steer, "o"));
    Lesson {
        unit: number(v, "unit"),
        title: string(v, "title"),
        hook: string(v, "hook"),
        idea: strings(v, "idea").try_into().expect("two ideas"),
        cue: string(v, "cue"),
        viz: list(v, "viz").iter().map(frame).collect(),
        task: string(v, "task"),
        code: list(v, "code")
            .iter()
            .map(|line| {
                let depth = line.index(0).and_then(Value::as_u64).expect("line depth") as usize;
                let what = line.index(1).expect("line content");
                (depth, what.as_u64().map_or_else(|| Line::Given(show(what)), |slot| Line::Slot(slot as usize)))
            })
            .collect(),
        tiles: strings(v, "tiles"),
        no: strings(v, "no"),
        cost: Question { ask: string(cost, "q"), options: strings(cost, "o"), answer: number(cost, "a") as u8, why: string(cost, "why") },
        race: Race {
            sizes: list(race, "n").iter().map(|n| n.as_u64().expect("race size") as u32).collect(),
            of: string(race, "of"),
            unit: string(race, "unit"),
            slow: string(race, "slow"),
            fast: string(race, "fast"),
        },
        steer: Steer {
            say: string(steer, "say"),
            question: Question { ask: string(steer, "q"), options, answer: number(steer, "a") as u8, why: string(steer, "why") },
            code,
            tip: string(steer, "tip"),
        },
        system: v.get("system").is_some(),
    }
}

fn frame(v: &Value) -> Frame {
    let cells = strings(v, "c");
    Frame {
        marks: string(v, "m").chars().collect(),
        pointers: (0..cells.len()).map(|i| v.get("p").and_then(|p| p.get(&i.to_string())).map(show)).collect(),
        text: string(v, "t"),
        grid: v.get("g").and_then(Value::as_u64).map(|g| g as usize),
        tree: v.get("tree").is_some(),
        cells,
    }
}

fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or_else(|| panic!("lessons.json has no {key}"))
}
fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    field(v, key).as_array().unwrap_or_else(|| panic!("{key} is a list"))
}
fn number(v: &Value, key: &str) -> usize {
    field(v, key).as_u64().unwrap_or_else(|| panic!("{key} is a number")) as usize
}
fn string(v: &Value, key: &str) -> String {
    show(field(v, key))
}
fn strings(v: &Value, key: &str) -> Vec<String> {
    list(v, key).iter().map(show).collect()
}
/// Cells hold numbers as well as text.
fn show(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_is_complete() {
        let all = all();
        assert_eq!((all.units.len(), all.lessons.len()), (7, 14));
        for l in &all.lessons {
            assert!(l.unit < 7 && l.tiles.len() == 8 && l.no.len() == 3 && l.race.sizes.len() == 4, "{}", l.title);
            let mut slots: Vec<_> = l.code.iter().filter_map(|(_, x)| if let Line::Slot(i) = x { Some(*i) } else { None }).collect();
            slots.sort();
            assert_eq!(slots, [0, 1, 2, 3, 4], "{}", l.title);
            assert!((l.cost.answer as usize) < l.cost.options.len() && (l.steer.question.answer as usize) < l.steer.question.options.len());
            assert!(l.steer.code.is_some() || l.steer.question.options.len() == 4);
            for f in &l.viz { assert_eq!(f.cells.len(), f.marks.len(), "{}", l.title); }
        }
    }
}
