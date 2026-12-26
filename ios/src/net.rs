//! Gets a day's puzzle from the website, with the phone's own networking.

use crate::dates;
use crate::shelf::Answer;
use std::ffi::{CString, c_char, c_long, c_ulong, c_void};

/// The game on the web, which also has the puzzles.
pub const SITE: &str = "https://drsullivan13.github.io/lgtm/";

type Done = Box<dyn FnOnce(Answer) + Send>;

unsafe extern "C" {
    fn lgtm_get(url: *const c_char, context: *mut c_void, done: extern "C" fn(*mut c_void, c_long, *const c_void, c_ulong));
}

/// Calls `done` once, on another thread.
pub fn puzzle(day: u32, done: impl FnOnce(Answer) + Send + 'static) {
    let site = site();
    let url = CString::new(format!("{site}daily/{}.json", dates::iso(day))).expect("the address has no zero bytes");
    let done: Box<Done> = Box::new(Box::new(done));
    // SAFETY: `net.m` copies the address before it returns, and gives the box back to `answered` exactly once.
    unsafe { lgtm_get(url.as_ptr(), Box::into_raw(done).cast(), answered) }
}

extern "C" fn answered(context: *mut c_void, status: c_long, bytes: *const c_void, length: c_ulong) {
    // SAFETY: this is the box from `puzzle`, and the bytes stay valid until this returns.
    let (done, bytes) = unsafe {
        let bytes: &[u8] = if bytes.is_null() { &[] } else { std::slice::from_raw_parts(bytes.cast(), length as usize) };
        (Box::from_raw(context.cast::<Done>()), bytes)
    };
    done(match status {
        404 => Answer::Missing,
        200..300 => std::str::from_utf8(bytes).map_or(Answer::Failed, |t| Answer::File(t.to_owned())),
        _ => Answer::Failed,
    });
}

/// Debug builds can use a copy of the site on this computer.
fn site() -> String {
    #[cfg(debug_assertions)]
    if let Ok(site) = std::env::var("LGTM_SITE") { return site }
    SITE.to_owned()
}
