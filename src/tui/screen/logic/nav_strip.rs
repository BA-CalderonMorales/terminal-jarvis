//! NavStrip: persistent view-tab strip and breadcrumb trail rendered on the
//! top hairline rule so jumping between views feels like one cohesive surface.

use crate::tui::screen::{paint, Role};

const TABS: [(&str, &str); 5] = [
    ("Command Center", "Home"),
    ("Fleet Picker", "Fleet"),
    ("Readiness", "Readiness"),
    ("Settings", "Settings"),
    ("Help", "Help"),
];

/// Renders either the 5-tab navigation strip (for primary views on wide enough
/// stages), a `Home › View` breadcrumb (for detail/card views), or compact text.
pub(super) fn render(section: &str, inner: usize) -> Option<String> {
    if section.is_empty() {
        return None;
    }
    if inner < 58 {
        return Some(paint(Role::Dim, section));
    }
    if TABS.iter().any(|(key, _)| *key == section) {
        let sep = format!(" {} ", paint(Role::Rule, "·"));
        let strip = TABS
            .iter()
            .map(|(key, label)| {
                if *key == section {
                    format!("{} {}", paint(Role::Accent, "◆"), paint(Role::Title, label))
                } else {
                    paint(Role::Dim, label)
                }
            })
            .collect::<Vec<_>>()
            .join(&sep);
        return Some(strip);
    }
    Some(format!(
        "{} {} {}",
        paint(Role::Dim, "Home"),
        paint(Role::Rule, "›"),
        paint(Role::Accent, section)
    ))
}
