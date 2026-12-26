//! Grouped help, shown behind the `tui-pages` Labs flag. `help::text` is the
//! one place that chooses it. The layout: the keys come first, then the
//! commands under their groups. Command wording is read from `help_table`, the
//! same rows the flat help prints. A narrow frame drops the purpose column
//! (and clips a command that is still too wide) rather than wrapping.

use super::help_table;
use crate::tui::screen::{clip_line, paint, section, Role};

#[path = "help_groups.rs"]
mod groups;

use groups::{GROUPS, KEYS};

type Row = (&'static str, &'static str);

/// Each group's command rows, in group order, with their table wording.
/// A command the table lacks is skipped; the tests pin that none is.
fn grouped() -> Vec<(&'static str, Vec<Row>)> {
    GROUPS
        .iter()
        .map(|(title, commands)| {
            let rows = commands
                .iter()
                .filter_map(|command| Some((*command, help_table::purpose(command)?)))
                .collect();
            (*title, rows)
        })
        .collect()
}

pub fn text(inner: usize) -> String {
    let groups = grouped();
    let max_len = |f: fn(&Row) -> &str| {
        groups
            .iter()
            .flat_map(|(_, r)| r)
            .map(|r| f(r).chars().count())
            .max()
            .unwrap_or(0)
    };
    let (cmd_w, purpose_w) = (max_len(|r| r.0), max_len(|r| r.1));
    let wide = inner >= 2 + cmd_w + 2 + purpose_w;
    let stack = !wide && inner >= 56;
    let width = inner.min(88);
    let key_w = KEYS
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let mut body = format!("{}\n", section("Keys", Role::Title, width));
    for (k, p) in KEYS {
        body.push_str(&grouped_row(k, p, key_w, wide, stack, inner));
    }
    for (title, rows) in &groups {
        body.push_str(&format!("\n{}\n", section(title, Role::Accent, width)));
        for (c, p) in rows {
            body.push_str(&grouped_row(c, p, cmd_w, wide, stack, inner));
        }
    }
    let footer = if crate::flags::enabled("scanner-choice") {
        "installs and runs pass the active security gate"
    } else {
        "installs and runs pass the Trivy gate"
    };
    body.push_str(&format!("\n  {}\n", paint(Role::Dim, footer)));
    body
}

/// One row: two-column when wide; stacked on medium frames so purposes survive;
/// command only when narrow.
fn grouped_row(cmd: &str, desc: &str, w: usize, wide: bool, stack: bool, inner: usize) -> String {
    if wide {
        let label = paint(Role::Label, &format!("{cmd:<w$}"));
        format!("  {label}  {}\n", paint(Role::Value, desc))
    } else if stack {
        let fitted = clip_line(desc, inner.saturating_sub(4));
        format!(
            "  {}\n    {}\n",
            paint(Role::Label, cmd),
            paint(Role::Dim, &fitted)
        )
    } else {
        format!(
            "  {}\n",
            paint(Role::Label, &clip_line(cmd, inner.saturating_sub(2)))
        )
    }
}

#[cfg(test)]
#[path = "../tests/help_pages.rs"]
mod tests;
