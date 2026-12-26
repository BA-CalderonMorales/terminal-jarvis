//! StatusRows: readiness dashboard composition and aligned semantic-dot grids.

use crate::contracts::Harness;
use crate::tui::screen::{clip_line, meter, paint, pair, section, Role};
use std::collections::BTreeSet;

pub fn dashboard(
    harnesses: &[Harness],
    active: &str,
    ready_set: &BTreeSet<String>,
    inner: usize,
) -> String {
    let width = inner.min(92);
    let today = crate::catalog::today_utc();
    let (mut ready, mut pending, mut retired, mut retiring) = (vec![], vec![], vec![], vec![]);
    for h in harnesses {
        match h.retirement_adjective(&today) {
            Some("retired") => retired.push(h.name.as_str()),
            Some("retiring") => retiring.push(h.name.as_str()),
            _ if ready_set.contains(&h.name) => ready.push(h.name.as_str()),
            _ => pending.push(h.name.as_str()),
        }
    }
    let maintained = ready.len() + pending.len();
    let bar_w = if width >= 54 { 20 } else { 10 };
    let count = format!("{} of {maintained} ready", ready.len());
    let mut lines = vec![
        section("readiness", Role::Accent, width),
        format!("  {}", pair("ACTIVE", active, 6)),
        format!(
            "  {}  {}  {}",
            paint(Role::Label, "READY "),
            meter(ready.len(), maintained, bar_w),
            paint(Role::Value, &count)
        ),
    ];
    for (title, role, glyph, group) in [
        ("ready now", Role::Ok, "●", &ready),
        ("one install away", Role::Warn, "○", &pending),
        ("retiring", Role::Warn, "◐", &retiring),
        ("retired", Role::Dim, "×", &retired),
    ] {
        if !group.is_empty() {
            lines.push(String::new());
            lines.push(section(title, role, width));
            lines.extend(grid(group, glyph, role, width));
        }
    }
    lines.join("\n")
}

/// Renders harness names in aligned columns with a leading semantic dot.
pub fn grid(names: &[&str], glyph: &str, role: Role, width: usize) -> Vec<String> {
    if names.is_empty() {
        return Vec::new();
    }
    let cols = if width >= 72 {
        3
    } else if width >= 46 {
        2
    } else {
        1
    };
    let cell_w = width.saturating_sub(2) / cols;
    let mut out = Vec::new();
    for chunk in names.chunks(cols) {
        let mut row = String::from("  ");
        for name in chunk {
            let text = clip_line(name, cell_w.saturating_sub(4));
            let used = 2 + text.chars().count();
            let pad = cell_w.saturating_sub(used);
            row.push_str(&format!(
                "{} {}{}",
                paint(role, glyph),
                paint(Role::Value, &text),
                " ".repeat(pad)
            ));
        }
        out.push(row.trim_end().to_string());
    }
    out
}
