//! PickerDetail: cohesive full-width Fleet Picker with centered hero header,
//! symmetric section dividers, scrollable rows, and attached inspector drawer.

use super::Picker;
use crate::tui::screen::{center_line, centered_section, clip_line, paint, Role};

pub(super) fn window(picker: &Picker<'_>, inner: usize, body_rows: usize) -> Vec<String> {
    if picker.shown().is_empty() {
        return super::empty::painted(picker, inner);
    }
    let width = inner;
    let header = header_block(picker, width, body_rows);
    let rows = picker.rows(width);
    let footer = detail_card(picker, width, body_rows);
    let chrome = header.len() + footer.len();
    let list_rows = body_rows.saturating_sub(chrome).max(1);
    let max_start = rows.len().saturating_sub(list_rows);
    let start = picker
        .cursor
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let end = (start + list_rows).min(rows.len());
    let mut out = header;
    out.extend_from_slice(&rows[start..end]);
    out.extend(footer);
    out
}

fn header_block(picker: &Picker<'_>, width: usize, body_rows: usize) -> Vec<String> {
    if body_rows < 9 {
        return Vec::new();
    }
    let title = format!(
        "{}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, "FLEET PICKER")
    );
    let shown = picker.shown().len();
    let total = picker.harnesses.len();
    let noun = if total == 1 { "harness" } else { "harnesses" };
    let sub = if picker.filter.is_empty() {
        format!(
            "{total} {noun} · {} ready · type to filter",
            picker.ready.len()
        )
    } else {
        format!("{shown} of {total} matching \"{}\"", picker.filter)
    };
    vec![
        center_line(&title, width),
        center_line(&paint(Role::Dim, &sub), width),
        String::new(),
        centered_section(&format!("Agents ({shown})"), Role::Accent, width),
    ]
}

fn detail_card(picker: &Picker<'_>, width: usize, body_rows: usize) -> Vec<String> {
    let Some(h) = picker.selected() else {
        return Vec::new();
    };
    if body_rows < 6 {
        return Vec::new();
    }
    let today = crate::catalog::today_utc();
    let status = match h.retirement_adjective(&today) {
        Some(adj) => paint(Role::Warn, adj),
        None if picker.ready.contains(&h.name) => paint(Role::Ok, "ready"),
        None => paint(Role::Dim, "not installed"),
    };
    let head = format!(
        "{} ({})  {}  {} {}  {} {}",
        paint(Role::Accent, &h.display),
        paint(Role::Dim, &h.name),
        status,
        paint(Role::Dim, "bin:"),
        paint(Role::Label, &h.binary),
        paint(Role::Dim, "·"),
        paint(Role::Dim, &h.setup_hint())
    );
    let sub = if let Some(s) = &h.sunset {
        paint(
            Role::Warn,
            &format!("{} {} · successor: {}", s.verb(&today), s.at, s.successor()),
        )
    } else {
        paint(Role::Value, &h.description)
    };
    vec![
        String::new(),
        centered_section("Inspector", Role::Rule, width),
        center_line(&clip_line(&head, width), width),
        center_line(&clip_line(&sub, width), width),
    ]
}
