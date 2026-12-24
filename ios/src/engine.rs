//! Safe calls into the Blood engine. The rules live there, not here.
//! A slice crosses as a pointer and a length.

mod ffi {
    unsafe extern "C" {
        pub fn fl_mark(g: *const u8, gn: usize, a: *const u8, an: usize, o: *mut u8, on: usize) -> u32;
        pub fn fl_score(build: u32, cost: u32, steer: u32) -> u32;
        pub fn fl_streak(days: *const u32, n: usize, today: u32) -> u32;
        pub fn fl_pick(history: *const u8, n: usize, count: u32) -> u32;
        pub fn fl_shuffle(seed: u32, out: *mut u8, n: usize);
        pub fn fl_race(lesson: u32, n: u32, smart: u32) -> u64;
        pub fn blood_last_trap_code() -> i32;
    }
}

/// An engine call that traps returns zero, so every call checks the trap code on the same thread.
fn checked<T>(name: &str, value: T) -> T {
    let code = unsafe { ffi::blood_last_trap_code() };
    assert!(code == 0, "the puzzle engine stopped in {name} (trap {code})");
    value
}

/// 2 is the right slot, 1 is another slot, 0 is not used.
pub fn mark(guess: &[u8], answer: &[u8]) -> Vec<u8> {
    let mut out = vec![0; guess.len()];
    let hits = unsafe {
        ffi::fl_mark(guess.as_ptr(), guess.len(), answer.as_ptr(), answer.len(), out.as_mut_ptr(), out.len())
    };
    checked("fl_mark", hits);
    out
}

pub fn score(build: u32, cost: u32, steer: u32) -> u32 {
    checked("fl_score", unsafe { ffi::fl_score(build, cost, steer) })
}

/// `days` must be in ascending order.
pub fn streak(days: &[u32], today: u32) -> u32 {
    checked("fl_streak", unsafe { ffi::fl_streak(days.as_ptr(), days.len(), today) })
}

/// `history` holds lesson and score pairs, oldest first.
pub fn pick(history: &[[u8; 2]], count: u32) -> u32 {
    let flat = history.as_flattened();
    checked("fl_pick", unsafe { ffi::fl_pick(flat.as_ptr(), flat.len(), count) })
}

pub fn shuffle(seed: u32, n: usize) -> Vec<u8> {
    let mut out = vec![0; n];
    unsafe { ffi::fl_shuffle(seed, out.as_mut_ptr(), n) };
    checked("fl_shuffle", ());
    out
}

pub fn race(lesson: u32, n: u32, smart: bool) -> u64 {
    checked("fl_race", unsafe { ffi::fl_race(lesson, n, smart.into()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_match_the_blood_tests() {
        assert_eq!(mark(&[1, 0, 2, 7, 6], &[0, 1, 2, 3, 4]), [1, 1, 2, 0, 0]);
        assert_eq!((score(1, 1, 1), score(5, 2, 0), score(0, 0, 0)), (100, 30, 0));
        assert_eq!((streak(&[3, 7, 8, 9], 10), streak(&[], 5)), (3, 0));
        assert_eq!((pick(&[], 14), pick(&[[0, 40], [1, 80], [2, 90]], 14)), (0, 0));
        let mut tiles = shuffle(42, 8);
        tiles.sort();
        assert_eq!(tiles, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!((race(0, 1_000_000, false), race(0, 1_000_000, true)), (1_000_000, 19));
    }
}
