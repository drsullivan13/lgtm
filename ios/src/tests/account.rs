//! Logging in and saving, with a small stand-in for the server that follows the same rules as `supabase/migrations`.

use super::*;
use crate::account::{Account, Apple, Clerk, Doors, Job, Provider, Request, Saving, Sheet, unique};
use rune::credentials::Credentials;
use rune::rune_json::{Value, parse_owned};
use std::collections::{BTreeMap, VecDeque};

/// What one person has in their account, by the server's columns.
#[derive(Default)]
struct Rows { results: BTreeMap<u64, Value>, runs: Vec<Value>, recalls: BTreeMap<u64, Value> }

/// The server, Google, GitHub and Apple, which every phone in a test shares.
struct World {
    online: bool,
    /// Who logs in next.
    who: &'static str,
    /// The sheet is closed instead.
    cancel: bool,
    /// Logins that still work, by refresh token.
    logins: BTreeMap<String, &'static str>,
    accounts: BTreeMap<&'static str, Rows>,
    /// What the login page was given, to check the secret against.
    hash: String,
    lasts: u64,
    count: u32,
    revoked: u32,
    apple_works: bool,
    google: bool,
    /// Whether the phone finds out where GitHub's page is.
    leads: bool,
    calls: Vec<String>,
}

type Shared = Rc<RefCell<World>>;
struct Wires(Shared);

fn whole(v: &Value, key: &str) -> u64 { v.get(key).and_then(Value::as_u64).unwrap() }
fn text<'a>(v: &'a Value, key: &str) -> &'a str { v.get(key).and_then(Value::as_str).unwrap() }
fn web64(bytes: &[u8]) -> String {
    let bits: String = bytes.iter().map(|b| format!("{b:08b}")).collect();
    let letters: Vec<char> = ('A'..='Z').chain('a'..='z').chain('0'..='9').chain(['-', '_']).collect();
    bits.as_bytes().chunks(6).map(|c| letters[usize::from_str_radix(&format!("{:0<6}", std::str::from_utf8(c).unwrap()), 2).unwrap()]).collect()
}

