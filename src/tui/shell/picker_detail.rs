//! PickerDetail: viewport slicing + pinned bottom inspector card for the
//! focused harness so binary, setup requirements, and retirement truth stay
//! visible without leaving the Fleet Picker.

use super::Picker;
use crate::tui::screen::{clip_line, paint, Role};

pub(super) fn window(picker: &Picker<'_>, inner: usize, body_rows: usize) -> Vec<String> {
    if picker.shown().is_empty() {
        return super::empty::painted(picker, inner);
    }
    let width = inner.min(92);
    let rows = picker.rows(inner);
    let footer = detail_card(picker, width, body_rows);
    let list_rows = body_rows.saturating_sub(footer.len()).max(1);
    let max_start = rows.len().saturating_sub(list_rows);
    let start = picker
        .cursor
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let end = (start + list_rows).min(rows.len());
    let mut out = rows[start..end].to_vec();
    if !footer.is_empty() {
        while out.len() + footer.len() < body_rows {
            out.push(String::new());
        }
        out.extend(footer);
    }
    out
}

fn detail_card(picker: &Picker<'_>, width: usize, body_rows: usize) -> Vec<String> {
    let Some(h) = picker.selected() else {
        return Vec::new();
    };
    if body_rows < 5 {
        return Vec::new();
    }
    let today = crate::catalog::today_utc();
    let status = match h.retirement_adjective(&today) {
        Some(adj) => paint(Role::Warn, adj),
        None if picker.ready.contains(&h.name) => paint(Role::Ok, "ready"),
        None => paint(Role::Dim, "not installed"),
    };
    let head = format!(
        "  {} ({})  {}  {} {}  {} {}",
        paint(Role::Accent, &h.display),
        paint(Role::Dim, &h.name),
        status,
        paint(Role::Dim, "bin:"),
        paint(Role::Label, &h.binary),
        paint(Role::Dim, "·"),
        paint(Role::Dim, &h.setup_hint())
    );
    let sub = if let Some(sunset) = &h.sunset {
        paint(
            Role::Warn,
            &format!(
                "  {} {} · successor: {}",
                sunset.verb(&today),
                sunset.at,
                sunset.successor()
            ),
        )
    } else {
        paint(Role::Value, &format!("  {}", h.description))
    };
    vec![
        paint(Role::Rule, &"─".repeat(width)),
        clip_line(&head, width),
        clip_line(&sub, width),
    ]
}
