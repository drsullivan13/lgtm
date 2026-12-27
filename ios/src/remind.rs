//! The optional morning reminder. The phone keeps the next two weeks of them, and each visit writes them again, so
//! someone who has played isn't reminded, and someone who has left stops hearing from the app.

use crate::dates;
use rune::rune_json::Value;
use std::ffi::{CString, c_char, c_int, c_void};

/// Eight in the morning, in minutes after midnight.
pub const USUAL: u32 = 480;
pub const STEP: u32 = 30;
/// How many days are planned ahead.
pub const DAYS: u32 = 14;

/// One reminder.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bell {
    pub day: u32,
    /// Minutes after midnight.
    pub at: u32,
    pub body: String,
}

/// What the player chose.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Choice {
    /// They haven't said, so the app may offer it.
    #[default]
    Unasked,
    Off,
    /// Minutes after midnight.
    At(u32),
}

impl Choice {
    pub fn read(saved: &str) -> Choice {
        match saved.parse() {
            Ok(at) if at < 1440 => Choice::At(at),
            _ if saved == "off" => Choice::Off,
            _ => Choice::Unasked,
        }
    }
    pub fn write(self) -> String {
        match self { Choice::Unasked => String::new(), Choice::Off => "off".into(), Choice::At(at) => at.to_string() }
    }
}

/// `8:00 AM`
pub fn clock(at: u32) -> String {
    let (h, m) = (at / 60, at % 60);
    format!("{}:{m:02} {}", (h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" })
}

fn json(bells: &[Bell]) -> String {
    Value::Array(bells.iter().map(|b| {
        let (y, m, d) = dates::parts(b.day);
        let on = [y, m, d, b.at / 60, b.at % 60].map(|n| Value::from(u64::from(n))).to_vec();
        Value::Object([("on".into(), Value::Array(on)), ("title".into(), Value::from("Today’s puzzle is ready")), ("body".into(), Value::from(b.body.as_str()))].into_iter().collect())
    }).collect()).to_string()
}

/// What the phone says about reminders. `remind.m` has the same list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Says {
    Refused,
    Allowed,
    /// It's asking them right now.
    Waiting,
    /// It hasn't asked, though they turned the reminder on. Perhaps the save came from another phone, or the app was
    /// closed while the phone was asking.
    Unasked,
}

type Done = Box<dyn FnOnce(Says) + Send>;

unsafe extern "C" {
    fn lgtm_remind(json: *const c_char, ask: c_int, context: *mut c_void, done: extern "C" fn(*mut c_void, c_int));
    fn lgtm_settings();
}

/// Replaces the planned reminders. `done` hears what the phone says, once, on another thread.
pub fn plan(bells: &[Bell], ask: bool, done: impl FnOnce(Says) + Send + 'static) {
    let json = CString::new(json(bells)).expect("JSON has no zero bytes");
    let done: Box<Done> = Box::new(Box::new(done));
    // SAFETY: `remind.m` copies the text before it returns, and gives the box back to `answered` exactly once.
    unsafe { lgtm_remind(json.as_ptr(), ask.into(), Box::into_raw(done).cast(), answered) }
}
extern "C" fn answered(context: *mut c_void, says: c_int) {
    // SAFETY: this is the box from `plan`.
    let done = unsafe { Box::from_raw(context.cast::<Done>()) };
    done(match says { 1 => Says::Allowed, 2 => Says::Waiting, 3 => Says::Unasked, _ => Says::Refused });
}

/// Opens this app's page in the phone's Settings.
pub fn phone_settings() {
    // SAFETY: it takes nothing, and moves to the main thread by itself.
    unsafe { lgtm_settings() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_choices_and_what_the_phone_gets() {
        assert_eq!([0, 480, 719, 720, 1410].map(clock), ["12:00 AM", "8:00 AM", "11:59 AM", "12:00 PM", "11:30 PM"]);
        for c in [Choice::Unasked, Choice::Off, Choice::At(0), Choice::At(1410)] { assert_eq!(Choice::read(&c.write()), c) }
        assert_eq!([Choice::read("1440"), Choice::read("?")], [Choice::Unasked; 2]);
        let text = json(&[Bell { day: dates::FIRST + 6, at: 450, body: "A \"quoted\" title.".into() }]);
        let back = rune::rune_json::parse_owned(&text).unwrap();
        assert_eq!(back.to_string(), text);
        assert!(text.contains("[2027,1,1,7,30]"), "{text}");
        assert!(text.contains(r#"A \"quoted\" title."#), "{text}");
    }
}
