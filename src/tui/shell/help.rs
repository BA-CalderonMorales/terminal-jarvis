//! Help: the TUI's grouped keyboard and command reference (keys first, then
//! grouped commands reading wording from `help_table` so nothing drifts).

use super::help_table;
use crate::tui::screen::{clip_line, paint, section, Role};

#[path = "help_groups.rs"]
mod groups;

use groups::{GROUPS, KEYS};

type Row = (&'static str, &'static str);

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
    let width = inner.min(92);
    let key_w = KEYS
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let mut body = format!("{}\n", section("Keys", Role::Title, width));
    for (k, p) in KEYS {
        body.push_str(&grouped_row(k, p, key_w, wide, stack, width));
    }
    for (title, rows) in &groups {
        body.push_str(&format!("\n{}\n", section(title, Role::Accent, width)));
        for (c, p) in rows {
            body.push_str(&grouped_row(c, p, cmd_w, wide, stack, width));
        }
    }
    let footer = if crate::flags::enabled("scanner-choice") {
        "installs and runs pass the active security gate"
    } else {
        "installs and runs pass the Trivy gate"
    };
    let fitted = clip_line(footer, width.saturating_sub(2));
    body.push_str(&format!("\n  {}\n", paint(Role::Dim, &fitted)));
    body
}

fn grouped_row(cmd: &str, desc: &str, w: usize, wide: bool, stack: bool, width: usize) -> String {
    if wide {
        let label = paint(Role::Label, &format!("{cmd:<w$}"));
        format!("  {label}  {}\n", paint(Role::Value, desc))
    } else if stack {
        let fitted = clip_line(desc, width.saturating_sub(4));
        format!(
            "  {}\n    {}\n",
            paint(Role::Label, cmd),
            paint(Role::Dim, &fitted)
        )
    } else {
        format!(
            "  {}\n",
            paint(Role::Label, &clip_line(cmd, width.saturating_sub(2)))
        )
    }
}

#[cfg(test)]
#[path = "../tests/help.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "../tests/help_pages.rs"]
mod pages_tests;
