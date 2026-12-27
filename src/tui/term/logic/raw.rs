//! Raw: re-entrant raw-mode guard backed by a single saved `stty` state so
//! view and overlay transitions never fork `stty` or flash cooked mode, while
//! child runs cleanly suspend/restore cooked mode via `suspend()`/`resume()`.

use std::fs::File;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

static DEPTH: AtomicUsize = AtomicUsize::new(0);
static SUSPENDED: AtomicBool = AtomicBool::new(false);
static SAVED: Mutex<Option<String>> = Mutex::new(None);

/// Reference-counted raw-mode token; restores cooked mode when the outermost
/// guard drops.
pub struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        if DEPTH.fetch_sub(1, Ordering::AcqRel) == 1 {
            let saved = SAVED.lock().ok().and_then(|mut g| g.take());
            if !SUSPENDED.swap(false, Ordering::AcqRel) {
                if let Some(state) = saved {
                    stty(&[&state]);
                }
            }
        }
    }
}

/// Enters raw mode (or bumps depth with zero syscalls if already raw).
pub fn enable() -> Option<Guard> {
    if DEPTH.load(Ordering::Acquire) > 0 {
        if SUSPENDED.swap(false, Ordering::AcqRel) && stty(&["raw", "-echo"]).is_none() {
            SUSPENDED.store(true, Ordering::Release);
            return None;
        }
        DEPTH.fetch_add(1, Ordering::AcqRel);
        return Some(Guard);
    }
    let saved = stty(&["-g"])?.trim().to_string();
    if saved.is_empty() || stty(&["raw", "-echo"]).is_none() {
        return None;
    }
    if let Ok(mut slot) = SAVED.lock() {
        *slot = Some(saved);
    }
    SUSPENDED.store(false, Ordering::Release);
    DEPTH.store(1, Ordering::Release);
    Some(Guard)
}

/// Temporarily restores cooked mode for an external child process or chat mode.
/// Returns `false` if `stty` fails to restore cooked mode.
pub fn suspend() -> bool {
    if DEPTH.load(Ordering::Acquire) == 0 || SUSPENDED.load(Ordering::Acquire) {
        return true;
    }
    let ok = SAVED
        .lock()
        .ok()
        .and_then(|guard| guard.as_deref().and_then(|state| stty(&[state])))
        .is_some();
    if ok {
        SUSPENDED.store(true, Ordering::Release);
    }
    ok
}

/// Re-applies raw mode after a child process returns to the viewport.
/// Retains `SUSPENDED` on failure so the next `enable()` retries or falls back.
pub fn resume() {
    if DEPTH.load(Ordering::Acquire) == 0 || !SUSPENDED.load(Ordering::Acquire) {
        return;
    }
    if stty(&["raw", "-echo"]).is_some() {
        SUSPENDED.store(false, Ordering::Release);
    }
}

fn stty(args: &[&str]) -> Option<String> {
    let tty = File::open("/dev/tty").ok()?;
    let out = Command::new("stty")
        .args(args)
        .stdin(Stdio::from(tty))
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).to_string())
}
