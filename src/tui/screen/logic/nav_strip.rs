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
pub(super) fn render(section: &str, avail: usize) -> Option<String> {
    if section.is_empty() {
        return None;
    }
    let compact = || Some(paint(Role::Dim, section));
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
        return if crate::tui::screen::visible_width(&strip) + 4 <= avail && avail >= 52 {
            Some(strip)
        } else {
            compact()
        };
    }
    let crumb = format!(
        "{} {} {}",
        paint(Role::Dim, "Home"),
        paint(Role::Rule, "›"),
        paint(Role::Accent, section)
    );
    if crate::tui::screen::visible_width(&crumb) + 4 <= avail {
        Some(crumb)
    } else {
        compact()
    }
}
