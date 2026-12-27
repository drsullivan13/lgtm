//! The reminder, help and privacy, and the credits.

use super::*;
use crate::remind::{self, Choice};

const LICENSES: &str = include_str!("../licenses.txt");

/// The name of each thing the app is built with, and its license.
pub fn credits() -> impl Iterator<Item = (&'static str, &'static str)> {
    LICENSES.split("\n=== ").skip(1).filter_map(|x| x.split_once(" ===\n"))
}

pub fn settings(s: &Game, k: &Look) -> El {
    let away = |label: &'static str, page: usize| k.link(label, Act::Site(page), k.ink).key(format!("site-{page}")).role("link");
    let body = page(k)
        .child(reminder(s, k))
        .child(col().child(k.title("Your progress", 24.0)).child(account::where_saved(s, k).mt(4.0)).children(account::log_in(s, k).map(|e| e.mt(10.0))))
        .child(col().child(k.title("Help and privacy", 24.0))
            .child(away("Privacy policy", 0)).child(away("Support", 1)))
        .child(col().child(k.title("About", 24.0))
            .child(k.soft(format!("{APP_NAME} {}. Made with open source software.", env!("CARGO_PKG_VERSION"))).mt(4.0).mb(4.0))
            .child(k.link("Open source credits", Act::Credits, k.ink).key("credits")))
        .pb(24.0 + k.safe[2]);
    screen(bar(k, "Settings", None), body, None)
}

fn reminder(s: &Game, k: &Look) -> El {
    let head = note(k).key("reminder").child(k.title("Morning reminder", 20.0));
    let Choice::At(at) = s.reminder else {
        return head.child(k.body("One notification a day, and only if you haven’t played yet."))
            .child(k.button("Turn it on", Act::Remind(true), k.ink, k.bg).key("remind-on").mt(8.0));
    };
    let head = if s.refused {
        head.child(k.body(format!("Notifications are off for {APP_NAME} on this phone, so it can’t remind you.")))
            .child(k.button("Open Settings", Act::PhoneSettings, k.ink, k.bg).key("phone-settings").mt(8.0))
    } else {
        let step = |label: &'static str, key: &'static str, by: i32| {
            let on = s.can_shift(by);
            k.outline(label, Act::Shift(by), k.ink).key(key).disabled(!on).opacity(if on { 1.0 } else { 0.3 }).grow(1.0).flex_basis(0.0)
        };
        head.child(k.body("Every day at"))
            .child(k.words(remind::clock(at), 40.0, 800.0, 1.1).key("remind-at"))
            .child(row().gap(10.0).mt(8.0).child(step("Earlier", "sooner", -1)).child(step("Later", "later", 1)))
    };
    head.child(k.link("Turn it off", Act::Remind(false), k.ink).key("remind-off"))
}

/// Offered after today's puzzle until they answer it once.
pub fn offer(s: &Game, k: &Look) -> Option<El> {
    match s.reminder {
        Choice::Unasked => Some(note(k).key("offer").child(k.title("Want a nudge tomorrow?", 20.0))
            .child(k.body(format!("{APP_NAME} can remind you at {}, only on days you haven’t played.", remind::clock(remind::USUAL))))
            .child(row().gap(10.0).mt(8.0)
                .child(k.button("Remind me", Act::Remind(true), k.ink, k.bg).key("remind-on").grow(1.0).flex_basis(0.0))
                .child(k.outline("No thanks", Act::Remind(false), k.ink).key("remind-off").grow(1.0).flex_basis(0.0)))),
        Choice::At(at) if s.just_reminded => Some(note(k).key("offer").child(k.title(if s.refused { "No reminder yet" } else { "See you tomorrow" }, 20.0)).child(k.body(if s.refused {
            format!("Notifications are off for {APP_NAME} on this phone.")
        } else { format!("Your reminder is set for {}.", remind::clock(at)) })).child(k.link("Change it", Act::Settings, k.ink).key("change"))),
        _ => None,
    }
}

pub fn credit_list(s: &Game, k: &Look) -> El {
    let list = credits().enumerate().map(|(i, (name, words))| {
        let open = s.credit == Some(i);
        col().border_sides([1.0, 0.0, 0.0, 0.0], k.line).child(opener(k, name, open, Act::Credit(i), k.ink).key(format!("credit-{i}")))
            .children(open.then(|| col().gap(10.0).pb(16.0).children(paragraphs(words).into_iter().map(|p| k.words(p, 14.0, 400.0, 1.45).color(k.soft)))))
    });
    let body = page(k).child(k.body("Thank you to everyone who made these.")).child(col().children(list)).pb(24.0 + k.safe[2]);
    screen(bar(k, "Open source credits", None), body, None)
}

/// The licenses come with short lines. Joined up, they fit any width.
fn paragraphs(t: &str) -> Vec<String> {
    t.split("\n\n").map(|p| p.split_whitespace().filter(|w| *w != "//").collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).collect()
}