impl World {
    fn new() -> Shared {
        Rc::new(RefCell::new(World { online: true, who: "ada", cancel: false, logins: BTreeMap::new(), accounts: BTreeMap::new(), hash: String::new(), lasts: 3600, count: 0, revoked: 0, apple_works: true, google: false, leads: true, calls: vec![] }))
    }
    fn login(&mut self, who: &'static str, from: &str) -> (u16, String) {
        self.count += 1;
        let again = format!("again-{}", self.count);
        self.logins.insert(again.clone(), who);
        self.accounts.entry(who).or_default();
        (200, format!(r#"{{"access_token":"token-{who}","refresh_token":"{again}","expires_in":{},"user":{{"id":"id-{who}","email":"{who}@example.com","app_metadata":{{"provider":"{from}","providers":["{from}"]}},"user_metadata":{{"user_name":"{who}"}}}}}}"#, self.lasts))
    }
    fn answer(&mut self, r: &Request) -> (u16, String) {
        if r.url == "https://oauth2.googleapis.com/token" {
            let form = r.body.as_deref().unwrap();
            let secret = form.split_once("&code_verifier=").unwrap().1;
            assert_eq!(form, format!("grant_type=authorization_code&client_id=7-lgtm.apps.googleusercontent.com&redirect_uri=com.googleusercontent.apps.7-lgtm%3A%2Foauth2redirect&code=g%2F1&code_verifier={secret}"));
            assert_eq!(web64(&rune_sha::sha256(secret.as_bytes())), self.hash);
            assert!(r.headers.iter().all(|h| h.0 == "content-type"), "Google gets nothing of the server's");
            self.hash = rune_sha::hex_lower(&rune_sha::sha256(secret.as_bytes()));
            return (200, r#"{"id_token":"from-google","access_token":"with-it"}"#.into());
        }
        let path = r.url.strip_prefix("https://server.test").expect("only the server is called");
        self.calls.push(format!("{} {}", r.method, path.split('?').next().unwrap()));
        let header = |name| r.headers.iter().find(|h| h.0 == name).map(|h| h.1.as_str());
        assert_eq!(header("apikey"), Some("public"));
        let body = r.body.as_ref().map(|b| parse_owned(b).unwrap());
        let hashed = |key| rune_sha::sha256(text(body.as_ref().unwrap(), key).as_bytes());
        match path {
            "/auth/v1/settings" => return (200, format!(r#"{{"external":{{"apple":true,"google":{},"github":true,"email":false}}}}"#, self.google)),
            "/auth/v1/token?grant_type=pkce" => {
                if web64(&hashed("code_verifier")) != self.hash || text(body.as_ref().unwrap(), "auth_code") != "c/1" { return (400, "{}".into()) }
                return self.login(self.who, "github");
            }
            "/auth/v1/token?grant_type=id_token" => {
                if rune_sha::hex_lower(&hashed("nonce")) != self.hash { return (400, "{}".into()) }
                let from = text(body.as_ref().unwrap(), "provider").to_owned();
                if from == "google" { assert_eq!((text(body.as_ref().unwrap(), "id_token"), text(body.as_ref().unwrap(), "access_token")), ("from-google", "with-it")) }
                return self.login(self.who, &from);
            }
            "/auth/v1/token?grant_type=refresh_token" => {
                let who = self.logins.remove(text(body.as_ref().unwrap(), "refresh_token"));
                return who.map_or((400, "{}".into()), |who| self.login(who, "github"));
            }
            _ => {}
        }
        let Some(me) = header("authorization").and_then(|t| t.strip_prefix("Bearer token-")) else { return (401, "{}".into()) };
        let Some(mine) = self.accounts.get_mut(me) else { return (401, "{}".into()) };
        let list = |rows: Vec<&Value>| (200, Value::Array(rows.into_iter().cloned().collect()).to_string());
        let new = body.as_ref().and_then(Value::as_array).unwrap_or_default();
        match (r.method, path.split('?').next().unwrap()) {
            ("GET", "/rest/v1/results") => list(mine.results.values().collect()),
            ("GET", "/rest/v1/runs") => list(mine.runs.iter().collect()),
            ("GET", "/rest/v1/recalls") => list(mine.recalls.values().collect()),
            ("POST", "/rest/v1/results") => {
                if new.iter().any(|x| whole(x, "day") > u64::from(clock()) + 1 || whole(x, "day") < 20800) { return (403, "{}".into()) }
                for x in new { mine.results.entry(whole(x, "day")).or_insert(x.clone()); }
                (201, String::new())
            }
            ("POST", "/rest/v1/runs") => { mine.runs.extend(new.iter().cloned()); (201, String::new()) }
            ("POST", "/rest/v1/recalls") => { for x in new { mine.recalls.insert(whole(x, "day"), x.clone()); } (201, String::new()) }
            ("POST", "/auth/v1/logout") => (204, String::new()),
            ("POST", "/functions/v1/revoke-apple") => { assert_eq!(text(body.as_ref().unwrap(), "code"), "one-time"); self.revoked += 1; (200, "{}".into()) }
            ("POST", "/rest/v1/rpc/delete_account") => { self.accounts.remove(me); (204, String::new()) }
            other => panic!("nothing should ask for {other:?}"),
        }
    }
}

impl crate::account::Phone for Wires {
    fn call(&self, r: &Request) -> Option<(u16, String)> {
        let mut w = self.0.borrow_mut();
        w.online.then(|| w.answer(r))
    }
    fn lead(&self, url: &str) -> Option<String> {
        let mut w = self.0.borrow_mut();
        if !w.leads { return None }
        assert!(url.starts_with("https://server.test/auth/v1/authorize?provider=github&redirect_to=com.drsullivan13.lgtm%3A%2F%2Flogin&"), "{url}");
        w.hash = url.split("code_challenge=").nth(1).unwrap().split('&').next().unwrap().to_owned();
        Some("https://github.com/login/oauth/authorize".into())
    }
    fn page(&self, url: &str, scheme: &str) -> Sheet<String> {
        let mut w = self.0.borrow_mut();
        if url.starts_with("https://accounts.google.com/") {
            assert!(url.contains("client_id=7-lgtm.apps.googleusercontent.com&redirect_uri=com.googleusercontent.apps.7-lgtm%3A%2Foauth2redirect&response_type=code&"), "{url}");
            assert_eq!(scheme, "com.googleusercontent.apps.7-lgtm");
            if w.cancel { return Sheet::Done(format!("{scheme}:/oauth2redirect?error=access_denied")) }
            w.hash = url.split("code_challenge=").nth(1).unwrap().split('&').next().unwrap().to_owned();
            return Sheet::Done(format!("{scheme}:/oauth2redirect?code=g%2F1&scope=email"));
        }
        if w.leads {
            assert_eq!((url, scheme), ("https://github.com/login/oauth/authorize", "com.drsullivan13.lgtm"));
            return if w.cancel { Sheet::Cancelled } else { Sheet::Done(format!("{scheme}://login?code=c%2F1")) };
        }
        assert!(url.starts_with("https://server.test/auth/v1/authorize?provider=github&"), "{url}");
        assert_eq!(scheme, "com.drsullivan13.lgtm");
        if w.cancel { return Sheet::Cancelled }
        w.hash = url.split("code_challenge=").nth(1).unwrap().split('&').next().unwrap().to_owned();
        Sheet::Done(format!("{scheme}://login?code=c%2F1"))
    }
    fn apple(&self, nonce: &str) -> Sheet<Apple> {
        let mut w = self.0.borrow_mut();
        if w.cancel { return Sheet::Cancelled }
        if !w.apple_works { return Sheet::Failed }
        w.hash = nonce.to_owned();
        Sheet::Done(Apple { token: "signed".into(), code: "one-time".into() })
    }
}

/// A phone with accounts. Its clerk works when the test says so.
struct Rig { p: Phone, jobs: Rc<RefCell<VecDeque<Job>>>, clerk: Clerk<Wires> }

impl Rig {
    fn new(world: &Shared, prefs: Prefs) -> Rig { Rig::with(world, prefs, Credentials::memory()) }
    fn with(world: &Shared, prefs: Prefs, safe: Credentials) -> Rig { Rig::on(Phone::new(prefs), world, safe) }
    fn on(mut p: Phone, world: &Shared, safe: Credentials) -> Rig {
        let jobs = Rc::new(RefCell::new(VecDeque::new()));
        let desk = jobs.clone();
        p.s().account = Account::new(Box::new(move |job| desk.borrow_mut().push_back(job)));
        p.s().account.open();
        let mut rig = Rig { p, jobs, clerk: Clerk::new(Wires(world.clone()), safe, "https://server.test".into(), "public".into()) };
        rig.run();
        rig
    }
    /// Does every job, and downloads what the game then asks for.
    fn run(&mut self) {
        loop {
            let Some(job) = self.jobs.borrow_mut().pop_front() else { break };
            let p = &mut self.p;
            self.clerk.work(job, &mut |f| f(p.s()));
        }
        self.p.download(published);
    }
    fn tap(&mut self, key: &str) { self.p.tap(key); self.run(); }
    /// From the home screen, the way people find it.
    fn log_in(&mut self, door: &str) {
        self.p.s().history();
        self.p.settle();
        self.tap("log-in");
        self.tap(door);
    }
    fn user(&self) -> Option<&str> { self.p.rt.state.account.user.as_ref().map(|u| u.name.as_str()) }
    fn days(&self) -> Vec<(u32, u8)> { self.p.rt.state.log.iter().map(|e| (e.day, e.score)).collect() }
}

#[test]
fn nothing_mentions_accounts_until_there_are_some() {
    let mut p = Phone::new(Prefs::at(store("plain")));
    p.s().library();
    p.settle();
    p.sees("saved on this device only");
    assert!(p.find("log-in").is_none());
    p.s().history();
    p.settle();
    assert!(p.find("log-in").is_none());
    // With accounts, the first screen is still the game.
    let r = Rig::new(&World::new(), Prefs::memory());
    assert_eq!(r.p.rt.state.screen, Screen::Home);
    assert!(r.p.find("go").is_some() && r.p.find("log-in").is_none() && r.p.find("account").is_none());
}

#[test]
fn a_login_takes_progress_to_another_phone() {
    let world = World::new();
    DAY.set(FIRST);
    let mut a = Rig::new(&world, Prefs::memory());
    a.p.tap("go");
    a.p.finish();
    a.p.s().practice(0);
    a.p.s().play();
    a.p.settle();
    a.p.finish();
    a.run();
    assert!(world.borrow().calls.is_empty(), "nothing leaves the phone without a login");
    a.log_in("door-github");
    a.p.sees("With GitHub, as ada");
    a.p.sees("Your puzzle is saved.");
    let (days, runs) = (a.days(), a.p.rt.state.runs.clone());
    assert_eq!((days.len(), runs.len()), (1, 1));

    // Five days later, on a phone that has none of the puzzles.
    DAY.set(FIRST + 5);
    let mut b = Rig::new(&world, Prefs::memory());
    b.log_in("door-github");
    assert_eq!((b.days(), &b.p.rt.state.runs), (days, &runs));
    assert!(b.p.rt.state.past(FIRST).is_some(), "the puzzle came too, so the answers can be seen");
    assert_eq!(b.p.rt.state.past(FIRST).unwrap().went(), a.p.rt.state.past(FIRST).unwrap().went());
    assert_eq!(b.p.rt.state.deck().len(), 1, "and its pattern card");

    // What the second phone does next is there when the first one comes back.
    assert!(b.p.s().due().is_some());
    b.p.s().answer_recall(0);
    b.run();
    a.p.s().account.sync();
    a.run();
    assert_eq!(a.p.rt.state.recall, b.p.rt.state.recall);
    assert_eq!(world.borrow().accounts["ada"].runs.len(), 1, "nothing is sent twice");
}

#[test]
fn every_kind_survives_the_trip() {
    for (day, puzzle) in [(FIRST, CASE), (FIRST + 1, BUILD), (FIRST + 2, REVIEW)] {
        DAY.set(day);
        let world = World::new();
        let mut a = Rig::new(&world, Prefs::memory());
        a.p.s().stocked(day, puzzle);
        a.p.s().play_daily();
        a.p.settle();
        a.p.finish();
        a.log_in("door-github");
        let mut b = Phone::bare(Prefs::memory());
        b.s().stocked(day, puzzle);
        let rows = world.borrow();
        let row = &rows.accounts["ada"].results[&u64::from(day)];
        b.s().log.push(crate::game::Entry::from_account(day, whole(row, "score") as u8, row.get("data").unwrap()));
        let (x, y) = (a.p.rt.state.past(day).unwrap(), b.rt.state.past(day).unwrap());
        assert_eq!((x.went(), x.score(), &x.m.bank, &x.m.opts), (y.went(), y.score(), &y.m.bank, &y.m.opts));
    }
}

#[test]
fn the_first_result_for_a_day_counts() {
    let world = World::new();
    DAY.set(FIRST);
    let mut a = Rig::new(&world, saved(&format!("{}}}", scores(&[(FIRST, 90)]))));
    a.log_in("door-github");
    // The second phone played the same day before it logged in.
    let mut b = Rig::new(&world, saved(&format!("{}}}", scores(&[(FIRST, 40), (FIRST - 1, 70)]))));
    b.log_in("door-github");
    assert_eq!(b.days(), [(FIRST - 1, 70), (FIRST, 90)]);
    // The third one was in the middle of it.
    let mut c = Rig::new(&world, Prefs::memory());
    c.p.tap("go");
    c.p.s().account.log_in(Provider::GitHub);
    c.run();
    assert!(c.p.rt.state.daily.is_none());
    c.p.finish();
    assert_eq!(c.p.rt.state.entry(FIRST).unwrap().score, 90);
    c.run();
    assert_eq!(whole(&world.borrow().accounts["ada"].results[&u64::from(FIRST)], "score"), 90);
}

#[test]
fn a_login_lasts_and_ends() {
    let world = World::new();
    DAY.set(FIRST);
    let path = store("login");
    let safe = Credentials::memory();
    let mut a = Rig::with(&world, Prefs::at(&path), safe.clone());
    world.borrow_mut().lasts = 30;
    a.log_in("door-github");
    let first = world.borrow().count;
    drop(a);
    // Opened again, with a token that has run out.
    let mut a = Rig::with(&world, Prefs::at(&path), safe.clone());
    assert_eq!(a.user(), Some("ada"));
    assert!(world.borrow().count > first, "it got a new token by itself");
    assert_eq!(a.p.rt.state.account.saving, Saving::Done);
    // Without a connection, they're still logged in, and playing goes on.
    world.borrow_mut().online = false;
    a.p.tap("go");
    a.p.finish();
    a.run();
    assert_eq!((a.user(), a.p.rt.state.account.saving), (Some("ada"), Saving::Failed));
    world.borrow_mut().online = true;
    a.p.s().came_back();
    a.run();
    assert_eq!(world.borrow().accounts["ada"].results.len(), 1, "it's saved as soon as there's a connection");
    // The login is ended from elsewhere. Nothing is lost, and the phone says so.
    world.borrow_mut().logins.clear();
    a.p.s().account.sync();
    a.run();
    assert_eq!((a.user(), a.days().len()), (None, 1));
    a.p.s().history();
    a.p.settle();
    a.p.sees("You’ve been logged out.");
    drop(a);
    assert_eq!(Rig::with(&world, Prefs::at(&path), safe).user(), None);
}

#[test]
fn logging_out_saves_first_and_leaves_nothing() {
    let world = World::new();
    DAY.set(FIRST);
    let mut a = Rig::new(&world, saved(&format!("{}}}", scores(&[(FIRST, 90)]))));
    a.log_in("door-github");
    world.borrow_mut().online = false;
    a.tap("log-out");
    a.p.sees("still logged in");
    assert_eq!((a.user(), a.days().len()), (Some("ada"), 1));
    world.borrow_mut().online = true;
    a.tap("log-out");
    assert_eq!((a.user(), a.days().len(), a.p.rt.state.screen), (None, 0, Screen::Home));
    // Someone else on the same phone sees nothing of it, and Ada's progress doesn't end up in their account.
    world.borrow_mut().who = "bob";
    a.log_in("door-github");
    assert_eq!((a.user(), a.days().len()), (Some("bob"), 0));
    assert_eq!((world.borrow().accounts["ada"].results.len(), world.borrow().accounts["bob"].results.len()), (1, 0));
}

#[test]
fn a_login_that_ended_doesnt_give_one_person_the_other_ones_progress() {
    let world = World::new();
    DAY.set(FIRST);
    let mut a = Rig::new(&world, saved(&format!("{}}}", scores(&[(FIRST, 90)]))));
    world.borrow_mut().lasts = 0;
    a.log_in("door-github");
    world.borrow_mut().logins.clear();
    a.p.s().account.log_out();
    a.run();
    a.p.sees("Your login had already ended");
    assert_eq!(a.days().len(), 1, "it isn't cleared, because the latest part may be only here");
    world.borrow_mut().lasts = 3600;
    world.borrow_mut().who = "bob";
    a.tap("door-github");
    assert_eq!((a.user(), a.days().len()), (Some("bob"), 0));
    assert!(world.borrow().accounts["bob"].results.is_empty());
}

#[test]
fn closed_and_failed_logins_change_nothing() {
    let world = World::new();
    let mut a = Rig::new(&world, Prefs::memory());
    world.borrow_mut().cancel = true;
    a.log_in("door-github");
    assert!(a.user().is_none() && a.p.rt.state.account.news.is_none() && !a.p.rt.state.account.busy);
    world.borrow_mut().cancel = false;
    world.borrow_mut().online = false;
    a.tap("door-github");
    a.p.sees("That login didn’t work.");
    // The list of logins needs a connection too.
    a.p.s().open_account();
    a.run();
    assert_eq!(a.p.rt.state.account.doors, Doors::Failed);
    world.borrow_mut().online = true;
    a.tap("again");
    assert_eq!(a.p.rt.state.account.doors, Doors::Open(vec![Provider::Apple, Provider::GitHub]), "Google is switched off");
    a.tap("door-apple");
    assert_eq!(a.user(), Some("ada"));
}

#[test]
fn deleting_the_account_takes_two_taps_and_tells_apple() {
    let world = World::new();
    DAY.set(FIRST);
    let mut a = Rig::new(&world, saved(&format!("{}}}", scores(&[(FIRST, 90)]))));
    a.log_in("door-apple");
    a.tap("remove");
    a.p.sees("Tap again to delete it for good");
    assert_eq!(world.borrow().accounts.len(), 1);
    // They close Apple's sheet, so nothing happens.
    world.borrow_mut().cancel = true;
    a.tap("remove");
    assert_eq!((a.user(), world.borrow().accounts.len()), (Some("ada"), 1));
    world.borrow_mut().cancel = false;
    a.tap("remove");
    a.tap("remove");
    a.p.sees("Your account is deleted.");
    assert_eq!((world.borrow().accounts.len(), world.borrow().revoked), (0, 1));
    assert_eq!((a.user(), a.days().len(), &a.p.rt.state.owner), (None, 1, &None), "what's on the phone stays");

    // If Apple can't be told, the account still goes, and they learn how to finish.
    world.borrow_mut().who = "bob";
    a.tap("door-apple");
    world.borrow_mut().apple_works = false;
    a.tap("remove");
    a.tap("remove");
    a.p.sees("then Sign in with Apple, and remove LGTM");
    assert!(world.borrow().accounts.is_empty());

    // Without a connection it says so, and the account is still there.
    a.tap("door-github");
    world.borrow_mut().online = false;
    a.tap("remove");
    a.tap("remove");
    a.p.sees("Your account wasn’t deleted.");
    assert_eq!(a.user(), Some("bob"));
}

#[test]
fn a_wrong_clock_doesnt_block_saving() {
    let world = World::new();
    DAY.set(FIRST + 2);
    let mut a = Rig::new(&world, saved(&format!("{}}}", scores(&[(FIRST, 90), (FIRST + 40, 100)]))));
    a.log_in("door-github");
    assert_eq!(a.p.rt.state.account.saving, Saving::Done);
    assert_eq!(world.borrow().accounts["ada"].results.len(), 1);
}

#[test]
fn google_goes_straight_to_google() {
    DAY.set(FIRST);
    let world = World::new();
    world.borrow_mut().google = true;
    let mut a = Rig::new(&world, Prefs::memory());
    a.clerk.google = "7-lgtm.apps.googleusercontent.com".into();
    world.borrow_mut().cancel = true;
    a.log_in("door-google");
    assert_eq!((a.user(), a.p.rt.state.account.news), (None, None), "they changed their mind");
    world.borrow_mut().cancel = false;
    a.tap("door-google");
    assert_eq!(a.user(), Some("ada"));
}

#[test]
fn github_works_without_knowing_its_page_first() {
    DAY.set(FIRST);
    let world = World::new();
    world.borrow_mut().leads = false;
    let mut a = Rig::new(&world, Prefs::memory());
    a.log_in("door-github");
    assert_eq!(a.user(), Some("ada"));
}

#[test]
fn account_screens_fit() {
    DAY.set(FIRST);
    for (width, height, scale) in [(402.0, 874.0, 1.0), (402.0, 874.0, 1.6), (320.0, 568.0, 1.0)] {
        let world = World::new();
        let mut prefs = Prefs::at(store("fit"));
        prefs.set("progress", &format!("{}}}", scores(&[(FIRST, 90)]))).unwrap();
        let p = Phone::sized(prefs, (width, height));
        let mut a = Rig::on(p, &world, Credentials::memory());
        a.p.rt.set_system_text_scale(scale);
        a.p.s().history();
        fits(&mut a.p, width, "history, not logged in");
        a.p.s().library();
        fits(&mut a.p, width, "library, not logged in");
        a.p.s().settings();
        fits(&mut a.p, width, "settings, not logged in");
        a.p.s().open_account();
        fits(&mut a.p, width, "logins, loading");
        a.run();
        fits(&mut a.p, width, "logins");
        a.p.s().account.doors = Doors::Failed;
        fits(&mut a.p, width, "logins, offline");
        a.p.s().account.log_in(Provider::GitHub);
        a.run();
        a.p.s().account.sure = true;
        fits(&mut a.p, width, "logged in");
        a.p.s().history();
        fits(&mut a.p, width, "history, logged in");
        a.p.s().settings();
        fits(&mut a.p, width, "settings, logged in");
        a.p.sees("Saved to your account");
        a.p.tap("account");
        a.p.tap("close");
        assert_eq!(a.p.rt.state.screen, Screen::Settings, "it goes back to where they were");
    }
}

#[test]
fn run_names_are_unique() {
    let (a, b) = (unique(), unique());
    assert!(a != b && crate::account::is_unique(&a) && a.as_bytes()[14] == b'4', "{a}");
}

/// A real server, through `curl`. Its GitHub login has to let people in without asking anything.
struct Curl;

fn curl(args: &[&str]) -> String {
    let out = std::process::Command::new("curl").args(["-s", "-m", "20"]).args(args).output().expect("curl is here");
    String::from_utf8(out.stdout).unwrap()
}

impl crate::account::Phone for Curl {
    fn call(&self, r: &Request) -> Option<(u16, String)> {
        let headers: Vec<_> = r.headers.iter().map(|(name, value)| format!("{name}: {value}")).collect();
        let mut args = vec!["-X", r.method, "-w", "\n%{http_code}", "-g", r.url];
        for h in &headers { args.extend(["-H", h]) }
        if let Some(b) = &r.body { args.extend(["--data-raw", b]) }
        let out = curl(&args);
        let (body, status) = out.rsplit_once('\n')?;
        Some((status.parse().ok().filter(|s| *s > 0)?, body.to_owned()))
    }
    fn lead(&self, url: &str) -> Option<String> { Some(curl(&["-o", "/dev/null", "-w", "%{redirect_url}", url])) }
    fn page(&self, url: &str, scheme: &str) -> Sheet<String> {
        let mut at = url.to_owned();
        for _ in 0..5 {
            at = curl(&["-o", "/dev/null", "-w", "%{redirect_url}", &at]);
            if at.starts_with(scheme) { return Sheet::Done(at) }
        }
        Sheet::Failed
    }
    fn apple(&self, _: &str) -> Sheet<Apple> { Sheet::Failed }
}

/// Run by hand, with a local copy of the server:
/// `LGTM_HOST=http://127.0.0.1:54321 LGTM_KEY=… cargo test real_server -- --ignored`.
/// The person who logs in played the first puzzle on the website. `LGTM_DELETE=1` deletes their account instead.
#[test]
#[ignore = "needs a server"]
fn a_real_server() {
    DAY.set(FIRST + 1);
    let jobs = Rc::new(RefCell::new(VecDeque::new()));
    let mut p = Phone::new(Prefs::memory());
    let desk = jobs.clone();
    p.s().account = Account::new(Box::new(move |job| desk.borrow_mut().push_back(job)));
    let var = |name| std::env::var(name).unwrap();
    let mut clerk = Clerk::new(Curl, Credentials::memory(), var("LGTM_HOST"), var("LGTM_KEY"));
    let mut run = |p: &mut Phone| {
        while let Some(job) = { let j = jobs.borrow_mut().pop_front(); j } { clerk.work(job, &mut |f| f(p.s())) }
        p.download(published);
    };
    p.s().account.open();
    p.s().open_account();
    run(&mut p);
    assert_eq!(p.rt.state.account.doors, Doors::Open(vec![Provider::GitHub]));
    p.tap("door-github");
    run(&mut p);
    let s = &p.rt.state;
    assert_eq!((s.account.user.is_some(), s.account.saving, s.account.news), (true, Saving::Done, None));
    if std::env::var("LGTM_DELETE").is_ok() {
        assert_eq!(s.log.len(), 2);
        p.s().account.remove();
        p.s().account.remove();
        run(&mut p);
        return assert!(p.rt.state.account.user.is_none() && p.rt.state.account.news == Some("Your account is deleted."));
    }
    assert!(s.past(FIRST).is_some_and(|c| c.went().iter().all(|r| r.1)), "the website's answers can be read here");
    assert_eq!((s.runs.len(), s.recall.len()), (2, 1));
    p.tap("close");
    p.tap("go");
    p.finish();
    p.s().practice(4);
    p.s().play();
    p.settle();
    p.finish();
    run(&mut p);
    assert_eq!((p.rt.state.account.saving, p.rt.state.log.len()), (Saving::Done, 2));
}
