//! Puzzles that were downloaded, by day, one file each. A played puzzle stays, so the history can show it.

use crate::dates;
use crate::lessons;
use crate::puzzle::{self, Bad, Puzzle};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// What a download came back with.
#[derive(Clone, Debug)]
pub enum Answer {
    File(String),
    /// There's no puzzle for that day.
    Missing,
    Failed,
}

#[derive(Default)]
pub struct Shelf {
    /// Nothing is written without a folder.
    dir: Option<PathBuf>,
    held: HashMap<u32, Arc<Puzzle>>,
}

impl Shelf {
    /// Reads the puzzles for these days. One that can't be read is downloaded again.
    pub fn open(dir: Option<PathBuf>, days: impl IntoIterator<Item = u32>) -> Shelf {
        let mut shelf = Shelf { dir, held: HashMap::new() };
        for day in days {
            let Some(text) = shelf.file(day).and_then(|f| std::fs::read_to_string(f).ok()) else { continue };
            let spare = text.strip_prefix("lesson ").and_then(|id| id.trim().parse::<usize>().ok());
            let found = match spare {
                Some(id) => lessons::all().lessons.get(id).map(|l| l.puzzle().clone()),
                None => puzzle::read(&text).ok().map(Arc::new),
            };
            if let Some(p) = found { shelf.held.insert(day, p); }
        }
        shelf
    }
    pub fn get(&self, day: u32) -> Option<&Arc<Puzzle>> { self.held.get(&day) }

    /// The card for a pattern, from any puzzle that has one.
    pub fn card(&self, topic: &str) -> Option<&Arc<Puzzle>> { self.held.values().find(|p| p.topic == topic && p.card.is_some()) }

    /// Whether this puzzle came before takeaways, cards or recall questions, which the website has by now.
    pub fn lacks(&self, day: u32) -> bool {
        // A lesson from the library that filled in for a day never gets one.
        self.get(day).is_some_and(|p| p.takeaway.is_none() && !lessons::all().lessons.iter().any(|l| Arc::ptr_eq(l.puzzle(), p)))
    }

    pub fn put(&mut self, day: u32, text: &str) -> Result<(), Bad> {
        let puzzle = puzzle::read(text)?;
        if self.get(day).is_none_or(|p| **p != puzzle) { self.keep(day, Arc::new(puzzle), text) }
        Ok(())
    }
    /// Adds a takeaway, a pattern card and a recall question to a puzzle from before they existed.
    pub fn top_up(&mut self, day: u32, text: &str) {
        let Some(old) = self.file(day).and_then(|f| std::fs::read_to_string(f).ok()) else { return };
        let Some(text) = puzzle::topped_up(&old, text) else { return };
        if let Ok(puzzle) = puzzle::read(&text) { self.keep(day, Arc::new(puzzle), &text) }
    }
    /// If a day was missed, everyone gets the same lesson from the library.
    pub fn put_spare(&mut self, day: u32) {
        let all = &lessons::all().lessons;
        let id = dates::no(day).rem_euclid(all.len() as i64) as usize;
        self.keep(day, all[id].puzzle().clone(), &format!("lesson {id}"));
    }

    fn keep(&mut self, day: u32, puzzle: Arc<Puzzle>, text: &str) {
        self.held.insert(day, puzzle);
        // If it can't be written, it's there until the app closes, then downloads again.
        let Some(file) = self.file(day) else { return };
        let part = file.with_extension("part");
        let _ = std::fs::create_dir_all(file.parent().expect("the file is in a folder"));
        if std::fs::write(&part, text).is_ok() { let _ = std::fs::rename(&part, &file); }
    }
    fn file(&self, day: u32) -> Option<PathBuf> { Some(self.dir.as_ref()?.join(format!("{}.json", dates::iso(day)))) }
}
