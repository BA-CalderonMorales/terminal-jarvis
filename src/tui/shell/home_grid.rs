//! HomeGrid: tightly centered ready-agent quick-switch matrix and balanced
//! quick-action bar for `home_view`.

use crate::contracts::Harness;
use crate::tui::screen::{center_line, centered_section, clip_line, paint, visible_width, Role};
use std::collections::BTreeSet;

pub(super) fn fleet_block(
    harnesses: &[Harness],
    ready: &BTreeSet<String>,
    today: &str,
    width: usize,
) -> Vec<String> {
    let mut out = vec![centered_section("Ready Fleet", Role::Ok, width)];
    let ready_list: Vec<(usize, &Harness)> = harnesses
        .iter()
        .enumerate()
        .filter(|(_, h)| h.retirement_adjective(today).is_none() && ready.contains(&h.name))
        .collect();
    if ready_list.is_empty() {
        let msg = if width >= 54 {
            "No harnesses ready · press ^P to browse and install"
        } else {
            "None ready · press ^P to browse"
        };
        out.push(center_line(&paint(Role::Dim, msg), width));
        return out;
    }
    let cols = (width / 24).clamp(1, 5).min(ready_list.len());
    let shown = ready_list.len().min(cols * 4);
    let max_col = (width.saturating_sub(2) + 4) / cols;
    let max_item = ready_list[..shown]
        .iter()
        .map(|(_, h)| 5 + h.name.chars().count())
        .max()
        .unwrap_or(10);
    let col_w = (max_item + 4).min(max_col).max(10);
    let grid_w = (col_w * cols).saturating_sub(4).min(width);
    let margin = " ".repeat(width.saturating_sub(grid_w) / 2);
    for chunk in ready_list[..shown].chunks(cols) {
        let mut row = margin.clone();
        for (idx, (pos, h)) in chunk.iter().enumerate() {
            let name = clip_line(&h.name, col_w.saturating_sub(9).max(4));
            let cell = format!(
                "{} {} {}",
                paint(Role::Dim, &format!("{:>2}", pos + 1)),
                paint(Role::Ok, "●"),
                paint(Role::Value, &name)
            );
            let pad = if idx + 1 < chunk.len() {
                " ".repeat(col_w.saturating_sub(visible_width(&cell)))
            } else {
                String::new()
            };
            row.push_str(&format!("{cell}{pad}"));
        }
        out.push(row);
    }
    if ready_list.len() > shown {
        let more = format!(
            "+{} more ready · press ^P to browse all",
            ready_list.len() - shown
        );
        out.push(center_line(&paint(Role::Dim, &more), width));
    }
    out
}

pub(super) fn actions_block(width: usize) -> Vec<String> {
    let sep = format!("  {}  ", paint(Role::Dim, "·"));
    let item = |k: &str, d: &str| format!("{} {}", paint(Role::Label, k), paint(Role::Dim, d));
    let all = [
        item("^O", "palette"),
        item("^P", "agents"),
        item("^T", "theme"),
        item("status", "readiness"),
        item("settings", "flags"),
        item("?", "help"),
    ];
    let per_row = if width >= 48 {
        3
    } else if width >= 30 {
        2
    } else {
        1
    };
    let mut out = vec![centered_section("Quick Actions", Role::Accent2, width)];
    for chunk in all.chunks(per_row) {
        out.push(center_line(&chunk.join(&sep), width));
    }
    out
}
