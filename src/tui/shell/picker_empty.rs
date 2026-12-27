//! PickerEmpty: calm centered guidance when a live filter matches zero harnesses.

use super::Picker;
use crate::tui::screen::{center_line, clip_line, paint, visible_width, Role};

pub fn painted(picker: &Picker<'_>, inner: usize) -> Vec<String> {
    if !picker.shown().is_empty() {
        return picker.rows(inner);
    }
    let heading = if picker.filter.is_empty() {
        "No agents match this filter".to_string()
    } else {
        format!("No agents match \"{}\"", picker.filter)
    };
    [
        paint(Role::Title, &heading),
        paint(Role::Dim, "Backspace edits · ^U clears · Esc closes"),
    ]
    .iter()
    .map(|row| {
        let c = center_line(&clip_line(row, inner), inner);
        format!("{c}{}", " ".repeat(inner.saturating_sub(visible_width(&c))))
    })
    .collect()
}

#[cfg(test)]
#[path = "../tests/picker_empty.rs"]
mod tests;
