//! Art: the first-boot primer. The header owns identity; the body greets
//! with the live fleet state, then a sectioned, role-styled command primer.

use crate::tui::screen::{paint, section, visible_width, Role};

pub fn welcome(active: &str, ready: usize, total: usize, inner: usize) -> Vec<String> {
    let commands: [(&str, &str); 9] = [
        ("home", "the command center"),
        ("list [filter]", "numbered fleet picker"),
        ("<number|harness>", "instant switch"),
        ("status", "readiness dashboard"),
        ("plan <h> <cap>", "preview before running"),
        ("install | uninstall", "add or remove a harness"),
        ("show <h>", "harness details"),
        ("settings", "toggle features and Labs flags"),
        ("help | exit", "full commands · leave command center"),
    ];
    let cmd_w = commands
        .iter()
        .map(|(command, _)| command.chars().count())
        .max()
        .unwrap_or(0);
    let purpose_w = commands
        .iter()
        .map(|(_, purpose)| purpose.chars().count())
        .max()
        .unwrap_or(0);
    let wide = inner >= 2 + cmd_w + 2 + purpose_w;
    let rows: Vec<String> = commands
        .iter()
        .map(|(command, purpose)| {
            if wide {
                format!(
                    "  {}  {}",
                    paint(Role::Label, &format!("{command:<cmd_w$}")),
                    paint(Role::Dim, purpose)
                )
            } else {
                format!("  {}", paint(Role::Label, command))
            }
        })
        .collect();
    let greeting = format!("Welcome back -- {active} is at the helm.");
    let long = match (ready, total) {
        (1, 1) => "1 of 1 harness is ready.".to_string(),
        (r, t) if t > 1 && r == t => format!("All {t} harnesses are ready."),
        (0, t) => format!("0 of {t} harnesses are ready; run install <h> to add one."),
        (r, t) => format!("{r} of {t} harnesses are ready; the rest are one install away."),
    };
    let fleet = if inner >= long.chars().count() {
        long
    } else {
        format!("{ready} of {total} ready")
    };
    let block = rows.iter().map(|row| visible_width(row)).max().unwrap_or(0);
    let axis = block
        .max(greeting.chars().count())
        .max(fleet.chars().count());
    let mut lines = vec![
        center(
            &paint(Role::Title, &greeting),
            axis,
            greeting.chars().count(),
        ),
        String::new(),
        center(&paint(Role::Accent, &fleet), axis, fleet.chars().count()),
        String::new(),
        section("commands", Role::Accent, block),
    ];
    lines.extend(rows);
    lines
}

fn center(styled: &str, axis: usize, visible: usize) -> String {
    let pad = axis.saturating_sub(visible) / 2;
    format!("{}{styled}", " ".repeat(pad))
}

#[cfg(test)]
#[path = "../../tests/screen_art.rs"]
mod tests;
