//! Logging in, and saving progress to an account. It's optional: without it, everything stays on this phone.
//! `app/account.js` does the same on the website, with the same rules, so read that first.
//!
//! A `Clerk` does the waiting, on its own thread and one job at a time. It asks the game for what it needs and
//! hands back what it found, so the game never waits for a network.

use crate::game::{Entry, Game, Recall, Run, object};
use rune::credentials::Credentials;
use rune::rune_json::{Value, parse_owned};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::c_void;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The server, and its key, which is meant to be public. While `HOST` is empty, the app doesn't mention accounts.
/// `app/account.js` has the same two.
const HOST: &str = "https://hzrzhzaocuymclrrkvrh.supabase.co";
const KEY: &str = "sb_publishable_MZb3AtBuTLD-R3VIHOLQBQ_vS3pfko6";
/// LGTM's iPhone client at Google. Without it, Google's login goes through the server, whose address Google's screen then names.
const GOOGLE: &str = "";
/// Where the login page sends people back to. It has to be on the server's list, in `supabase/config.jsonc`.
const BACK: &str = "com.drsullivan13.lgtm://login";
/// The login's place in the Keychain.
const SAFE: &str = "com.drsullivan13.lgtm.account";
/// Coming back to the app saves again after this long.
const STALE: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Provider { Apple, Google, GitHub }

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::Apple, Provider::Google, Provider::GitHub];
    pub fn id(self) -> &'static str { match self { Provider::Apple => "apple", Provider::Google => "google", Provider::GitHub => "github" } }
    pub fn name(self) -> &'static str { match self { Provider::Apple => "Apple", Provider::Google => "Google", Provider::GitHub => "GitHub" } }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct User {
    pub id: String,
    pub name: String,
    /// The login they used, such as "GitHub".
    pub from: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Job {
    /// Finds out who is logged in, as the app opens.
    Open,
    /// Looks up which logins are switched on.
    Doors,
    LogIn(Provider),
    Sync,
    LogOut,
    Remove,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Doors { Loading, Failed, Open(Vec<Provider>) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Saving { Busy, Failed, Done }

/// What the screens show about the account.
pub struct Account {
    /// Gives the clerk a job. Without one, this build has no accounts.
    desk: Option<Box<dyn Fn(Job)>>,
    /// The Keychain has been read.
    pub known: bool,
    pub user: Option<User>,
    pub doors: Doors,
    pub saving: Saving,
    /// What went wrong, in words, or what just went right.
    pub news: Option<&'static str>,
    /// They've tapped the delete button once.
    pub sure: bool,
    /// Logging in, logging out or deleting is under way.
    pub busy: bool,
    /// A sync is waiting its turn, so another one isn't needed.
    waiting: bool,
    synced: Option<Instant>,
}

impl Default for Account {
    /// A build without accounts.
    fn default() -> Account {
        Account { desk: None, known: false, user: None, doors: Doors::Loading, saving: Saving::Done, news: None, sure: false, busy: false, waiting: false, synced: None }
    }
}

impl Account {
    pub fn new(desk: Box<dyn Fn(Job)>) -> Account { Account { desk: Some(desk), ..Account::default() } }
    /// This build has accounts.
    pub fn ready(&self) -> bool { self.desk.is_some() }
    fn give(&self, job: Job) { if let Some(desk) = &self.desk { desk(job) } }

    /// Reads who is logged in, and saves.
    pub fn open(&self) { self.give(Job::Open) }
    /// Someone opened the account screen.
    pub fn visit(&mut self) {
        (self.news, self.sure) = (None, false);
        if self.user.is_some() { return self.sync() }
        self.doors = Doors::Loading;
        self.give(Job::Doors);
    }
    pub fn log_in(&mut self, with: Provider) { self.start(Job::LogIn(with)) }
    pub fn log_out(&mut self) { self.start(Job::LogOut) }
    /// The first tap asks, and the second one deletes.
    pub fn remove(&mut self) { if std::mem::replace(&mut self.sure, true) { self.start(Job::Remove) } }
    fn start(&mut self, job: Job) {
        if std::mem::replace(&mut self.busy, true) { return }
        self.news = None;
        self.give(job);
    }
    /// Saves to the account and gets what other devices have saved. Does nothing without a login.
    pub fn sync(&mut self) {
        if self.user.is_none() || std::mem::replace(&mut self.waiting, true) { return }
        self.saving = Saving::Busy;
        self.give(Job::Sync);
    }
    /// The app is on screen again.
    pub fn came_back(&mut self) {
        if self.saving == Saving::Failed || self.synced.is_none_or(|t| t.elapsed() > STALE) { self.sync() }
    }
}

// What the clerk works with.

pub struct Request<'a> {
    pub method: &'static str,
    /// With the host.
    pub url: &'a str,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<String>,
}

/// How something people do in a system sheet ended.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Sheet<T> { Done(T), Cancelled, Failed }

/// What Apple's own login gives: a token that says who they are, and a code that can be used once.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Apple { pub token: String, pub code: String }

/// The parts of the phone that a login needs. Each call waits until it's over.
pub trait Phone {
    /// The status and the text that came back, or nothing without an answer.
    fn call(&self, request: &Request) -> Option<(u16, String)>;
    /// Where this address leads, without going there.
    fn lead(&self, url: &str) -> Option<String>;
    /// Opens a login page in the system's login sheet. Gives the address it was sent back to.
    fn page(&self, url: &str, scheme: &str) -> Sheet<String>;
    /// Opens Sign in with Apple. Apple puts `nonce` in the token.
    fn apple(&self, nonce: &str) -> Sheet<Apple>;
}

/// Why something didn't work.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum No {
    /// The server refused, with this status.
    Refused(u16),
    /// There was no answer that makes sense, such as without a connection.
    Silent,
}

