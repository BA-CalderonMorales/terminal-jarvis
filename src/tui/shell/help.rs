//! Help: centered-stage keyboard and command reference reading wording from
//! `help_table` so nothing drifts; sizes columns per section so 80-col stays tabular.

use super::help_table;
use crate::tui::screen::{center_line, centered_section, clip_line, paint, Role};

#[path = "help_groups.rs"]
mod groups;

use groups::{GROUPS, KEYS};

type Row = (&'static str, &'static str);

fn grouped() -> Vec<(&'static str, Vec<Row>)> {
    GROUPS
        .iter()
        .map(|(t, cs)| {
            (
                *t,
                cs.iter()
                    .filter_map(|c| Some((*c, help_table::purpose(c)?)))
                    .collect(),
            )
        })
        .collect()
}

pub fn text(inner: usize) -> String {
    let width = inner;
    let title = format!(
        "{}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, "KEYS & COMMANDS")
    );
    let mut body = format!(
        "{}\n\n{}\n",
        center_line(&title, width),
        centered_section("Keys", Role::Title, width)
    );
    append_section(&mut body, KEYS, width);
    for (title, rows) in grouped() {
        body.push_str(&format!(
            "\n{}\n",
            centered_section(title, Role::Accent, width)
        ));
        append_section(&mut body, &rows, width);
    }
    let foot = if crate::flags::enabled("scanner-choice") {
        "installs and runs pass the active security gate"
    } else {
        "installs and runs pass the Trivy gate"
    };
    let fitted = clip_line(foot, width.saturating_sub(2));
    body.push_str(&format!("\n  {}\n", paint(Role::Dim, &fitted)));
    body
}

fn append_section(body: &mut String, rows: &[Row], width: usize) {
    let cw = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    let pw = rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(0);
    let wide = width >= 2 + cw + 2 + pw;
    let stack = !wide && width >= 56;
    for &(cmd, desc) in rows {
        if wide {
            let lbl = paint(Role::Label, &format!("{cmd:<cw$}"));
            body.push_str(&format!("  {lbl}  {}\n", paint(Role::Value, desc)));
        } else if stack {
            let fitted = clip_line(desc, width.saturating_sub(4));
            body.push_str(&format!(
                "  {}\n    {}\n",
                paint(Role::Label, cmd),
                paint(Role::Dim, &fitted)
            ));
        } else {
            let fitted = clip_line(cmd, width.saturating_sub(2));
            body.push_str(&format!("  {}\n", paint(Role::Label, &fitted)));
        }
    }
}

#[cfg(test)]
#[path = "../tests/help.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "../tests/help_pages.rs"]
mod pages_tests;
