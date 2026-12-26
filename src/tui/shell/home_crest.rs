//! HomeCrest: sculptural 3-line geometric prism crest and spaced wordmark
//! for the Command Center Home view.

use crate::tui::screen::{center_line, paint, Role};

pub(super) fn crest(width: usize, tall: bool) -> Vec<String> {
    let (r, a, a2) = (Role::Rule, Role::Accent, Role::Accent2);
    if tall && width >= 46 {
        return vec![
            center_line(
                &format!("{}{}{}", paint(r, "╭─"), paint(a, "◆"), paint(r, "─╮")),
                width,
            ),
            center_line(
                &format!(
                    "{} {} {}",
                    paint(r, "│"),
                    paint(Role::Title, "◈"),
                    paint(r, "│")
                ),
                width,
            ),
            center_line(
                &format!("{}{}{}", paint(r, "╰─"), paint(a2, "◇"), paint(r, "─╯")),
                width,
            ),
            String::new(),
            center_line(&paint(Role::Title, "T E R M I N A L   J A R V I S"), width),
        ];
    }
    let (gap, text) = if width >= 46 {
        ("  ", "T E R M I N A L   J A R V I S")
    } else {
        (" ", "TERMINAL JARVIS")
    };
    vec![center_line(
        &format!("{}{gap}{}", paint(a, "◆"), paint(Role::Title, text)),
        width,
    )]
}
