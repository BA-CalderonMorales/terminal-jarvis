//! Sigint: scoped SIGINT handling with a fixed async-signal-safe prefix buffer.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static CHILD_RUNNING: AtomicBool = AtomicBool::new(false);
#[cfg(unix)]
static ANSI: AtomicBool = AtomicBool::new(false);
const MAX_PREFIX: usize = 256;
static mut PREFIX_BUF: [u8; MAX_PREFIX] = [0; MAX_PREFIX];
static PREFIX_LEN: AtomicUsize = AtomicUsize::new(0);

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

pub fn remember_prefix(prefix: &str) {
    let bytes = prefix.as_bytes();
    let len = bytes.len().min(MAX_PREFIX);
    PREFIX_LEN.store(0, Ordering::Release);
    unsafe {
        std::ptr::copy_nonoverlapping(
            bytes.as_ptr(),
            std::ptr::addr_of_mut!(PREFIX_BUF).cast(),
            len,
        );
    }
    PREFIX_LEN.store(len, Ordering::Release);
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
    let len = PREFIX_LEN.load(Ordering::Acquire);
    if len > 0 {
        let _ = unsafe { raw_write(1, std::ptr::addr_of!(PREFIX_BUF).cast(), len) };
    }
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
