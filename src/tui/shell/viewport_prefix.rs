use crate::tui::screen::{paint, visible_width, Role};

pub(super) fn prompt_prefix(active: &str, inner: usize, normal: bool) -> (String, usize) {
    let (label_role, arrow_role) = if normal {
        (Role::Warn, Role::Warn)
    } else {
        (Role::Accent, Role::Dim)
    };
    let arrow = paint(arrow_role, "❯");
    let max_label = inner.saturating_sub(14);
    let prefix = if max_label < 2 {
        format!("{arrow} ")
    } else {
        let raw = match active {
            "none" => "tj",
            other => other,
        };
        let clipped = if raw.chars().count() > max_label {
            format!("{}…", raw.chars().take(max_label - 1).collect::<String>())
        } else {
            raw.to_string()
        };
        format!("{} {arrow} ", paint(label_role, &clipped))
    };
    let cells = visible_width(&prefix) + 1;
    (prefix, cells)
}
