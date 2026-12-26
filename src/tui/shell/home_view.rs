//! HomeView: the Terminal Jarvis Command Center dashboard -- active helm
//! status, visual fleet readiness meter, ready quick-switch grid, and actions.

use crate::contracts::Harness;
use crate::tui::screen::{clip_line, paint, section, Role};
use std::collections::BTreeSet;
use std::path::Path;

pub fn render(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    inner: usize,
) -> Vec<String> {
    let width = inner.min(92);
    let active = super::fleet::active(state_home);
    let (ready_set, ready_count) = super::fleet::readiness(harnesses, catalog_root, state_home);
    let today = crate::catalog::today_utc();
    let maintained = harnesses
        .iter()
        .filter(|h| h.retirement_adjective(&today).is_none())
        .count();
    let mut lines = helm_block(
        active.as_deref(),
        harnesses,
        &ready_set,
        &today,
        state_home,
        width,
    );
    lines.push(String::new());
    lines.extend(super::home_grid::fleet_block(
        harnesses,
        &ready_set,
        ready_count,
        maintained,
        &today,
        width,
    ));
    lines.push(String::new());
    lines.extend(super::home_grid::actions_block(width));
    lines.into_iter().map(|l| clip_line(&l, inner)).collect()
}

fn helm_block(
    active: Option<&str>,
    harnesses: &[Harness],
    ready: &BTreeSet<String>,
    today: &str,
    state_home: &Path,
    width: usize,
) -> Vec<String> {
    let gate = crate::gates::selected(state_home)
        .ok()
        .flatten()
        .map(|s| s.name);
    let gate_txt = match gate.as_deref() {
        Some(name) => format!("{} {}", paint(Role::Dim, "gate"), paint(Role::Ok, name)),
        None => format!("{} {}", paint(Role::Dim, "gate"), paint(Role::Dim, "off")),
    };
    let mut out = vec![section("Active Helm", Role::Accent, width)];
    match active.and_then(|name| harnesses.iter().find(|h| h.name == name)) {
        Some(h) => {
            let status = if let Some(adj) = h.retirement_adjective(today) {
                paint(Role::Warn, &format!("◐ {adj}"))
            } else if ready.contains(&h.name) {
                paint(Role::Ok, "● ready")
            } else {
                paint(Role::Warn, "○ not ready")
            };
            out.push(format!(
                "  {}  {}  {}  {gate_txt}",
                paint(Role::Title, &h.name),
                status,
                paint(Role::Dim, "·")
            ));
            out.push(format!(
                "  {}  {}  {}",
                paint(Role::Dim, &h.description),
                paint(Role::Dim, "·"),
                paint(Role::Dim, &h.setup_hint())
            ));
        }
        None => {
            out.push(format!(
                "  {}  {}  {gate_txt}",
                paint(Role::Dim, "○ none selected"),
                paint(Role::Dim, "·")
            ));
            let tip = if width >= 58 {
                "Press ^P (or type list) to pick an agent, or type a number"
            } else {
                "Press ^P to pick an agent, or type a number"
            };
            out.push(format!("  {}", paint(Role::Dim, tip)));
        }
    }
    out
}
