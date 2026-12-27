//! Gets a day's puzzle from the website, and does what a login needs, with the phone's own networking and sheets.

use crate::account::{Apple, Phone, Request, Sheet};
use crate::dates;
use crate::shelf::Answer;
use std::ffi::{CString, c_char, c_int, c_long, c_ulong, c_void};
use std::sync::mpsc::channel;

/// The game on the web, which also has the puzzles.
pub const SITE: &str = "https://drsullivan13.github.io/lgtm/";

type Done = Box<dyn FnOnce(c_long, &[u8]) + Send>;
type Answered = extern "C" fn(*mut c_void, c_long, *const c_void, c_ulong);

unsafe extern "C" {
    fn lgtm_call(method: *const c_char, url: *const c_char, headers: *const *const c_char, count: c_int, body: *const c_char, follow: c_int, context: *mut c_void, done: Answered);
    fn lgtm_page(url: *const c_char, scheme: *const c_char, context: *mut c_void, done: Answered);
    fn lgtm_apple(nonce: *const c_char, context: *mut c_void, done: Answered);
}

fn c(t: &str) -> CString { CString::new(t).unwrap_or_default() }
/// `answered` takes the box back.
fn boxed(done: impl FnOnce(c_long, &[u8]) + Send + 'static) -> *mut c_void {
    let done: Box<Done> = Box::new(Box::new(done));
    Box::into_raw(done).cast()
}

extern "C" fn answered(context: *mut c_void, status: c_long, bytes: *const c_void, length: c_ulong) {
    // SAFETY: this is the box from `boxed`, which comes back exactly once, and the bytes stay valid until this returns.
    let (done, bytes) = unsafe {
        let bytes: &[u8] = if bytes.is_null() { &[] } else { std::slice::from_raw_parts(bytes.cast(), length as usize) };
        (Box::from_raw(context.cast::<Done>()), bytes)
    };
    done(status, bytes);
}

/// Calls `done` once, on another thread. The status is 0 if there was no answer.
/// Without `follow`, an answer that leads elsewhere gives that address.
fn call(request: &Request, follow: bool, done: impl FnOnce(c_long, &[u8]) + Send + 'static) {
    let headers: Vec<_> = request.headers.iter().flat_map(|(name, value)| [c(name), c(value)]).collect();
    let pointers: Vec<_> = headers.iter().map(|h| h.as_ptr()).collect();
    let body = request.body.as_deref().map(c);
    // SAFETY: `net.m` copies every text before it returns, and gives the box back exactly once.
    unsafe {
        lgtm_call(c(request.method).as_ptr(), c(request.url).as_ptr(), pointers.as_ptr(), request.headers.len() as c_int,
            body.as_ref().map_or(std::ptr::null(), |b| b.as_ptr()), c_int::from(follow), boxed(done), answered);
    }
}

/// Calls `done` once, on another thread.
pub fn puzzle(day: u32, done: impl FnOnce(Answer) + Send + 'static) {
    let url = format!("{}daily/{}.json", site(), dates::iso(day));
    call(&Request { method: "GET", url: &url, headers: vec![], body: None }, true, move |status, bytes| done(match status {
        404 => Answer::Missing,
        200..300 => std::str::from_utf8(bytes).map_or(Answer::Failed, |t| Answer::File(t.to_owned())),
        _ => Answer::Failed,
    }));
}

/// Debug builds can use a copy of the site on this computer.
fn site() -> String {
    #[cfg(debug_assertions)]
    if let Ok(site) = std::env::var("LGTM_SITE") { return site }
    SITE.to_owned()
}

/// The real phone, for logging in. It waits, so it's never used on the main thread.
pub struct ThisPhone;

/// Shows a sheet and waits until it's gone: 1 is done, 0 is cancelled, and anything else failed.
fn sheet(show: impl FnOnce(*mut c_void)) -> Sheet<String> {
    let (send, answer) = channel();
    show(boxed(move |status, bytes| { let _ = send.send((status, String::from_utf8_lossy(bytes).into_owned())); }));
    match answer.recv() { Ok((1, text)) => Sheet::Done(text), Ok((0, _)) => Sheet::Cancelled, _ => Sheet::Failed }
}

impl Phone for ThisPhone {
    fn call(&self, request: &Request) -> Option<(u16, String)> {
        let (send, answer) = channel();
        call(request, true, move |status, bytes| { let _ = send.send((status, String::from_utf8_lossy(bytes).into_owned())); });
        answer.recv().ok().and_then(|(status, text)| Some((u16::try_from(status).ok().filter(|s| *s > 0)?, text)))
    }
    fn lead(&self, url: &str) -> Option<String> {
        let (send, answer) = channel();
        call(&Request { method: "GET", url, headers: vec![], body: None }, false, move |status, bytes| { let _ = send.send((status, String::from_utf8_lossy(bytes).into_owned())); });
        answer.recv().ok().and_then(|(status, to)| (300..400).contains(&status).then_some(to))
    }
    fn page(&self, url: &str, scheme: &str) -> Sheet<String> {
        // SAFETY: as in `call`.
        sheet(|context| unsafe { lgtm_page(c(url).as_ptr(), c(scheme).as_ptr(), context, answered) })
    }
    fn apple(&self, nonce: &str) -> Sheet<Apple> {
        // SAFETY: as in `call`.
        match sheet(|context| unsafe { lgtm_apple(c(nonce).as_ptr(), context, answered) }) {
            Sheet::Done(both) => both.split_once('\n').map_or(Sheet::Failed, |(token, code)| Sheet::Done(Apple { token: token.to_owned(), code: code.to_owned() })),
            Sheet::Cancelled => Sheet::Cancelled,
            Sheet::Failed => Sheet::Failed,
        }
    }
}