type Change = Box<dyn FnOnce(&mut Game) + Send>;
/// Runs something in the game, soon.
pub type Tell<'a> = &'a mut dyn FnMut(Change);

/// Asks the game, and waits for the answer.
fn ask<T: Send + 'static>(tell: Tell, f: impl FnOnce(&mut Game) -> T + Send + 'static) -> Result<T, No> {
    let (send, answer) = std::sync::mpsc::channel();
    tell(Box::new(move |s| { let _ = send.send(f(s)); }));
    answer.recv().map_err(|_| No::Silent)
}

#[derive(Clone)]
struct Session {
    token: String,
    /// Gets the next token. It can be used once.
    again: String,
    /// When the token runs out, in seconds since 1970.
    until: u64,
    user: User,
    /// Sign in with Apple is one of their logins, so deleting the account has to tell Apple.
    apple: bool,
}

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) }
fn text(v: Option<&Value>) -> Option<&str> { v.and_then(Value::as_str).filter(|t| !t.is_empty()) }

impl Session {
    /// From the server's answer to a login or a refresh.
    fn new(v: &Value) -> Option<Session> {
        let user = v.get("user")?;
        let app = user.get("app_metadata");
        let from = text(app.and_then(|a| a.get("provider"))).unwrap_or_default();
        let all = app.and_then(|a| a.get("providers")).and_then(Value::as_array).unwrap_or_default();
        let about = |key| text(user.get("user_metadata").and_then(|m| m.get(key)));
        let name = about("user_name").or(about("full_name")).or(about("name")).or(text(user.get("email"))).unwrap_or_default();
        Some(Session {
            token: text(v.get("access_token"))?.to_owned(),
            again: text(v.get("refresh_token"))?.to_owned(),
            until: now() + v.get("expires_in")?.as_u64()?,
            user: User {
                id: text(user.get("id"))?.to_owned(),
                name: name.to_owned(),
                from: Provider::ALL.iter().find(|p| p.id() == from).map_or("", |p| p.name()).to_owned(),
            },
            apple: from == "apple" || all.iter().any(|p| p.as_str() == Some("apple")),
        })
    }
    fn write(&self) -> String {
        let text = |t: &str| Value::from(t);
        object([("token", text(&self.token)), ("again", text(&self.again)), ("until", Value::from(self.until)), ("id", text(&self.user.id)),
            ("name", text(&self.user.name)), ("from", text(&self.user.from)), ("apple", Value::from(self.apple))]).to_string()
    }
    fn read(t: &str) -> Option<Session> {
        let v = parse_owned(t).ok()?;
        let text = |key| Some(v.get(key)?.as_str()?.to_owned());
        Some(Session {
            token: text("token")?, again: text("again")?, until: v.get("until")?.as_u64()?,
            user: User { id: text("id")?, name: text("name")?, from: text("from")? }, apple: v.get("apple")?.as_bool()?,
        })
    }
}

