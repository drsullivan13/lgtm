//! Motion that runs on a clock: turning lines over, the race, the chart recovering and the score counting up.
//! The view draws whatever moment `at` says. With Reduce Motion on, nothing here runs.

use crate::game::Game;
use rune::{Haptic, HapticOutcome, ImpactStrength, Tx};

#[derive(Clone, Debug, PartialEq)]
pub enum Show {
    /// The lines of a try turn over one at a time.
    Flip { guess: [u8; 5], marks: Vec<u8>, fresh: Vec<usize> },
    /// Both sides work at the same speed, so the one with less to do stops first.
    Race,
    Recover,
    Count,
    /// The stamp lands and stays a moment. All looks fine.
    Stamp,
}

const FOLD: f64 = 0.11;
const TURN: f64 = 0.24;
const RACE: f64 = 2.4;
const BAR: f64 = 1.1;
const COUNT: f64 = 0.9;
const STAMP: f64 = 1.0;

#[derive(Default)]
pub struct Motion {
    show: Option<Show>,
    start: Option<f64>,
    at: f64,
    /// Lines turned over so far, for the haptics.
    turned: usize,
    /// Waits for its part of the screen to come into view.
    due: Option<Show>,
    /// A high score just finished counting.
    pub glow: bool,
}

/// A curve that starts and ends slowly.
fn ease(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); x * x * x * (x * (x * 6.0 - 15.0) + 10.0) }

impl Motion {
    pub fn stop(&mut self) { *self = Motion::default() }
    fn play(&mut self, show: Show) { *self = Motion { show: Some(show), ..Motion::default() } }
    fn playing(&self, show: &Show) -> Option<f64> { (self.show.as_ref() == Some(show)).then_some(self.at) }

    /// Taps wait while the lines turn over, or while the stamp is down.
    pub fn busy(&self) -> bool { matches!(self.show, Some(Show::Flip { .. } | Show::Stamp)) }
    pub fn stamping(&self) -> bool { self.show == Some(Show::Stamp) }
    /// For the lines turning over: the try, and for each slot the mark it shows by now and its angle.
    pub fn flip(&self) -> Option<([u8; 5], [(Option<u8>, f32); 5])> {
        let Some(Show::Flip { guess, marks, fresh }) = &self.show else { return None };
        let mut slots = [(None, 0.0); 5];
        for (n, slot) in fresh.iter().enumerate() {
            let t = self.at - n as f64 * TURN;
            let quarter = std::f64::consts::FRAC_PI_2;
            slots[*slot] = if t < FOLD { (None, (t.max(0.0) / FOLD * quarter) as f32) }
                else { (Some(marks[*slot]), -((1.0 - (t - FOLD) / 0.13).clamp(0.0, 1.0) * quarter) as f32) };
        }
        Some((*guess, slots))
    }
    /// How far the race has run, from 0 to 1.
    pub fn race(&self) -> f64 { self.playing(&Show::Race).map_or(1.0, |t| (t / RACE).min(1.0)) }
    /// How far one bar of the chart has recovered, and how much its old and new numbers show. All from 0 to 1.
    pub fn recover(&self, bar: usize) -> (f32, f32, f32) {
        if self.due == Some(Show::Recover) { return (0.0, 1.0, 0.0) }
        let Some(t) = self.playing(&Show::Recover) else { return (1.0, 0.0, 1.0) };
        (ease((t - bar as f64 * 0.15) / BAR) as f32, (1.0 - t / 0.3).clamp(0.0, 1.0) as f32, ((t - 0.7) / 0.5).clamp(0.0, 1.0) as f32)
    }
    /// The chart has started to recover.
    pub fn better(&self) -> bool { self.due != Some(Show::Recover) }
    pub fn count(&self, score: u32) -> u32 {
        self.playing(&Show::Count).map_or(score, |t| (f64::from(score) * (1.0 - (1.0 - (t / COUNT).min(1.0)).powi(3))).round() as u32)
    }
}

fn good(tx: &mut Tx) { tx.haptic(Haptic::Notify(HapticOutcome::Success)) }

impl Game {
    /// Starts now, or goes straight to the end with Reduce Motion on.
    pub fn play_motion(&mut self, show: Show, tx: &mut Tx) {
        if self.calm.get() {
            self.motion.stop();
            if show == Show::Recover { good(tx) }
            return;
        }
        self.motion.play(show);
        tx.request_poll();
    }
    /// Starts once `seen` says so.
    pub fn play_when_seen(&mut self, show: Show) { self.motion.due = Some(show) }
    pub fn seen(&mut self, show: Show, tx: &mut Tx) {
        if self.motion.due.as_ref() == Some(&show) { self.play_motion(show, tx) }
    }

    /// Moves the clock on. Returns whether the screen changed, and what has just finished.
    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> (bool, Option<Show>) {
        let m = &mut self.motion;
        let Some(show) = &m.show else { return (false, None) };
        m.at = now - *m.start.get_or_insert(now);
        let length = match show {
            Show::Flip { marks, fresh, .. } => {
                while let Some(slot) = fresh.get(m.turned).filter(|_| m.at >= m.turned as f64 * TURN + FOLD) {
                    m.turned += 1;
                    tx.haptic(if marks[*slot] == 2 { Haptic::Impact(ImpactStrength::Light) } else { Haptic::Selection });
                }
                fresh.len() as f64 * TURN + 0.42
            }
            Show::Race => RACE,
            Show::Recover => BAR + 0.3,
            Show::Count => COUNT,
            Show::Stamp => STAMP,
        };
        if *show == Show::Recover && m.turned == 0 { m.turned = 1; good(tx) }
        if m.at < length {
            tx.wake_at(now);
            return (true, None);
        }
        let done = m.show.take();
        match done {
            Some(Show::Race) => tx.haptic(Haptic::Impact(ImpactStrength::Light)),
            Some(Show::Count) if self.cur.as_ref().is_some_and(|c| c.score() >= 80 && !c.shipped_bug()) => { self.motion.glow = true; good(tx) }
            _ => {}
        }
        (true, done)
    }
}
