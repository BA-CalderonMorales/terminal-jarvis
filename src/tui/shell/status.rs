//! Status: the tui's readiness dashboard and footer hint builder.

use crate::contracts::Harness;
use std::path::Path;

pub fn active_name(state_home: &Path) -> String {
    super::fleet::active(state_home).unwrap_or_else(|| "none".to_string())
}

pub fn modeline(_state_home: &Path, picker_shown: bool, debug: bool) -> String {
    if picker_shown {
        return "pick a number to switch · list <text> filters · home resets".to_string();
    }
    let dbg = if debug { " · debug:on" } else { "" };
    format!("^O palette · ^P agents · ^T theme · tab complete · esc mode · ? help{dbg}")
}

/// Announces a frame -> chat downgrade when the terminal shrinks below floor.
pub fn announce(framed_before: bool) {
    if framed_before && !crate::tui::screen::active() {
        println!("frame paused: this terminal is too small; enlarge it and the frame returns");
    }
}

pub fn refresh_indicator(
    cached: &mut crate::tui::input::Indicator,
    state_home: &Path,
    debug: bool,
) {
    let active = active_name(state_home);
    let next = crate::tui::input::Indicator { active, debug };
    if *cached == next {
        return;
    }
    *cached = next.clone();
    let ansi = crate::tui::term::ansi_enabled();
    let bounded = crate::tui::input::Indicator {
        active: crate::tui::sigint::shorten_name(&next.active),
        debug: next.debug,
    };
    crate::tui::sigint::remember_prefix(&bounded.render(ansi));
}

pub fn render(harnesses: &[Harness], catalog_root: &Path, state_home: &Path) -> String {
    render_for(
        harnesses,
        catalog_root,
        state_home,
        crate::tui::screen::size().inner_cols(),
    )
}

pub fn render_for(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    inner: usize,
) -> String {
    let active = active_name(state_home);
    let ready_set = super::fleet::ready(harnesses, catalog_root, state_home);
    let gate = crate::gates::selected(state_home)
        .ok()
        .flatten()
        .map(|s| s.name);
    rows::dashboard(harnesses, &active, gate.as_deref(), &ready_set, inner)
}

#[path = "status_rows.rs"]
mod rows;

#[cfg(test)]
#[path = "../tests/status.rs"]
mod tests;
