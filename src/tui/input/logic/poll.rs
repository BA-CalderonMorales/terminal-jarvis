//! Shared decoded-key queue. Once a conversation spawns the watcher thread, it
//! is the sole stdin reader; consumers wake on the condvar instead of sleeping.

use super::Key;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

static WATCHER: AtomicBool = AtomicBool::new(false);
static PARKED: Mutex<VecDeque<Key>> = Mutex::new(VecDeque::new());
static READY: Condvar = Condvar::new();

fn lock() -> std::sync::MutexGuard<'static, VecDeque<Key>> {
    PARKED.lock().unwrap_or_else(|e| e.into_inner())
}
fn park(key: Key) {
    lock().push_back(key);
    READY.notify_all();
}
pub fn take() -> Option<Key> {
    lock().pop_front()
}
pub fn drained() -> Vec<Key> {
    lock().drain(..).collect()
}
pub fn watcher_active() -> bool {
    WATCHER.load(Ordering::Acquire)
}

/// Spawns the sole stdin reader once; on EOF it retires and parks `Key::Dead`.
pub fn spawn_watcher() {
    if WATCHER.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::spawn(|| {
        while let Some(key) = super::keys::read_stdin_key() {
            park(key);
        }
        WATCHER.store(false, Ordering::Release);
        park(Key::Dead);
    });
}

/// Blocks via condvar until a key arrives, a resize lands, or `TICK` elapses.
pub fn wait() -> Option<Key> {
    let mut parked = lock();
    loop {
        if let Some(key) = parked.pop_front() {
            return Some(key);
        }
        if crate::tui::resize::take() {
            return Some(Key::Resized);
        }
        if !watcher_active() {
            drop(parked);
            return super::keys::read_stdin_key();
        }
        parked = READY
            .wait_timeout(parked, super::readiness::TICK)
            .unwrap_or_else(|e| e.into_inner())
            .0;
    }
}

/// Bounded `wait`: `None` when silence outlasts `timeout`.
pub(crate) fn wait_for(timeout: Duration) -> Option<Key> {
    let deadline = Instant::now() + timeout;
    let mut parked = lock();
    loop {
        if let Some(key) = parked.pop_front() {
            return Some(key);
        }
        let now = Instant::now();
        if !watcher_active() || now >= deadline {
            return None;
        }
        parked = READY
            .wait_timeout(parked, deadline - now)
            .unwrap_or_else(|e| e.into_inner())
            .0;
    }
}

#[cfg(test)]
#[path = "../../tests/poll.rs"]
mod tests;
