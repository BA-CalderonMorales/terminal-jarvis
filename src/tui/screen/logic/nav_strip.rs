//! NavStrip: calm single-label view title on the top hairline rule, adopted
//! from the Blood TUI layout.

use crate::tui::screen::{paint, Role};

pub(super) fn render(section: &str, avail: usize) -> Option<String> {
    if section.is_empty() {
        return None;
    }
    let label = match section {
        "Command Center" => "Home",
        other => other,
    };
    if crate::tui::screen::visible_width(label) + 4 <= avail {
        Some(paint(Role::Label, label))
    } else {
        Some(paint(Role::Dim, label))
    }
}
