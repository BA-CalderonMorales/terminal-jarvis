//! SettingsView: full-width centered renderer for `SettingsPanel` with
//! symmetric section dividers and solid `Role::Selected` focus band.

use super::SettingsPanel;
use crate::flags::{Resolved, Source, Stage};
use crate::tui::screen::{
    active_theme, center_line, centered_section, clip_line, paint, selected_row, Role,
};

pub(super) fn lines(panel: &SettingsPanel, inner: usize) -> Vec<String> {
    if panel.rows.is_empty() {
        return vec![center_line(
            &paint(Role::Dim, "No optional features yet."),
            inner,
        )];
    }
    let mut out = list_lines(panel, inner);
    out.extend(super::window::detail(panel, inner, 5));
    out
}

pub(super) fn list_lines(panel: &SettingsPanel, w: usize) -> Vec<String> {
    let name_w = panel
        .rows
        .iter()
        .map(|r| r.flag.name.len())
        .max()
        .unwrap_or(0);
    let title = format!(
        "{}  {}",
        paint(Role::Accent2, "◆"),
        paint(Role::Title, "SETTINGS & LABS")
    );
    let theme_row = format!(
        "{}  {}  {}",
        paint(Role::Label, "theme"),
        paint(Role::Accent, active_theme()),
        paint(Role::Dim, "(press t to preview and cycle)")
    );
    let mut out = vec![
        center_line(&title, w),
        String::new(),
        centered_section("Appearance", Role::Accent, w),
        center_line(&clip_line(&theme_row, w), w),
        String::new(),
    ];
    let (mut feat, mut labs) = (false, false);
    for (i, row) in panel.rows.iter().enumerate() {
        if row.flag.stage != Stage::Labs && !feat {
            out.push(centered_section("Features", Role::Accent, w));
            feat = true;
        } else if row.flag.stage == Stage::Labs && !labs {
            if feat {
                out.push(String::new());
            }
            out.push(centered_section("Labs", Role::Accent2, w));
            out.push(center_line(
                &paint(Role::Dim, "experimental, off by default"),
                w,
            ));
            labs = true;
        }
        out.push(render_row(row, i == panel.cursor, name_w, w));
    }
    out
}

fn render_row(row: &Resolved, focused: bool, name_w: usize, w: usize) -> String {
    let state = if row.enabled { "[on ]" } else { "[off]" };
    let label = format!("{:<name_w$}", row.flag.name);
    let src = format!("({})", row.source.as_str());
    if focused {
        return selected_row(
            &format!("▸ {state}  {label}  {}  {src}", row.flag.description),
            w,
        );
    }
    let chip = paint(if row.enabled { Role::Ok } else { Role::Dim }, state);
    let sr = if row.source == Source::Env {
        Role::Warn
    } else {
        Role::Dim
    };
    let row_s = format!(
        "  {chip}  {}  {}  {}",
        paint(Role::Label, &label),
        paint(Role::Dim, &row.flag.description),
        paint(sr, &src)
    );
    clip_line(&row_s, w)
}
