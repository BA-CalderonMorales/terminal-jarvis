use super::error;
use crate::context::{self, Session};
use crate::contracts::Harness;
use std::path::Path;

#[cfg(test)]
#[path = "../tests/dispatch_support_test.rs"]
mod tests;

pub fn session(home: &Path) -> error::Result<Option<Session>> {
    context::load(home).map_err(session_error)
}
pub fn session_error(cause: impl std::fmt::Display) -> error::Failure {
    error::Failure::state(
        "session_invalid",
        cause.to_string(),
        "repair or remove the Terminal Jarvis session file",
    )
}
pub fn session_write_error(cause: impl std::fmt::Display) -> error::Failure {
    error::Failure::state(
        "session_unwritable",
        cause.to_string(),
        "check your Terminal Jarvis home directory (TERMINAL_JARVIS_HOME overrides it) permissions and disk space, then retry",
    )
}

pub fn selected_name(explicit: Option<String>, home: &Path) -> error::Result<String> {
    explicit.map_or_else(
        || {
            session(home)?
                .map(|value| value.active_harness)
                .ok_or_else(|| {
                    error::Failure::state(
                        "active_harness_missing",
                        "no active harness is selected",
                        "run `terminal-jarvis use <harness>` or pass a harness",
                    )
                })
        },
        Ok,
    )
}

pub fn find<'a>(harnesses: &'a [Harness], name: &str) -> error::Result<&'a Harness> {
    harnesses.iter().find(|h| h.name == name).ok_or_else(|| {
        let hint = suggest(harnesses, name)
            .map(|g| format!("did you mean `{g}`? run `terminal-jarvis list`"))
            .unwrap_or_else(|| "run `terminal-jarvis list`".into());
        error::Failure::unavailable("harness_unknown", format!("unknown harness '{name}'"), hint)
    })
}

pub fn suggest<'a>(harnesses: &'a [Harness], input: &str) -> Option<&'a str> {
    let needle = input.to_ascii_lowercase();
    if needle.is_empty() {
        return None;
    }
    harnesses
        .iter()
        .filter_map(|h| {
            let c = h.name.to_ascii_lowercase();
            let d = dist(&needle, &c);
            let s = if c.starts_with(&needle) || needle.starts_with(&c) {
                d.min(1)
            } else {
                d
            };
            (s <= 2).then_some((s, h.name.as_str()))
        })
        .min_by_key(|(s, n)| (*s, *n))
        .map(|(_, n)| n)
}

fn dist(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (mut prev, mut curr) = ((0..=b.len()).collect::<Vec<_>>(), vec![0; b.len() + 1]);
    for (i, &ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let step = (prev[j + 1] + 1).min(curr[j] + 1);
            curr[j + 1] = step.min(prev[j] + usize::from(ca != cb));
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

pub fn state_error(msg: String) -> error::Failure {
    error::Failure::state(
        "state_invalid",
        msg,
        "run `terminal-jarvis check --verbose`",
    )
}

pub fn unavailable_error(msg: String) -> error::Failure {
    error::Failure::unavailable("unavailable", msg, "run `terminal-jarvis check`")
}
