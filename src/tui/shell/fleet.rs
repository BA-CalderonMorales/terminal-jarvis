//! Fleet: the one reading of fleet truth the tui repeats -- which harness is
//! active and which are ready -- with a short TTL memo keyed on paths + PATH so
//! view transitions never re-stat 25 binaries twice per command.

use crate::contracts::Harness;
use crate::{context, diagnostics};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_millis(1500);

struct Cached {
    key: (PathBuf, PathBuf, String, usize, String),
    at: Instant,
    names: BTreeSet<String>,
    count: usize,
}

static MEMO: Mutex<Option<Cached>> = Mutex::new(None);

pub fn invalidate() {
    if let Ok(mut guard) = MEMO.lock() {
        *guard = None;
    }
}

pub fn active(state_home: &Path) -> Option<String> {
    context::load(state_home)
        .ok()
        .flatten()
        .map(|session| session.active_harness)
}

pub fn ready(harnesses: &[Harness], catalog_root: &Path, state_home: &Path) -> BTreeSet<String> {
    readiness(harnesses, catalog_root, state_home).0
}

pub fn readiness(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
) -> (BTreeSet<String>, usize) {
    let key = (
        catalog_root.to_path_buf(),
        state_home.to_path_buf(),
        std::env::var("PATH").unwrap_or_default(),
        harnesses.len(),
        harnesses
            .first()
            .map(|h| h.name.clone())
            .unwrap_or_default(),
    );
    if let Ok(guard) = MEMO.lock() {
        if let Some(hit) = guard.as_ref() {
            if hit.key == key && hit.at.elapsed() < CACHE_TTL {
                return (hit.names.clone(), hit.count);
            }
        }
    }
    let mut runtime = diagnostics::RuntimeInput::local(false, false, false, 100, "tui");
    runtime.probes = false;
    let input =
        diagnostics::DiagnosticInput::local(catalog_root, state_home, None, harnesses, runtime);
    let report = diagnostics::collect(&input);
    let names: BTreeSet<String> = report
        .records
        .iter()
        .filter(|record| record.key.ends_with(".readiness") && record.value == "ready")
        .filter_map(|record| record.key.strip_prefix("harness."))
        .map(|key| key.strip_suffix(".readiness").unwrap_or(key).to_string())
        .collect();
    let count = report.ready_harnesses;
    if let Ok(mut guard) = MEMO.lock() {
        *guard = Some(Cached {
            key,
            at: Instant::now(),
            names: names.clone(),
            count,
        });
    }
    (names, count)
}

#[cfg(test)]
#[path = "../tests/fleet.rs"]
mod tests;
