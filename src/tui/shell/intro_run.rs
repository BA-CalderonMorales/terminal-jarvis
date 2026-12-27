//! IntroRun: plays the ~312ms startup animation once on viewport boot,
//! yielding immediately on any keypress or resize via `poll(2)` (0% CPU wait)
//! and guaranteeing cursor restoration on drop.

use super::{fleet, home_grid, home_hero as hero, viewport_chrome::ViewportState};
use crate::contracts::Harness;
use crate::tui::input::Indicator;
use crate::tui::screen::{emit_hidden, intro, size};
use std::io::Write;
use std::path::Path;
use std::time::Duration;

struct CursorGuard;
impl Drop for CursorGuard {
    fn drop(&mut self) {
        let mut out = std::io::stdout().lock();
        let _ = write!(out, "\x1b[?25h");
        let _ = out.flush();
    }
}

pub fn play(
    indicator: &Indicator,
    hint: &str,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
) {
    let sz = size();
    if !crate::tui::screen::active() || !intro::should_play(sz) {
        return;
    }
    let Some(_raw) = crate::tui::term::enable_raw() else {
        return;
    };
    let _cursor = CursorGuard;
    let width = sz.inner_cols();
    let chrome = ViewportState::collect(indicator, harnesses, catalog_root, state_home);
    let active = fleet::active(state_home);
    let (ready_set, ready_count) = fleet::readiness(harnesses, catalog_root, state_home);
    let today = crate::catalog::today_utc();
    let maintained = harnesses
        .iter()
        .filter(|h| h.retirement_adjective(&today).is_none())
        .count();
    let helm_pill = hero::helm_pill(active.as_deref(), harnesses, &ready_set, &today);
    let helm_detail = hero::helm_detail(active.as_deref(), harnesses, width);
    let gate = hero::gate_name(state_home);
    let fleet_rows = home_grid::fleet_block(harnesses, &ready_set, &today, width);
    let action_rows = home_grid::actions_block(width);
    let composer_left = chrome.composer_context();
    let input = intro::IntroInput {
        header: &chrome.header,
        cwd: &chrome.cwd,
        tagline: &chrome.tagline,
        composer_left: &composer_left,
        helm_pill: &helm_pill,
        helm_detail: &helm_detail,
        ready: ready_count,
        maintained,
        gate: gate.as_deref(),
        fleet_rows: &fleet_rows,
        action_rows: &action_rows,
        hint,
    };
    let dt = Duration::from_millis(intro::FRAME_MS);
    for step in 0..intro::FRAMES {
        emit_hidden(&intro::render_frame(step, sz, &input));
        if step + 1 < intro::FRAMES
            && (crate::tui::resize::take() || crate::tui::input::stdin_ready(dt))
        {
            break;
        }
    }
}
