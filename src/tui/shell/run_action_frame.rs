//! RunActionFrame: viewport-native themed renderers for `show`, `plan`,
//! `graveyard`, `use`, and diagnostic commands (`gate`, `auth`, `config`,
//! `cache`, `security`, `current`).

use crate::cli::args::{Action, Options};
use crate::contracts::Harness;
use crate::tui::screen::{paint, Role};
use std::io::Write;
use std::path::Path;

pub(super) fn dispatch(
    out: &mut dyn Write,
    action: Action,
    options: &Options,
    hs: &[Harness],
    root: &Path,
    home: &Path,
) -> bool {
    let inner = crate::tui::screen::size().inner_cols();
    match action {
        Action::Show(ref n) => write_card(out, super::super::cards::show(n.as_deref(), hs, home)),
        Action::Plan {
            ref harness,
            capability,
        } => {
            write_card(
                out,
                super::super::cards::plan(harness.as_deref(), capability, hs, home),
            );
        }
        Action::Graveyard => drop(write!(
            out,
            "{}",
            super::super::cards_extra::graveyard(hs, inner)
        )),
        Action::Use(ref name) => use_in_frame(out, name, hs, root, home, inner),
        a @ (Action::Current
        | Action::Gate(_)
        | Action::Security(_)
        | Action::Auth(_)
        | Action::Config(_)
        | Action::Cache(_)
        | Action::Version { .. }
        | Action::SelfUpdate { dry_run: true }) => {
            let title = super::super::cards_extra::panel_title(&a);
            let mut buf = Vec::new();
            super::super::session::run(&mut buf, a, options, hs, root, home);
            let raw = String::from_utf8_lossy(&buf);
            let panel = super::super::cards_extra::styled_panel(title, &raw, inner);
            let _ = write!(out, "{panel}");
        }
        action => {
            let s = super::super::session::run(out, action, options, hs, root, home);
            super::super::fleet::invalidate();
            return s;
        }
    }
    false
}

fn use_in_frame(
    out: &mut dyn Write,
    name: &str,
    hs: &[Harness],
    root: &Path,
    home: &Path,
    inner: usize,
) {
    if !hs.iter().any(|h| h.name == name) {
        let _ = writeln!(
            out,
            "{}",
            paint(Role::Err, &format!("unknown harness '{name}'"))
        );
        return;
    }
    if let Err(e) = crate::context::save(home, name) {
        let _ = writeln!(out, "{}", paint(Role::Err, &e.to_string()));
        return;
    }
    super::super::fleet::invalidate();
    let msg = format!("✓ active harness → {name}");
    let body = super::super::home_view::render_with_notice(hs, root, home, inner, Some(&msg));
    let _ = write!(out, "{}", body.join("\n"));
}

fn write_card(out: &mut dyn Write, result: Result<String, String>) {
    match result {
        Ok(card) => drop(write!(out, "{card}")),
        Err(msg) => drop(writeln!(out, "{}", paint(Role::Err, &msg))),
    }
}
