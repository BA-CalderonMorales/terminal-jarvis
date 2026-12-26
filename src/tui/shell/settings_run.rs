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
    if !crate::tui::screen::active() {
        session::run(
            out,
            args::Action::Settings(Vec::new()),
            options,
            harnesses,
            catalog_root,
            state_home,
        );
        return;
    }
    let rows = match flags::resolve_all(state_home) {
        Ok(rows) => rows,
        Err(message) => {
            let _ = writeln!(out, "{message}");
            return;
        }
    };
    let Some(_raw) = crate::tui::term::enable_raw() else {
        session::run(
            out,
            args::Action::Settings(Vec::new()),
            options,
            harnesses,
            catalog_root,
            state_home,
        );
        return;
    };
    let active = fleet::active(state_home).unwrap_or_else(|| "none".to_string());
    let indicator = Indicator {
        active,
        debug: false,
    };
    let chrome = ViewportState::collect(&indicator, harnesses, catalog_root, state_home);
    let mut panel = SettingsPanel::new(rows);
    loop {
        let size = size();
        let body = panel.lines(size.inner_cols());
        let mut draft = chrome.base_draft(HINT, &body, false);
        draft.offset = panel.offset(body.len(), size.body_rows());
        draft.prompt = "settings> ".to_string();
        let cells = visible_width(&draft.prompt) + 1;
        print!("{}", parked(frame(size, &draft), size, cells));
        std::io::stdout().flush().ok();
        let change = match panel.step(read_key().unwrap_or(Key::Dead)) {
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
        match flags::save(state_home, &change.0, change.1) {
            Ok(()) => {
                panel.changed = true;
                if let Ok(next) = flags::resolve_all(state_home) {
                    panel.update_rows(next);
                }
                let verb = match change.1 {
                    Some(true) => "on",
                    Some(false) => "off",
                    None => "reset to default",
                };
                panel.notice = format!("{} -> {verb}", change.0);
            }
            Err(cause) => panel.notice = format!("could not save {}: {cause}", change.0),
        }
    }
}
