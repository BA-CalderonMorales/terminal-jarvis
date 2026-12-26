//! HomeView: centered Terminal Jarvis Command Center dashboard -- hero crest,
//! live helm + readiness pill, symmetric fleet grid, and balanced quick actions.

use super::home_hero as hero;
use crate::contracts::Harness;
use crate::tui::screen::{center_line, clip_line, paint, Role};
use std::path::Path;

pub fn render(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    inner: usize,
) -> Vec<String> {
    let tall = crate::tui::screen::size().rows >= 25;
    render_sized(harnesses, catalog_root, state_home, inner, tall, None)
}

pub fn render_with_notice(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    inner: usize,
    notice: Option<&str>,
) -> Vec<String> {
    let tall = crate::tui::screen::size().rows >= 25;
    render_sized(harnesses, catalog_root, state_home, inner, tall, notice)
}

pub fn render_sized(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    inner: usize,
    tall: bool,
    notice: Option<&str>,
) -> Vec<String> {
    let width = inner;
    let active = super::fleet::active(state_home);
    let (ready_set, ready_count) = super::fleet::readiness(harnesses, catalog_root, state_home);
    let today = crate::catalog::today_utc();
    let maintained = harnesses
        .iter()
        .filter(|h| h.retirement_adjective(&today).is_none())
        .count();
    let helm = hero::helm_pill(active.as_deref(), harnesses, &ready_set, &today);
    let gate = hero::gate_name(state_home);
    let detail = hero::helm_detail(active.as_deref(), harnesses, width);
    let mut lines = hero::crest(width, tall);
    lines.push(center_line(
        &paint(Role::Dim, "command center for coding agents"),
        width,
    ));
    lines.push(String::new());
    lines.push(hero::status_strip(
        &helm,
        ready_count,
        maintained,
        gate.as_deref(),
        width,
    ));
    lines.push(center_line(&paint(Role::Dim, &detail), width));
    if let Some(msg) = notice {
        lines.push(String::new());
        lines.push(center_line(&paint(Role::Ok, msg), width));
    }
    lines.push(String::new());
    lines.extend(super::home_grid::fleet_block(
        harnesses, &ready_set, &today, width,
    ));
    lines.push(String::new());
    lines.extend(super::home_grid::actions_block(width));
    lines.into_iter().map(|l| clip_line(&l, width)).collect()
}
