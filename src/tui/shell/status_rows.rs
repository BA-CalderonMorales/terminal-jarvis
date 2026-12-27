//! StatusRows: centered Fleet Readiness dashboard with active harness
//! spotlight, percentage meter, and catalog-numbered quick-switch grid.

#[path = "status_grid.rs"]
mod grid;

use crate::contracts::Harness;
use crate::tui::screen::{center_line, centered_section, meter, paint, Role};
use std::collections::BTreeSet;

pub fn dashboard(
    harnesses: &[Harness],
    active: &str,
    gate: Option<&str>,
    ready_set: &BTreeSet<String>,
    inner: usize,
) -> String {
    let width = inner;
    let today = crate::catalog::today_utc();
    let (mut ready, mut pending, mut retired, mut retiring) = (vec![], vec![], vec![], vec![]);
    for (idx, h) in harnesses.iter().enumerate() {
        let entry = (idx + 1, h.name.as_str());
        match h.retirement_adjective(&today) {
            Some("retired") => retired.push(entry),
            Some("retiring") => retiring.push(entry),
            _ if ready_set.contains(&h.name) => ready.push(entry),
            _ => pending.push(entry),
        }
    }
    let maintained = ready.len() + pending.len();
    let pct = (ready.len() * 100).checked_div(maintained).unwrap_or(0);
    let bar = meter(ready.len(), maintained, if width >= 58 { 20 } else { 10 });
    let dot = paint(Role::Dim, "·");
    let g = gate
        .map(|n| {
            format!(
                "  {dot}  {}{}",
                paint(Role::Dim, "gate:"),
                paint(Role::Ok, n)
            )
        })
        .unwrap_or_default();
    let count = paint(
        Role::Value,
        &format!("{} of {maintained} ready", ready.len()),
    );
    let stats = format!(
        "{bar}  {count} {}{g}",
        paint(Role::Dim, &format!("({pct}%)"))
    );
    let spot = grid::spotlight(harnesses, active, ready_set, pending.len(), width);
    let head = format!(
        "{}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, "FLEET READINESS")
    );
    let mut lines = vec![
        center_line(&head, width),
        String::new(),
        center_line(&stats, width),
        center_line(&spot, width),
    ];
    for (label, role, glyph, group) in [
        ("Ready Now", Role::Ok, "●", &ready),
        ("Available to Install", Role::Warn, "○", &pending),
        ("Retiring", Role::Warn, "◐", &retiring),
        ("Retired", Role::Dim, "×", &retired),
    ] {
        if !group.is_empty() {
            lines.push(String::new());
            let title = format!("{label} ({})", group.len());
            lines.push(centered_section(&title, role, width));
            lines.extend(grid::grid(group, active, glyph, role, width));
        }
    }
    let cue = if width >= 62 {
        "type a number or name to switch  ·  install <name>  ·  ^P picker"
    } else {
        "number/name to switch · ^P picker"
    };
    lines.push(String::new());
    lines.push(center_line(&paint(Role::Dim, cue), width));
    lines.join("\n")
}