/// What the account has that this phone doesn't.
#[derive(Default)]
pub struct Pulled {
    /// Every day with a result.
    days: BTreeSet<u32>,
    /// The results that are new here.
    news: Vec<Entry>,
    runs: Vec<Run>,
    recall: BTreeMap<u32, Recall>,
}

/// What this phone has that the account doesn't, ready to send.
pub struct Push { results: Vec<Value>, runs: Vec<Value>, recalls: Vec<Value> }

/// The server takes puzzles from these days on.
const EARLIEST: u32 = 20800;

impl Game {
    /// The days played here and their scores, as far as they can be this person's.
    fn scored(&self, id: &str) -> BTreeMap<u32, u8> {
        if self.owner.as_ref().is_some_and(|o| o != id) { return BTreeMap::new() }
        self.log.iter().map(|e| (e.day, e.score)).collect()
    }
    /// Brings this phone and the account together. The account's result for a day wins, because it was there first.
    pub fn merge(&mut self, id: &str, got: Pulled) -> Push {
        if self.owner.as_deref() != Some(id) {
            // Someone else's progress, which is in their account.
            if self.owner.is_some() { self.clear() }
            self.owner = Some(id.to_owned());
        }
        for new in got.news {
            if self.daily.as_ref().is_some_and(|m| m.day == new.day) { self.daily = None }
            self.log.retain(|e| e.day != new.day);
            self.log.push(new);
        }
        self.log.sort_by_key(|e| e.day);

        let there: BTreeSet<_> = got.runs.iter().map(|r| r.key.clone()).collect();
        let mine: Vec<_> = std::mem::take(&mut self.runs).into_iter().filter(|r| !there.contains(&r.key)).collect();
        let runs = mine.iter().map(|r| object([("id", Value::from(r.key.as_str())), ("lesson", Value::from(r.lesson as u64)), ("score", Value::from(r.score))])).collect();
        self.runs = got.runs.into_iter().chain(mine).collect();

        // The latest answer counts, and a puzzle once remembered stays remembered.
        for (day, r) in &got.recall {
            let own = self.recall.entry(*day).or_insert(*r);
            let ever = own.ever || r.ever;
            if (r.on, r.right) > (own.on, own.right) { *own = *r }
            own.ever = ever;
        }
        let recalls = self.recall.iter().filter(|(day, r)| **day >= EARLIEST && got.recall.get(day) != Some(r)).map(|(day, r)| {
            let whole = |n: u32| Value::from(u64::from(n));
            object([("day", whole(*day)), ("asked_on", whole(r.on)), ("streak", whole(r.right.min(i16::MAX as u32))), ("ever", Value::from(r.ever))])
        }).collect();
        // A day in the future is from a phone whose clock was wrong. The server would refuse it, and the rest with it.
        let today = self.today();
        let results = self.log.iter().filter(|e| (EARLIEST..=today).contains(&e.day) && !got.days.contains(&e.day)).map(|e| {
            object([("day", Value::from(u64::from(e.day))), ("score", Value::from(e.score)), ("data", e.shared_data())])
        }).collect();
        self.save();
        self.stock_played();
        self.ring(false); // They may have played today on another device.
        Push { results, runs, recalls }
    }
}

/// Does the waiting for the account.
pub struct Clerk<P> {
    pub phone: P,
    pub safe: Credentials,
    pub host: String,
    /// See `GOOGLE`.
    pub google: String,
    pub key: String,
    session: Option<Session>,
}

