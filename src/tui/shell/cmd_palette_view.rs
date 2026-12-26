//! CmdPaletteView: grouped renderer for the ^O Command Palette with solid
//! `Role::Selected` focus band, right-aligned shortcuts, and detail footer.

use super::cmd_palette::{CmdPalette, PaletteItem};
use crate::tui::screen::{clip_line, paint, section, selected_row, visible_width, Role};

pub fn window(palette: &CmdPalette, inner: usize, body_rows: usize) -> Vec<String> {
    let shown = palette.shown();
    let width = inner.min(92);
    if shown.is_empty() {
        let heading = format!("No commands match \"{}\"", palette.filter);
        return vec![
            clip_line(&paint(Role::Title, &heading), inner),
            clip_line(
                &paint(Role::Dim, "Backspace edits · ^U clears · Esc closes"),
                inner,
            ),
        ];
    }
    let (lines, cursor_line) = render_list(&shown, palette.cursor, width);
    let footer = render_footer(shown.get(palette.cursor).copied(), width, body_rows);
    let list_rows = body_rows.saturating_sub(footer.len()).max(1);
    let max_start = lines.len().saturating_sub(list_rows);
    let start = cursor_line
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let end = (start + list_rows).min(lines.len());
    let mut out = lines[start..end].to_vec();
    if !footer.is_empty() {
        while out.len() + footer.len() < body_rows {
            out.push(String::new());
        }
        out.extend(footer);
    }
    out
}

fn render_list(shown: &[&PaletteItem], cursor: usize, width: usize) -> (Vec<String>, usize) {
    let mut out = Vec::new();
    let mut last_group = "";
    let mut cursor_line = 0usize;
    for (idx, item) in shown.iter().enumerate() {
        if item.group != last_group {
            if !out.is_empty() {
                out.push(String::new());
            }
            out.push(section(item.group, Role::Accent2, width));
            last_group = item.group;
        }
        if idx == cursor {
            cursor_line = out.len();
        }
        out.push(render_row(item, idx == cursor, width));
    }
    (out, cursor_line)
}

fn render_row(item: &PaletteItem, focused: bool, width: usize) -> String {
    let right = item.shortcut;
    let right_w = visible_width(right);
    if focused {
        let max_left = width.saturating_sub(right_w + 5);
        let label = clip_line(&item.label, max_left);
        let left = format!(" ▸ {label}");
        let gap = width.saturating_sub(visible_width(&left) + right_w + 1);
        let plain = format!("{left}{}{right} ", " ".repeat(gap));
        return selected_row(&plain, width);
    }
    let max_left = width.saturating_sub(right_w + 5);
    let label = clip_line(&item.label, max_left);
    let left_w = 3 + visible_width(&label);
    let gap = width.saturating_sub(left_w + right_w + 1);
    format!(
        "   {}{}{} ",
        paint(Role::Value, &label),
        " ".repeat(gap),
        paint(Role::Dim, right)
    )
}

fn render_footer(sel: Option<&PaletteItem>, width: usize, body_rows: usize) -> Vec<String> {
    let Some(item) = sel else {
        return Vec::new();
    };
    if body_rows < 5 {
        return Vec::new();
    }
    vec![
        paint(Role::Rule, &"─".repeat(width)),
        clip_line(
            &format!(
                "  {}  {}",
                paint(Role::Accent2, &item.command),
                paint(Role::Dim, &item.detail)
            ),
            width,
        ),
    ]
}
