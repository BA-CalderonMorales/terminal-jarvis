//! RunAction: viewport-themed cards, overlays, auto-install fallback, and dispatch.

#[path = "run_action_frame.rs"]
mod framed_view;
#[path = "settings_run.rs"]
mod settings_run;

use crate::cli::args;
use crate::contracts::Harness;
use crate::tui::screen::{paint, Role};
use std::io::Write;
use std::path::Path;

fn missing_target(action: &args::Action, harnesses: &[Harness]) -> Option<String> {
    let name = match action {
        args::Action::Direct { harness, .. } => Some(harness.clone()),
        args::Action::Run(words) => words.first().cloned(),
        _ => None,
    }?;
    let harness = harnesses.iter().find(|h| h.name == name)?;
    (!crate::security::command_on_path(&harness.binary)).then(|| harness.name.clone())
}

pub fn run(
    out: &mut dyn Write,
    action: args::Action,
    options: &args::Options,
    harnesses: &[Harness],
    root: &Path,
    home: &Path,
) -> bool {
    if let Some(name) = missing_target(&action, harnesses) {
        let h = harnesses.iter().find(|h| h.name == name).unwrap();
        let msg = format!(
            "{} isn't installed yet -- setting it up now (gated).",
            h.display
        );
        let _ = writeln!(out, "{}", paint(Role::Dim, &msg));
        let inst = super::session::run(
            out,
            args::Action::Install(Some(name)),
            options,
            harnesses,
            root,
            home,
        );
        super::fleet::invalidate();
        if !crate::security::command_on_path(&h.binary) {
            let err = format!("error: {} still isn't on PATH after install.", h.binary);
            let _ = writeln!(out, "{}\n", paint(Role::Err, &err));
            return inst;
        }
        let _ = writeln!(out, "{}", paint(Role::Dim, "installed -- resuming."));
    }
    let framed = crate::tui::screen::active();
    match action {
        args::Action::List => super::picker::listing(out, options, harnesses, root, home, None),
        args::Action::Check => {
            let _ = write!(out, "{}", super::status::render(harnesses, root, home));
            false
        }
        args::Action::Settings(ref words) if words.is_empty() || words.as_slice() == ["list"] => {
            settings_run::open(out, options, harnesses, root, home);
            false
        }
        action if framed => framed_view::dispatch(out, action, options, harnesses, root, home),
        action => {
            let s = super::session::run(out, action, options, harnesses, root, home);
            super::fleet::invalidate();
            s
        }
    }
}