impl<P: Phone> Clerk<P> {
    pub fn new(phone: P, safe: Credentials, host: String, key: String) -> Clerk<P> { Clerk { phone, safe, host, key, google: GOOGLE.to_owned(), session: None } }

    pub fn work(&mut self, job: Job, tell: Tell) {
        match job {
            Job::Open => {
                self.session = self.safe.read(SAFE).ok().flatten().and_then(|c| Session::read(std::str::from_utf8(c.secret()).ok()?));
                let user = self.session.as_ref().map(|s| s.user.clone());
                tell(Box::new(move |s| {
                    (s.account.known, s.account.user) = (true, user);
                    s.account.sync();
                }));
            }
            Job::Doors => {
                let doors = self.doors().map_or(Doors::Failed, Doors::Open);
                tell(Box::new(move |s| s.account.doors = doors));
            }
            Job::LogIn(with) => {
                let how = self.log_in(with);
                let user = self.session.as_ref().map(|s| s.user.clone());
                tell(Box::new(move |s| {
                    s.account.busy = false;
                    match how {
                        Sheet::Done(()) => { s.account.user = user; s.account.sync(); }
                        Sheet::Cancelled => {}
                        Sheet::Failed => s.account.news = Some("That login didn’t work. Check your connection and try again."),
                    }
                }));
            }
            Job::Sync => {
                tell(Box::new(|s| s.account.waiting = false));
                let how = self.sync(tell);
                self.saved(how, tell);
            }
            Job::LogOut => self.log_out(tell),
            Job::Remove => self.remove(tell),
        }
    }

    /// Shows how saving went, and whether they're still logged in.
    fn saved(&self, how: Result<(), No>, tell: Tell) {
        let out = self.session.is_none();
        tell(Box::new(move |s| {
            let a = &mut s.account;
            a.saving = if how.is_ok() { Saving::Done } else { Saving::Failed };
            a.synced = Some(Instant::now());
            if out { a.user = None }
        }));
    }

    fn keep(&mut self, session: Option<Session>) {
        // If the Keychain says no, the login lasts until the app closes.
        let _ = match &session {
            Some(s) => self.safe.write(SAFE, "login", s.write().as_bytes()),
            None => self.safe.delete(SAFE).map(|_| ()),
        };
        self.session = session;
    }

    fn call(&self, method: &'static str, path: &str, token: Option<&str>, prefer: Option<&str>, body: Option<Value>) -> Result<Value, No> {
        let mut headers = vec![("apikey", self.key.clone()), ("content-type", "application/json".to_owned())];
        headers.extend(token.map(|t| ("authorization", format!("Bearer {t}"))));
        headers.extend(prefer.map(|p| ("prefer", p.to_owned())));
        let url = format!("{}{path}", self.host);
        let (status, text) = self.phone.call(&Request { method, url: &url, headers, body: body.map(|b| b.to_string()) }).ok_or(No::Silent)?;
        if !(200..300).contains(&status) { return Err(No::Refused(status)) }
        if text.is_empty() { return Ok(Value::Null) }
        parse_owned(&text).map_err(|_| No::Silent)
    }

    fn doors(&self) -> Option<Vec<Provider>> {
        let v = self.call("GET", "/auth/v1/settings", None, None, None).ok()?;
        let on = v.get("external")?;
        Some(Provider::ALL.into_iter().filter(|p| on.get(p.id()).and_then(Value::as_bool) == Some(true)).collect())
    }

