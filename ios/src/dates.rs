//! Days are whole numbers since 1970 on the player's own calendar.

use rune::LocalTime;

/// Puzzle 1 was on December 26, 2026, in every app.
pub const FIRST: u32 = 20_813;

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December",
];
const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/// Seconds since 1970 on the clock on the wall.
fn local_now() -> i64 {
    let now = rune::time::system_now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    now + i64::from(LocalTime::at(now * 1000).offset)
}
pub fn today() -> u32 { u32::try_from(local_now().div_euclid(86_400)).unwrap_or(0) }
/// Whole minutes until the next puzzle, rounded up.
pub fn minutes_left() -> i64 { (86_400 - local_now().rem_euclid(86_400) + 59) / 60 }

/// The puzzle's number.
pub fn no(day: u32) -> i64 { i64::from(day) - i64::from(FIRST) + 1 }

/// Year, month from 1 and day from 1.
pub fn parts(day: u32) -> (u32, u32, u32) {
    // Counts in 400-year cycles that start on March 1, so a leap day comes last.
    let z = day + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + u32::from(month <= 2), month, doy - (153 * mp + 2) / 5 + 1)
}

/// The day a month starts on. Months count from year 0.
pub fn month_start(month: u32) -> u32 {
    let (y, m) = (month / 12, month % 12 + 1);
    let y = if m <= 2 { y - 1 } else { y };
    let (era, yoe) = (y / 400, y % 400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
pub fn month_of(day: u32) -> u32 { let (y, m, _) = parts(day); y * 12 + m - 1 }

/// 0 is Sunday.
pub fn weekday(day: u32) -> usize { ((day + 4) % 7) as usize }
pub fn initial(day: u32) -> &'static str { &WEEKDAYS[weekday(day)][..1] }
pub fn iso(day: u32) -> String { let (y, m, d) = parts(day); format!("{y:04}-{m:02}-{d:02}") }
pub fn month_and_day(day: u32) -> String { let (_, m, d) = parts(day); format!("{} {d}", MONTHS[m as usize - 1]) }
pub fn month_name(month: u32) -> String { format!("{} {}", MONTHS[(month % 12) as usize], month / 12) }
pub fn long(day: u32) -> String { format!("{}, {}", WEEKDAYS[weekday(day)], month_and_day(day)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_match_the_calendar() {
        assert_eq!((iso(FIRST), no(FIRST), long(FIRST)), ("2026-12-26".into(), 1, "Saturday, December 26".into()));
        assert_eq!((iso(FIRST + 6), iso(0), iso(11_016)), ("2027-01-01".into(), "1970-01-01".into(), "2000-02-29".into()));
        for day in 0..60_000 {
            let start = month_start(month_of(day));
            assert_eq!(start + parts(day).2 - 1, day);
        }
        assert_eq!((month_name(month_of(FIRST)), initial(FIRST)), ("December 2026".into(), "S"));
        assert!((1..=1440).contains(&minutes_left()));
    }
}
