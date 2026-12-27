//! Launch timing, only in builds with `--features timing` (see `time-launch.py`). Writes one line after the first frame, to
//! `timing.txt` in the app's temporary folder.

use rune::marks::{mark, marks};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

unsafe extern "C" {
    fn sysctl(name: *const i32, count: u32, old: *mut u8, size: *mut usize, new: *const u8, new_size: usize) -> i32;
}

/// When the system started this process. `kinfo_proc` begins with that time.
fn started() -> Duration {
    let mut info = [0u8; 1024];
    let mut size = info.len();
    let name = [1, 14, 1, std::process::id() as i32]; // CTL_KERN, KERN_PROC, KERN_PROC_PID
    let failed = unsafe { sysctl(name.as_ptr(), 4, info.as_mut_ptr(), &mut size, std::ptr::null(), 0) };
    assert!(failed == 0 && size >= 16, "the system didn't say when this process started");
    let secs = i64::from_ne_bytes(info[..8].try_into().unwrap());
    let micros = i32::from_ne_bytes(info[8..12].try_into().unwrap());
    Duration::from_secs(secs as u64) + Duration::from_micros(micros as u64)
}

/// Runs one step between two marks.
pub fn step<T>(names: (&'static str, &'static str), f: impl FnOnce() -> T) -> T {
    mark(names.0);
    let out = f();
    mark(names.1);
    out
}

/// Each step reached so far, in milliseconds after the process started.
pub fn report() {
    let now = (Instant::now(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap());
    let age = now.1.saturating_sub(started());
    let mut line = format!("timing started={}", started().as_millis());
    for (name, at) in marks() {
        let ms = (age.as_secs_f64() - now.0.saturating_duration_since(at).as_secs_f64()) * 1000.0;
        line += &format!(" {name}={ms:.1}");
    }
    line += &format!(" ready={:.1}\n", age.as_secs_f64() * 1000.0);
    std::fs::write(std::env::temp_dir().join("timing.txt"), line).expect("the temporary folder can be written");
}
