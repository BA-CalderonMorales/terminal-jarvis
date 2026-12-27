//! SettingsRun: raw-mode loop around `SettingsPanel`, sharing `flags::resolve_all`
//! and `flags::save` with CLI `settings` and supporting live `t` theme preview.

#[path = "settings_panel.rs"]
mod panel;
use super::super::viewport_chrome::ViewportState;
use super::super::{fleet, session};
use crate::cli::args;
use crate::contracts::Harness;
use crate::flags;
use crate::tui::input::{read_key, Indicator, Key};
use crate::tui::screen::{
    cycle_theme, emit, frame, paint, parked, size, visible_width, Align, Role,
};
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
    let fallback = |out: &mut dyn Write| {
        let act = args::Action::Settings(Vec::new());
        session::run(out, act, options, harnesses, catalog_root, state_home);
    };
    if !crate::tui::screen::active() {
        return fallback(out);
    }
    let rows = match flags::resolve_all(state_home) {
        Ok(rows) => rows,
        Err(msg) => return drop(writeln!(out, "{msg}")),
    };
    let Some(_raw) = crate::tui::term::enable_raw() else {
        return fallback(out);
    };
    let active = fleet::active(state_home).unwrap_or_else(|| "none".into());
    let ind = Indicator {
        active,
        debug: false,
    };
    let mut chrome = ViewportState::collect(&ind, harnesses, catalog_root, state_home);
    let mut panel = SettingsPanel::new(rows);
    loop {
        let sz = size();
        let body = panel.window(sz.inner_cols(), sz.body_rows());
        let mut draft = chrome.base_draft("Settings", HINT, &body, Align::Center);
        let left = if options.dry_run {
            "SETTINGS · DRY-RUN"
        } else {
            "SETTINGS"
        };
        draft.composer_left = paint(Role::Accent2, left);
        draft.composer_right = paint(Role::Accent2, "FLAGS & LABS");
        draft.composer_role = Role::Accent2;
        draft.prompt = format!(
            "{} {} ",
            paint(Role::Accent2, "▎"),
            paint(Role::Accent2, "settings>")
        );
        let cells = visible_width(&draft.prompt) + 1;
        emit(&parked(frame(sz, &draft), sz, cells));
        match panel.step(read_key().unwrap_or(Key::Dead)) {
            Step::Continue => {}
            Step::CycleTheme => {
                let next = cycle_theme();
                chrome = ViewportState::collect(&ind, harnesses, catalog_root, state_home);
                panel.notice = format!("theme -> {next}");
            }
            Step::Close => {
                if panel.changed {
                    let _ = write!(out, "{}", panel.lines(sz.inner_cols()).join("\n"));
                }
                return;
            }
            Step::Toggle { name, on } => {
                panel.apply_save(state_home, &name, Some(on), options.dry_run)
            }
            Step::Reset { name } => panel.apply_save(state_home, &name, None, options.dry_run),
        }
    }
}
