//! RunAction: viewport-themed cards, overlays, auto-install fallback, and session dispatch.

use crate::cli::args;
use crate::contracts::Harness;
use crate::tui::screen::{paint, Role};
use std::io::Write;
use std::path::Path;

#[path = "settings_run.rs"]
mod settings_run;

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
    catalog_root: &Path,
    state_home: &Path,
) -> bool {
    if let Some(name) = missing_target(&action, harnesses) {
        let harness = harnesses.iter().find(|h| h.name == name).unwrap();
        let msg = format!(
            "{} isn't installed yet -- setting it up now (gated as always).",
            harness.display
        );
        let _ = writeln!(out, "{}", paint(Role::Dim, &msg));
        let installed = super::session::run(
            out,
            args::Action::Install(Some(name)),
            options,
            harnesses,
            catalog_root,
            state_home,
        );
        if !crate::security::command_on_path(&harness.binary) {
            let err = format!(
                "error: {} still isn't on PATH after install; fix PATH and retry.",
                harness.binary
            );
            let _ = writeln!(out, "{}\n", paint(Role::Err, &err));
            return installed;
        }
        let _ = writeln!(out, "{}", paint(Role::Dim, "installed -- resuming."));
    }
    let framed = crate::tui::screen::active();
    match action {
        args::Action::List => {
            super::picker::listing(out, options, harnesses, catalog_root, state_home, None)
        }
        args::Action::Check => {
            let _ = write!(
                out,
                "{}",
                super::status::render(harnesses, catalog_root, state_home)
            );
            false
        }
        args::Action::Show(ref name) if framed => {
            write_card(
                out,
                super::cards::show(name.as_deref(), harnesses, state_home),
            );
            false
        }
        args::Action::Plan {
            ref harness,
            capability,
        } if framed => {
            let card = super::cards::plan(harness.as_deref(), capability, harnesses, state_home);
            write_card(out, card);
            false
        }
        args::Action::Settings(ref words) if words.is_empty() || words.as_slice() == ["list"] => {
            settings_run::open(out, options, harnesses, catalog_root, state_home);
            false
        }
        action => super::session::run(out, action, options, harnesses, catalog_root, state_home),
    }
}

fn write_card(out: &mut dyn Write, result: Result<String, String>) {
    match result {
        Ok(card) => {
            let _ = write!(out, "{card}");
        }
        Err(msg) => {
            let _ = writeln!(out, "{}", paint(Role::Err, &msg));
        }
    }
}