    fn log_in(&mut self, with: Provider) -> Sheet<()> {
        // Only this phone knows the secret. The login page and the answer only work together with it.
        let secret = secret();
        let hash = rune_sha::sha256(secret.as_bytes());
        let (path, body) = if with == Provider::Apple {
            let apple = match self.phone.apple(&rune_sha::hex_lower(&hash)) { Sheet::Done(a) => a, Sheet::Cancelled => return Sheet::Cancelled, Sheet::Failed => return Sheet::Failed };
            ("id_token", object([("provider", Value::from("apple")), ("id_token", Value::from(apple.token)), ("nonce", Value::from(secret))]))
        } else if with == Provider::Google && let Some(name) = self.google.strip_suffix(".apps.googleusercontent.com") {
            let scheme = format!("com.googleusercontent.apps.{name}");
            let there = format!("{scheme}:/oauth2redirect");
            let page = format!("https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope=openid%20email%20profile&code_challenge={}&code_challenge_method=S256&nonce={}&prompt=select_account",
                self.google, crate::ui::encoded(&there), web64(&hash), rune_sha::hex_lower(&hash));
            let back = match self.phone.page(&page, &scheme) { Sheet::Done(b) => b, Sheet::Cancelled => return Sheet::Cancelled, Sheet::Failed => return Sheet::Failed };
            if part(&back, "error").as_deref() == Some("access_denied") { return Sheet::Cancelled }
            let Some(code) = part(&back, "code") else { return Sheet::Failed };
            let form = format!("grant_type=authorization_code&client_id={}&redirect_uri={}&code={}&code_verifier={secret}", self.google, crate::ui::encoded(&there), crate::ui::encoded(&code));
            let headers = vec![("content-type", "application/x-www-form-urlencoded".to_owned())];
            let Some((200, text)) = self.phone.call(&Request { method: "POST", url: "https://oauth2.googleapis.com/token", headers, body: Some(form) }) else { return Sheet::Failed };
            let Ok(got) = parse_owned(&text) else { return Sheet::Failed };
            let (Some(token), Some(access)) = (got.get("id_token").and_then(Value::as_str), got.get("access_token").and_then(Value::as_str)) else { return Sheet::Failed };
            // The server checks that both belong together.
            ("id_token", object([("provider", Value::from("google")), ("id_token", Value::from(token)), ("access_token", Value::from(access)), ("nonce", Value::from(secret))]))
        } else {
            let page = format!("{}/auth/v1/authorize?provider={}&redirect_to={}&code_challenge={}&code_challenge_method=s256", self.host, with.id(), crate::ui::encoded(BACK), web64(&hash));
            // The phone asks people whether LGTM may use the first site it opens. This names GitHub, not the server.
            let page = self.phone.lead(&page).filter(|to| to.starts_with("https://")).unwrap_or(page);
            let back = match self.phone.page(&page, BACK.split(':').next().unwrap_or_default()) { Sheet::Done(b) => b, Sheet::Cancelled => return Sheet::Cancelled, Sheet::Failed => return Sheet::Failed };
            if part(&back, "error").as_deref() == Some("access_denied") { return Sheet::Cancelled }
            let Some(code) = part(&back, "code") else { return Sheet::Failed };
            ("pkce", object([("auth_code", Value::from(code)), ("code_verifier", Value::from(secret))]))
        };
        match self.call("POST", &format!("/auth/v1/token?grant_type={path}"), None, None, Some(body)).ok().as_ref().and_then(Session::new) {
            Some(s) => { self.keep(Some(s)); Sheet::Done(()) }
            None => Sheet::Failed,
        }
    }

    /// A token that's still good for a minute or more.
    fn token(&mut self) -> Result<String, No> {
        let s = self.session.as_ref().ok_or(No::Refused(401))?;
        if s.until > now() + 60 { return Ok(s.token.clone()) }
        match self.call("POST", "/auth/v1/token?grant_type=refresh_token", None, None, Some(object([("refresh_token", Value::from(s.again.as_str()))]))) {
            Ok(v) => {
                let s = Session::new(&v).ok_or(No::Silent)?;
                let token = s.token.clone();
                self.keep(Some(s));
                Ok(token)
            }
            Err(e) => {
                // The login has ended.
                if let No::Refused(status) = e && (400..500).contains(&status) && status != 429 { self.keep(None) }
                Err(e)
            }
        }
    }

