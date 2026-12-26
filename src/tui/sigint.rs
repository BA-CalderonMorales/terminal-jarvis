//! Sigint: scoped SIGINT handling with double-buffered async-signal-safe prefix.
#[path = "sigint_buf.rs"]
mod buf;
pub use buf::{remember_prefix, shorten_name};
#[cfg(test)]
use buf::{MAX_NAME_BYTES, MAX_PREFIX};
use std::sync::atomic::{AtomicBool, Ordering};

static CHILD_RUNNING: AtomicBool = AtomicBool::new(false);
#[cfg(unix)]
static ANSI: AtomicBool = AtomicBool::new(false);

pub fn child_running(running: bool) {
    CHILD_RUNNING.store(running, Ordering::Release);
}

pub fn guarded<T>(body: impl FnOnce() -> T) -> T {
    #[cfg(unix)]
    {
        ANSI.store(super::term::ansi_enabled(), Ordering::Relaxed);
        set_sigint(refresh as *const () as usize);
    }
    let _resize = super::resize::watch();
    let result = body();
    #[cfg(unix)]
    set_sigint(SIG_DFL);
    result
}

pub fn should_redraw(child_running: bool, ansi: bool) -> bool {
    !child_running && ansi
}

#[cfg(unix)]
extern "C" fn refresh(_signum: i32) {
    if CHILD_RUNNING.load(Ordering::Acquire) {
        if let Some(pid) = system_gate_pid() {
            let _ = unsafe { raw_kill(pid, 9) };
        }
        return;
    }
    if !should_redraw(false, ANSI.load(Ordering::Relaxed)) || crate::tui::screen::active() {
        return;
    }
    let _ = unsafe { raw_write(1, CORE_FRAME.as_ptr().cast(), CORE_FRAME.len()) };
    unsafe { buf::write_active(raw_write) };
}

#[cfg(unix)]
fn system_gate_pid() -> Option<i32> {
    let pid = crate::gates::active_child_pid();
    (pid > 0).then_some(pid)
}

#[cfg(any(unix, test))]
const CORE_FRAME: &[u8] = b"\r\x1b[2K";

#[cfg(unix)]
extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
    #[link_name = "write"]
    fn raw_write(fd: i32, buf: *const std::ffi::c_void, count: usize) -> isize;
    #[link_name = "kill"]
    fn raw_kill(pid: i32, signal: i32) -> i32;
}

#[cfg(unix)]
const SIGINT: i32 = 2;
#[cfg(unix)]
const SIG_DFL: usize = 0;

#[cfg(unix)]
fn set_sigint(handler: usize) {
    unsafe { signal(SIGINT, handler) };
}

#[cfg(test)]
#[path = "tests/sigint_test.rs"]
mod sigint_tests;
