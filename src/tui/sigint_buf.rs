//! SigintBuf: double-buffered async-signal-safe prompt prefix store.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub const MAX_PREFIX: usize = 256;
pub const MAX_NAME_BYTES: usize = 64;
static mut PREFIX_BUF: [[u8; MAX_PREFIX]; 2] = [[0; MAX_PREFIX]; 2];
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static READING: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
static WRITE_LOCK: Mutex<()> = Mutex::new(());

pub fn shorten_name(name: &str) -> String {
    if name.len() <= MAX_NAME_BYTES {
        return name.to_string();
    }
    let mut end = 0;
    for (idx, ch) in name.char_indices() {
        if idx + ch.len_utf8() > MAX_NAME_BYTES.saturating_sub('…'.len_utf8()) {
            break;
        }
        end = idx + ch.len_utf8();
    }
    format!("{}…", &name[..end])
}

pub fn remember_prefix(prefix: &str) {
    let bytes = prefix.as_bytes();
    if bytes.len() > MAX_PREFIX {
        return;
    }
    let _guard = WRITE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let cur = ACTIVE.load(Ordering::SeqCst);
    let next = 1 - ((cur >> 9) & 1);
    while READING[next].load(Ordering::SeqCst) != 0 {
        std::hint::spin_loop();
    }
    unsafe {
        std::ptr::copy_nonoverlapping(
            bytes.as_ptr(),
            std::ptr::addr_of_mut!(PREFIX_BUF[next]).cast(),
            bytes.len(),
        );
    }
    let gen = (cur >> 10).wrapping_add(1);
    ACTIVE.store((gen << 10) | (next << 9) | bytes.len(), Ordering::SeqCst);
}

#[cfg(unix)]
pub(super) unsafe fn write_active(
    write_fn: unsafe extern "C" fn(i32, *const std::ffi::c_void, usize) -> isize,
) {
    let packed = ACTIVE.load(Ordering::SeqCst);
    let len = packed & 0x1ff;
    if len == 0 {
        return;
    }
    let slot = (packed >> 9) & 1;
    READING[slot].fetch_add(1, Ordering::SeqCst);
    if ACTIVE.load(Ordering::SeqCst) == packed {
        let _ = write_fn(1, std::ptr::addr_of!(PREFIX_BUF[slot]).cast(), len);
    }
    READING[slot].fetch_sub(1, Ordering::SeqCst);
}
