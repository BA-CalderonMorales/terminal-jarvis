//! View: shared composition primitives for aligned cards, meters, chips,
//! and solid full-width selection bars.

use super::canvas;
use super::roles::Role;
use super::theme;

/// A section heading: title in `role`, then a subtle hairline rule to `width`.
pub fn section(title: &str, role: Role, width: usize) -> String {
    let used = canvas::visible_width(title);
    let fill = width.saturating_sub(used + 1);
    let painted = theme::paint(role, title);
    if fill == 0 {
        return painted;
    }
    format!("{painted} {}", theme::paint(Role::Rule, &"─".repeat(fill)))
}

/// An aligned label/value row: label padded to `label_width`, value flush after.
pub fn pair(label: &str, value: &str, label_width: usize) -> String {
    format!(
        "{}  {}",
        theme::paint(Role::Label, &format!("{label:<label_width$}")),
        theme::paint(Role::Value, value)
    )
}

/// A bracketed state chip, e.g. `[ready]`, painted in `role`.
pub fn chip(text: &str, role: Role) -> String {
    theme::paint(role, &format!("[{text}]"))
}

/// A compact readiness meter: `████████░░░░  11/23 ready`.
pub fn meter(ready: usize, total: usize, bar_width: usize) -> String {
    let width = bar_width.max(4);
    let filled = (ready.min(total) * width + total / 2)
        .checked_div(total)
        .unwrap_or(0);
    let empty = width.saturating_sub(filled);
    let fill_role = if total > 0 && ready == total {
        Role::Ok
    } else if ready > 0 {
        Role::Accent
    } else {
        Role::Warn
    };
    format!(
        "{}{}",
        theme::paint(fill_role, &"█".repeat(filled)),
        theme::paint(Role::Rule, &"░".repeat(empty))
    )
}

/// Wraps a plain row once in `Role::Selected`, padded cleanly to `width` so
/// the highlight bar spans edge-to-edge without inner SGR breaks.
pub fn selected_row(plain: &str, width: usize) -> String {
    let clipped = canvas::clip_line(plain, width);
    let pad = width.saturating_sub(canvas::visible_width(&clipped));
    theme::paint(Role::Selected, &format!("{clipped}{}", " ".repeat(pad)))
}

/// The width of the widest line in a block, for sizing a section rule.
pub fn block_width(lines: &[String]) -> usize {
    lines
        .iter()
        .map(|line| canvas::visible_width(line))
        .max()
        .unwrap_or(0)
}
