//! StatusGrid: tightly centered catalog-numbered semantic-dot matrix plus
//! active-harness spotlight for Fleet Readiness.

use crate::contracts::Harness;
use crate::tui::screen::{clip_line, paint, visible_width, Role};
use std::collections::BTreeSet;

pub(super) fn spotlight(
    hs: &[Harness],
    active: &str,
    ready: &BTreeSet<String>,
    avail: usize,
    w: usize,
) -> String {
    let dot = paint(Role::Dim, "·");
    let Some(h) = hs.iter().find(|h| h.name == active) else {
        let tail = if avail == 0 {
            "all ready".into()
        } else {
            format!("{avail} available")
        };
        return format!(
            "{}  {} {}  {dot}  {}",
            paint(Role::Dim, "active"),
            paint(Role::Dim, "○"),
            paint(Role::Title, active),
            paint(Role::Dim, &tail)
        );
    };
    let st = if ready.contains(&h.name) {
        paint(Role::Ok, "●")
    } else {
        paint(Role::Warn, "○")
    };
    let tail = if w >= 66 {
        format!("bin: {}  ·  {}", h.binary, h.setup_hint())
    } else {
        format!("bin: {}", h.binary)
    };
    format!(
        "{}  {st} {}  {dot}  {}",
        paint(Role::Dim, "active"),
        paint(Role::Title, &h.name),
        paint(Role::Dim, &tail)
    )
}

pub(super) fn grid(
    items: &[(usize, &str)],
    active: &str,
    glyph: &str,
    role: Role,
    width: usize,
) -> Vec<String> {
    let cols = (width / 24).clamp(1, 5).min(items.len().max(1));
    let max_col = (width.saturating_sub(2) + 4) / cols;
    let max_item = items
        .iter()
        .map(|(_, n)| 5 + n.chars().count() + if *n == active { 2 } else { 0 })
        .max()
        .unwrap_or(10);
    let col_w = (max_item + 4).min(max_col).max(11);
    let grid_w = (col_w * cols).saturating_sub(4).min(width);
    let margin = " ".repeat(width.saturating_sub(grid_w) / 2);
    items
        .chunks(cols)
        .map(|chunk| {
            let mut row = margin.clone();
            for (i, &(pos, name)) in chunk.iter().enumerate() {
                let mark = if name == active { " ★" } else { "" };
                let lim = col_w.saturating_sub(9 + mark.chars().count()).max(4);
                let c = clip_line(name, lim);
                let cell = format!(
                    "{} {} {}{}",
                    paint(Role::Dim, &format!("{pos:>2}")),
                    paint(role, glyph),
                    paint(Role::Value, &c),
                    paint(Role::Accent, mark)
                );
                let pad = if i + 1 < chunk.len() {
                    " ".repeat(col_w.saturating_sub(visible_width(&cell)))
                } else {
                    String::new()
                };
                row.push_str(&format!("{cell}{pad}"));
            }
            row
        })
        .collect()
}