    fn rows(&mut self, path: &str) -> Result<Vec<Value>, No> {
        let mut all = vec![];
        loop {
            let token = self.token()?;
            let page = self.call("GET", &format!("/rest/v1/{path}&limit=1000&offset={}", all.len()), Some(&token), None, None)?.into_array().ok_or(No::Silent)?;
            let last = page.len() < 1000;
            all.extend(page);
            if last { return Ok(all) }
        }
    }
    fn add(&mut self, table: &str, list: Vec<Value>, twice: &str) -> Result<(), No> {
        for some in list.chunks(200) {
            let token = self.token()?;
            self.call("POST", &format!("/rest/v1/{table}"), Some(&token), Some(&format!("resolution={twice},return=minimal")), Some(Value::Array(some.to_vec())))?;
        }
        Ok(())
    }

    fn sync(&mut self, tell: Tell) -> Result<(), No> {
        let me = self.session.as_ref().ok_or(No::Refused(401))?.user.id.clone();
        let whole = |v: &Value, key: &str| v.get(key)?.as_u64().and_then(|n| u32::try_from(n).ok());
        let small = |v: &Value, key: &str| v.get(key)?.as_u64().and_then(|n| u8::try_from(n).ok());
        let id = me.clone();
        let seen = ask(tell, move |s| s.scored(&id))?;

        let days: BTreeMap<u32, u8> = self.rows("results?select=day,score&order=day")?.iter().filter_map(|r| Some((whole(r, "day")?, small(r, "score")?))).collect();
        let new: Vec<_> = days.iter().filter(|(day, score)| seen.get(day) != Some(score)).map(|(day, _)| day.to_string()).collect();
        let mut got = Pulled { days: days.into_keys().collect(), ..Pulled::default() };
        for some in new.chunks(100) {
            let rows = self.rows(&format!("results?select=day,score,data&order=day&day=in.({})", some.join(",")))?;
            got.news.extend(rows.iter().filter_map(|r| Some(Entry::from_account(whole(r, "day")?, small(r, "score")?, r.get("data")?))));
        }
        got.runs = self.rows("runs?select=id,lesson,score&order=seq")?.iter()
            .filter_map(|r| Run::known(small(r, "lesson")?.into(), small(r, "score")?, r.get("id")?.as_str()?)).collect();
        got.recall = self.rows("recalls?select=day,asked_on,streak,ever&order=day")?.iter()
            .filter_map(|r| Some((whole(r, "day")?, Recall { on: whole(r, "asked_on")?, right: whole(r, "streak")?, ever: r.get("ever")?.as_bool()? }))).collect();

        let push = ask(tell, move |s| s.merge(&me, got))?;
        self.add("results", push.results, "ignore-duplicates")?;
        self.add("recalls", push.recalls, "merge-duplicates")?;
        self.add("runs", push.runs, "ignore-duplicates")
    }

    /// Ends the login on this phone, once everything is saved. Other devices stay logged in.
    fn log_out(&mut self, tell: Tell) {
        let how = self.sync(tell);
        self.saved(how, tell);
        let news = match (&self.session, how) {
            (None, _) => Some("Your login had already ended, so your latest progress is only on this phone. Log in again to save it."),
            (Some(_), Err(_)) => Some("Your latest progress isn’t saved yet, so you’re still logged in. Check your connection and try again."),
            (Some(s), Ok(())) => {
                // If this doesn't get through, the login runs out by itself.
                let _ = self.call("POST", "/auth/v1/logout?scope=local", Some(&s.token), None, None);
                self.keep(None);
                None
            }
        };
        let ended = self.session.is_none();
        tell(Box::new(move |s| {
            (s.account.busy, s.account.news) = (false, news);
            if ended { s.account.user = None }
            if news.is_none() { s.logged_out() } else if ended { s.account.doors = Doors::Loading; s.account.give(Job::Doors) }
        }));
    }

