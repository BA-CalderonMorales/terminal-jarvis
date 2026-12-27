//! Session: brackets a suspended-screen child run with a dim chapter header
//! and elapsed recap; all frame bytes flow through the caller's sink.

use crate::cli::{args, dispatch, style};
use crate::contracts::Harness;
use args::{Action, Options};
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

pub fn run(
    out: &mut dyn Write,
    action: Action,
    options: &Options,
    hs: &[Harness],
    root: &Path,
    home: &Path,
) -> bool {
    match action {
        Action::Run(_) | Action::Direct { .. } | Action::Uninstall(Some(_)) => {
            frame(out, action, options, hs, root, home)
        }
        other => super::canonical::run(out, other, options, hs, root, home),
    }
}

fn frame(
    out: &mut dyn Write,
    action: Action,
    options: &Options,
    hs: &[Harness],
    root: &Path,
    home: &Path,
) -> bool {
    let started = Instant::now();
    let label = command_label(&action);
    let _ = writeln!(out, "{}", style::dim(chapter(&label).as_str()));
    let suspended = match crate::tui::screen::suspend() {
        Ok(was) => was,
        Err(msg) => {
            let _ = writeln!(out, "{}", style::error(msg));
            return false;
        }
    };
    crate::tui::sigint::child_running(true);
    let outcome = dispatch(action, options, hs, root, home);
    crate::tui::screen::resume(suspended);
    crate::tui::sigint::child_running(false);
    match &outcome {
        Ok((_, body)) if !body.is_empty() => {
            let _ = out.write_all(body.as_bytes());
            if !body.ends_with('\n') {
                let _ = out.write_all(b"\n");
            }
        }
        Err(message) => {
            let _ = writeln!(out, "{}", style::error(message));
        }
        _ => {}
    }
    let code = outcome.as_ref().map(|(code, _)| *code).ok();
    let tail = style::dim(recap(&label, code, started.elapsed()).as_str());
    let _ = writeln!(out, "{tail}");
    false
}

fn command_label(action: &Action) -> String {
    match action {
        Action::Run(w) if w.is_empty() => "run".to_string(),
        Action::Run(w) => format!("run {}", w.join(" ")),
        Action::Direct { harness, extra } if extra.is_empty() => harness.clone(),
        Action::Direct { harness, extra } => format!("{harness} {}", extra.join(" ")),
        Action::Install(Some(n)) => format!("install {n}"),
        Action::Update(Some(n)) => format!("update {n}"),
        _ => "action".to_string(),
    }
}

pub fn chapter(label: &str) -> String {
    format!("── {label} ──")
}

pub fn recap(label: &str, code: Option<i32>, elapsed: Duration) -> String {
    let verdict = match code {
        Some(0) => "exited 0".to_string(),
        Some(actual) => format!("exited {actual}"),
        None => "failed".to_string(),
    };
    format!(
        "── {label} {verdict} · {} ──",
        super::verdict::human(elapsed)
    )
}

#[cfg(test)]
#[path = "../tests/session.rs"]
mod tests;
