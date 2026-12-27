//! The library. `lessons.json` is made from `app/lessons.js` by `tools/export_lessons.mjs`.

use crate::engine;
use crate::puzzle::{self, Puzzle};
use rune::rune_json::{Value, parse_owned};
use std::sync::{Arc, OnceLock};

pub struct Library {
    pub units: Vec<String>,
    pub lessons: Vec<Lesson>,
}

pub struct Lesson {
    pub unit: usize,
    pub system: bool,
    pub title: String,
    id: u32,
    topic: String,
    json: Value,
    puzzle: OnceLock<Arc<Puzzle>>,
}

impl Lesson {
    /// The first use runs the lesson's race, which can take a tenth of a second, so the home screen uses only the title.
    pub fn puzzle(&self) -> &Arc<Puzzle> {
        self.puzzle.get_or_init(|| {
            let work = |n| (engine::race(self.id, n, false), engine::race(self.id, n, true));
            Arc::new(puzzle::lesson(&self.json, &self.topic, work).unwrap_or_else(|| panic!("lesson {} is incomplete", self.id)))
        })
    }
}

pub fn all() -> &'static Library {
    static ALL: OnceLock<Library> = OnceLock::new();
    ALL.get_or_init(|| {
        let json = parse_owned(include_str!("lessons.json")).expect("lessons.json is valid JSON");
        let list = |key: &str| json.get(key).and_then(Value::as_array).expect("lessons.json has units and lessons");
        let units: Vec<String> = list("units").iter().filter_map(|u| u.as_str().map(str::to_owned)).collect();
        let lessons = list("lessons").iter().enumerate().map(|(id, v)| {
            let unit = v.get("unit").and_then(Value::as_u64).expect("a lesson has a unit") as usize;
            let title = v.get("title").and_then(Value::as_str).expect("a lesson has a title").to_owned();
            Lesson { unit, system: v.get("system").is_some(), title, id: id as u32, topic: units[unit].clone(), json: v.clone(), puzzle: OnceLock::new() }
        }).collect();
        Library { units, lessons }
    })
}
