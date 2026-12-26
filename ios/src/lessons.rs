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
    pub puzzle: Arc<Puzzle>,
}

pub fn all() -> &'static Library {
    static ALL: OnceLock<Library> = OnceLock::new();
    ALL.get_or_init(|| {
        let json = parse_owned(include_str!("lessons.json")).expect("lessons.json is valid JSON");
        let list = |key: &str| json.get(key).and_then(Value::as_array).expect("lessons.json has units and lessons");
        let units: Vec<String> = list("units").iter().filter_map(|u| u.as_str().map(str::to_owned)).collect();
        let lessons = list("lessons").iter().enumerate().map(|(id, v)| {
            let unit = v.get("unit").and_then(Value::as_u64).expect("a lesson has a unit") as usize;
            let work = |n| (engine::race(id as u32, n, false), engine::race(id as u32, n, true));
            let puzzle = puzzle::lesson(v, &units[unit], work).unwrap_or_else(|| panic!("lesson {id} is incomplete"));
            Lesson { unit, system: v.get("system").is_some(), puzzle: Arc::new(puzzle) }
        }).collect();
        Library { units, lessons }
    })
}