    /// Deletes the account and everything saved in it. What's on this phone stays.
    fn remove(&mut self, tell: Tell) {
        let news = match self.removed() {
            Ok(news) => { if news.is_some() { self.keep(None) } news }
            Err(No::Silent) => Some("Your account wasn’t deleted. Check your connection and try again."),
            Err(No::Refused(_)) => Some("Your account wasn’t deleted. Log out, log in again, then try once more."),
        };
        let gone = self.session.is_none();
        tell(Box::new(move |s| {
            (s.account.busy, s.account.sure, s.account.news) = (false, false, news);
            if !gone { return }
            s.account.user = None;
            s.account.doors = Doors::Loading;
            s.account.give(Job::Doors);
            s.disown();
        }));
    }
    /// Nothing if they changed their mind.
    fn removed(&mut self) -> Result<Option<&'static str>, No> {
        let mut news = "Your account is deleted.";
        if self.session.as_ref().is_some_and(|s| s.apple) {
            // Apple has its own list of the apps people log in to. Taking LGTM off it needs a fresh code from Apple.
            let off = match self.phone.apple(&rune_sha::hex_lower(&rune_sha::sha256(secret().as_bytes()))) {
                Sheet::Cancelled => return Ok(None),
                Sheet::Failed => false,
                Sheet::Done(a) => {
                    let token = self.token()?;
                    self.call("POST", "/functions/v1/revoke-apple", Some(&token), None, Some(object([("code", Value::from(a.code))]))).is_ok()
                }
            };
            if !off { news = "Your account is deleted. One step is left: in Settings, tap your name, then Sign in with Apple, and remove LGTM." }
        }
        let token = self.token()?;
        self.call("POST", "/rest/v1/rpc/delete_account", Some(&token), None, Some(Value::Object(vec![])))?;
        Ok(Some(news))
    }
}

/// One part of the query of an address, as text.
fn part(url: &str, name: &str) -> Option<String> {
    let query = url.split_once('?')?.1.split('#').next()?;
    let raw = query.split('&').find_map(|p| p.split_once('=').filter(|(k, _)| *k == name))?.1.replace('+', " ");
    let mut bytes = raw.bytes();
    let mut out = vec![];
    while let Some(b) = bytes.next() {
        out.push(if b == b'%' { u8::from_str_radix(&format!("{}{}", char::from(bytes.next()?), char::from(bytes.next()?)), 16).ok()? } else { b });
    }
    String::from_utf8(out).ok()
}

/// Bytes as text that fits in an address.
fn web64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for some in bytes.chunks(3) {
        let n = some.iter().fold(0u32, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - some.len()));
        out.extend((0..=some.len()).map(|i| char::from(LETTERS[(n >> (18 - 6 * i) & 63) as usize])));
    }
    out
}

fn random<const N: usize>() -> [u8; N] {
    unsafe extern "C" { fn arc4random_buf(to: *mut c_void, length: usize); }
    let mut bytes = [0; N];
    // SAFETY: it fills exactly the bytes of the array.
    unsafe { arc4random_buf(bytes.as_mut_ptr().cast(), N) }
    bytes
}
fn secret() -> String { web64(&random::<32>()) }

/// A name that no other run has, as a version 4 UUID.
pub fn unique() -> String {
    let mut b = random::<16>();
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let hex = rune_sha::hex_lower(&b);
    [&hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]].join("-")
}
pub fn is_unique(t: &str) -> bool { t.len() == 36 && t.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() }) }

/// Starts the clerk, if this build has accounts. `tell` runs something in the game, from any thread.
pub fn start(tell: impl Fn(Change) + Send + 'static) -> Account {
    let (host, key) = server();
    if host.is_empty() { return Account::default() }
    let (desk, jobs) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut clerk = Clerk::new(crate::net::ThisPhone, Credentials::system(), host, key);
        for job in jobs { clerk.work(job, &mut |f| tell(f)) }
    });
    Account::new(Box::new(move |job| { let _ = desk.send(job); }))
}

/// Debug builds can use a server on this computer.
fn server() -> (String, String) {
    #[cfg(debug_assertions)]
    if let (Ok(host), Ok(key)) = (std::env::var("LGTM_HOST"), std::env::var("LGTM_KEY")) { return (host, key) }
    (HOST.to_owned(), KEY.to_owned())
}
