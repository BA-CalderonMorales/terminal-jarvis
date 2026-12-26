//! SettingsRun: thin raw-mode loop around `SettingsPanel`, sharing
//! `flags::resolve_all` and `flags::save` with CLI `settings`. Falls back to
//! the CLI output outside a framed terminal.

#[path = "settings_panel.rs"]
mod panel;
use super::super::viewport_chrome::ViewportState;
use super::super::{fleet, session};
use crate::cli::args;
use crate::contracts::Harness;
use crate::flags;
use crate::tui::input::{read_key, Indicator, Key};
use crate::tui::screen::{frame, parked, size, visible_width};
use panel::{SettingsPanel, Step, HINT};
use std::io::Write;
use std::path::Path;

pub fn open(
    out: &mut dyn Write,
    options: &args::Options,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
) {
    let run_cli = |out: &mut dyn Write| {
        session::run(
            out,
            args::Action::Settings(Vec::new()),
            options,
            harnesses,
            catalog_root,
            state_home,
        );
    };
    if !crate::tui::screen::active() {
        return run_cli(out);
    }
    let rows = match flags::resolve_all(state_home) {
        Ok(rows) => rows,
        Err(msg) => return drop(writeln!(out, "{msg}")),
    };
    let Some(_raw) = crate::tui::term::enable_raw() else {
        return run_cli(out);
    };
    let indicator = Indicator {
        active: fleet::active(state_home).unwrap_or_else(|| "none".into()),
        debug: false,
    };
    let chrome = ViewportState::collect(&indicator, harnesses, catalog_root, state_home);
    let mut panel = SettingsPanel::new(rows);
    loop {
        let size = size();
        let body = panel.window(size.inner_cols(), size.body_rows());
        let mut draft = chrome.base_draft(HINT, &body, false);
        draft.prompt = if options.dry_run {
            "settings (dry-run)> "
        } else {
            "settings> "
        }
        .into();
        let cells = visible_width(&draft.prompt) + 1;
        print!("{}", parked(frame(size, &draft), size, cells));
        std::io::stdout().flush().ok();
        let (name, value) = match panel.step(read_key().unwrap_or(Key::Dead)) {
            Step::Continue => continue,
            Step::Close => {
                if panel.changed {
                    let _ = write!(out, "{}", panel.lines(size.inner_cols()).join("\n"));
                }
                return;
            }
            Step::Toggle { name, on } => (name, Some(on)),
            Step::Reset { name } => (name, None),
        };
        let verb = match value {
            Some(true) => "on",
            Some(false) => "off",
            None => "reset to default",
        };
        if options.dry_run {
            panel.notice = format!("dry-run: would set {name} -> {verb} (not saved)");
            continue;
        }
        match flags::save(state_home, &name, value) {
            Ok(()) => {
                panel.changed = true;
                if let Ok(next) = flags::resolve_all(state_home) {
                    panel.update_rows(next);
                }
                panel.notice = format!("{name} -> {verb}");
            }
            Err(cause) => panel.notice = format!("could not save {name}: {cause}"),
        }
    }
}
