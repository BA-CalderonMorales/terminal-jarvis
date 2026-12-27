//! CmdPaletteView: full-width centered Command Palette with symmetric section
//! dividers, solid `Role::Selected` focus band, and attached command preview.

use super::cmd_palette::{CmdPalette, PaletteItem};
use crate::tui::screen::{
    center_line, centered_section, clip_line, paint, selected_row, visible_width, Role,
};

pub fn window(palette: &CmdPalette, inner: usize, body_rows: usize) -> Vec<String> {
    let shown = palette.shown();
    if shown.is_empty() {
        let heading = format!("No commands match \"{}\"", palette.filter);
        let tip = "Backspace edits · ^U clears · Esc closes";
        let full = |s: String| {
            let c = center_line(&clip_line(&s, inner), inner);
            format!("{c}{}", " ".repeat(inner.saturating_sub(visible_width(&c))))
        };
        return vec![
            full(paint(Role::Title, &heading)),
            full(paint(Role::Dim, tip)),
        ];
    }
    let head = if body_rows >= 9 {
        let t = format!(
            "{}  {}",
            paint(Role::Accent2, "◆"),
            paint(Role::Title, "COMMAND PALETTE")
        );
        vec![center_line(&t, inner), String::new()]
    } else {
        Vec::new()
    };
    let (lines, cursor_line) = render_list(&shown, palette.cursor, inner);
    let footer = render_footer(shown.get(palette.cursor).copied(), inner, body_rows);
    let list_rows = body_rows.saturating_sub(head.len() + footer.len()).max(1);
    let max_start = lines.len().saturating_sub(list_rows);
    let start = cursor_line
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let end = (start + list_rows).min(lines.len());
    let mut out = head;
    out.extend_from_slice(&lines[start..end]);
    out.extend(footer);
    out
}

fn render_list(shown: &[&PaletteItem], cursor: usize, width: usize) -> (Vec<String>, usize) {
    let (mut out, mut last, mut cur) = (Vec::new(), "", 0usize);
    for (idx, item) in shown.iter().enumerate() {
        if item.group != last {
            if !out.is_empty() {
                out.push(String::new());
            }
            out.push(centered_section(item.group, Role::Accent2, width));
            last = item.group;
        }
        if idx == cursor {
            cur = out.len();
        }
        out.push(render_row(item, idx == cursor, width));
    }
    (out, cur)
}

fn render_row(item: &PaletteItem, focused: bool, width: usize) -> String {
    let (right, rw) = (item.shortcut, visible_width(item.shortcut));
    let label = clip_line(&item.label, width.saturating_sub(rw + 5));
    if focused {
        let left = format!(" ▸ {label}");
        let gap = width.saturating_sub(visible_width(&left) + rw + 1);
        return selected_row(&format!("{left}{}{right} ", " ".repeat(gap)), width);
    }
    let gap = width.saturating_sub(3 + visible_width(&label) + rw + 1);
    format!(
        "   {}{}{} ",
        paint(Role::Value, &label),
        " ".repeat(gap),
        paint(Role::Dim, right)
    )
}

fn render_footer(sel: Option<&PaletteItem>, width: usize, body_rows: usize) -> Vec<String> {
    let Some(item) = sel.filter(|_| body_rows >= 6) else {
        return Vec::new();
    };
    let preview = format!(
        "{}  {}",
        paint(Role::Accent2, &item.command),
        paint(Role::Dim, &item.detail)
    );
    vec![
        String::new(),
        centered_section("Command", Role::Rule, width),
        center_line(&clip_line(&preview, width), width),
    ]
}
