//! The account screen, and the two places that lead to it. The home screen never asks anyone to log in.

use super::*;
use crate::account::{Doors, Provider, Saving};
use rune::{Icon, icon};

pub fn account(s: &Game, k: &Look) -> El {
    let a = &s.account;
    let note = a.news.map(|t| note(k).key("account-news").child(k.body(t)));
    let privacy = || k.link("Privacy", Act::Site(0), k.soft).key("privacy").role("link");
    let (title, body) = if let Some(me) = &a.user {
        let who = match (me.from.as_str(), me.name.as_str()) {
            ("", "") => None,
            (from, "") => Some(format!("With {from}")),
            ("", name) => Some(format!("As {name}")),
            (from, name) => Some(format!("With {from}, as {name}")),
        };
        let saved = match (a.saving, s.log.len()) {
            (Saving::Busy, _) => "Saving your progress.".into(),
            (Saving::Failed, _) => "Your latest progress isn’t in your account yet. It will be when you’re back online.".into(),
            (Saving::Done, 0) => "Your puzzles will be saved here. Log in on any phone or computer to pick up where you left off.".into(),
            (Saving::Done, 1) => "Your puzzle is saved. Log in on any phone or computer to pick up where you left off.".into(),
            (Saving::Done, n) => format!("All {n} of your puzzles are saved. Log in on any phone or computer to pick up where you left off."),
        };
        let delete = if a.sure { "Tap again to delete it for good" } else { "Delete my account" };
        ("Your account", page(k)
            .child(k.h1("You’re logged in"))
            .children(who.map(|t| k.body(t)))
            .children(note)
            .child(k.body(saved).key("saved"))
            .child(k.outline("Log out", Act::LogOut, k.ink).key("log-out").disabled(a.busy))
            .child(col().gap(10.0).pt(18.0)
                .child(k.title("Delete your account", 20.0))
                .child(k.soft("This deletes your account and everything saved in it, for good. What’s on this phone stays here."))
                .child(k.outline(delete, Act::Remove, k.ink).key("remove").disabled(a.busy)))
            .child(privacy()))
    } else {
        let doors = match &a.doors {
            Doors::Loading => k.soft("One moment.").key("doors"),
            Doors::Failed => col().key("doors").gap(12.0).child(k.body("Logging in needs a connection.")).child(k.outline("Try again", Act::Account, k.ink).key("again")),
            Doors::Open(all) => col().key("doors").gap(10.0).children(all.iter().map(|p| door(k, *p).disabled(a.busy))),
        };
        ("Log in", page(k)
            .child(k.h1("Keep your progress"))
            .child(k.body(format!("Log in to see your history, streak and pattern cards on any phone or computer.{}", if s.log.is_empty() { "" } else { " What you’ve done on this phone comes with you." })))
            .children(note)
            .child(doors)
            .child(col().child(k.soft("You never need an account to play.")).child(privacy())))
    };
    screen(bar(k, title, None), body.pb(24.0 + k.safe[2]), None)
}

/// An invitation to log in, for the foot of the history and the library. Without accounts, or once someone has one, there's nothing.
pub fn keep_it(s: &Game, k: &Look) -> Option<El> {
    Some(col().key("keep-it").gap(10.0).pt(12.0)
        .child(k.title("Keep your progress", 24.0))
        .child(k.soft("Your history and pattern cards are saved on this phone. Log in to see them on your other devices too."))
        .child(log_in(s, k)?))
}
pub fn log_in(s: &Game, k: &Look) -> Option<El> {
    let a = &s.account;
    (a.ready() && a.known && a.user.is_none() && s.owner.is_none()).then(|| k.outline("Log in", Act::Account, k.ink).key("log-in"))
}

/// Where the scores are kept, with a way to the account for people who have one.
pub fn where_saved(s: &Game, k: &Look) -> El {
    let small = |t: &str| k.words(t, 15.0, 400.0, 1.5).color(k.soft);
    if !s.saved_ok() { return small("Your scores couldn’t be saved on this device.") }
    let a = &s.account;
    let to = |words: &str, label: &str| col().child(small(words)).child(k.link(label, Act::Account, k.ink).key("account"));
    match &a.user {
        Some(me) => to("Saved to your account.", if me.name.is_empty() { "Your account" } else { &me.name }),
        None if a.ready() && a.known && s.owner.is_some() => to("You’ve been logged out.", "Log in again"),
        None if a.ready() && s.owner.is_some() => small("Saved to your account."),
        None => small("Your scores are saved on this device only."),
    }
}

/// A button for one login, with its logo.
fn door(k: &Look, with: Provider) -> El {
    let label = format!("Continue with {}", with.name());
    let logo = el().size(20.0, 20.0).a11y_hidden().children(logo(with).iter().map(|(i, color)| {
        el().absolute(0.0, 0.0).child(icon(i, 20.0).color(color.map_or(k.ink, Color::srgb)))
    }));
    press(row(), Act::LogIn(with)).key(format!("door-{}", with.id())).label(label.clone())
        .min_h(52.0).px(16.0).py(10.0).gap(10.0).radius(14.0).center().fill(k.key).border(2.0, k.ink)
        .child(logo)
        .child(text(label).font(k.style(18.0, 700.0, 1.25)).color(k.ink).wrap().align(Align::Center).shrink())
}

/// The parts of a logo. One without a color has the color of the text.
fn logo(of: Provider) -> &'static [(Icon, Option<u32>)] {
    match of {
        Provider::Apple => APPLE,
        Provider::Google => GOOGLE,
        Provider::GitHub => GITHUB,
    }
}
const fn part(name: &'static str, view: f32, body: &'static str, color: Option<u32>) -> (Icon, Option<u32>) { (Icon { name, view, body }, color) }
const GOOGLE: &[(Icon, Option<u32>)] = &[
    part("google-red", 48.0, r#"<path fill="currentColor" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/>"#, Some(0xea4335)),
    part("google-blue", 48.0, r#"<path fill="currentColor" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/>"#, Some(0x4285f4)),
    part("google-yellow", 48.0, r#"<path fill="currentColor" d="M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z"/>"#, Some(0xfbbc05)),
    part("google-green", 48.0, r#"<path fill="currentColor" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/>"#, Some(0x34a853)),
];
const GITHUB: &[(Icon, Option<u32>)] = &[part("github", 16.0, r#"<path fill="currentColor" d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8z"/>"#, None)];
const APPLE: &[(Icon, Option<u32>)] = &[part("apple", 24.0, r#"<path fill="currentColor" d="M12.152 6.896c-.948 0-2.415-1.078-3.96-1.04-2.04.027-3.91 1.183-4.961 3.014-2.117 3.675-.546 9.103 1.519 12.09 1.013 1.454 2.208 3.09 3.792 3.039 1.52-.065 2.09-.987 3.935-.987 1.831 0 2.35.987 3.96.948 1.637-.026 2.676-1.48 3.676-2.948 1.156-1.688 1.636-3.325 1.662-3.415-.039-.013-3.182-1.221-3.22-4.857-.026-3.04 2.48-4.494 2.597-4.559-1.429-2.09-3.623-2.324-4.39-2.376-2-.156-3.675 1.09-4.61 1.09zM15.53 3.83c.843-1.012 1.4-2.427 1.245-3.83-1.207.052-2.662.805-3.532 1.818-.78.896-1.454 2.338-1.273 3.714 1.338.104 2.715-.688 3.559-1.701"/>"#, None)];
