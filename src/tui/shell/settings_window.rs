//! SettingsWindow: viewport slicing and footer reservation for `SettingsPanel`.

use super::view::{list_lines, render_notice_and_detail};
use super::SettingsPanel;
use crate::flags::Stage;
use crate::tui::screen::{paint, Role};

pub(super) fn cursor_line(panel: &SettingsPanel) -> usize {
    let (mut line, mut feat, mut labs) = (0usize, false, false);
    for (i, row) in panel.rows.iter().enumerate() {
        if row.flag.stage != Stage::Labs && !feat {
            line += 1;
            feat = true;
        }
        if row.flag.stage == Stage::Labs && !labs {
            line += if line > 0 { 3 } else { 2 };
            labs = true;
        }
        if i == panel.cursor {
            return line;
        }
        line += 1;
    }
    0
}

pub(super) fn window(panel: &SettingsPanel, inner: usize, body_rows: usize) -> Vec<String> {
    if panel.rows.is_empty() {
        return vec![paint(Role::Dim, "No optional features yet.")];
    }
    let list = list_lines(panel, inner);
    let max_footer = body_rows.saturating_sub(1).min(5);
    let pad = list.len() + 5 <= body_rows;
    let footer = render_notice_and_detail(panel, inner, max_footer, pad);
    let list_rows = body_rows.saturating_sub(footer.len()).max(1);
    let focus = cursor_line(panel);
    let max_start = list.len().saturating_sub(list_rows);
    let start = focus
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let end = (start + list_rows).min(list.len());
    let mut out = list[start..end].to_vec();
    out.extend(footer);
    out
}
