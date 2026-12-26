//! SettingsWindow: viewport slicing and footer reservation for `SettingsPanel`.

use super::view::{list_lines, render_notice_and_detail};
use super::SettingsPanel;
use crate::flags::Stage;
use crate::tui::screen::{paint, Role};

pub(super) fn cursor_line(panel: &SettingsPanel) -> usize {
    // Appearance header + theme row + blank separator = 3 leading lines.
    let (mut line, mut feat, mut labs) = (3usize, false, false);
    for (i, row) in panel.rows.iter().enumerate() {
        if row.flag.stage != Stage::Labs && !feat {
            line += 1;
            feat = true;
        }
        if row.flag.stage == Stage::Labs && !labs {
            line += if feat { 3 } else { 2 };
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
    let max_footer = body_rows.saturating_sub(1).min(4);
    let footer = render_notice_and_detail(panel, inner, max_footer, false);
    let list_rows = body_rows.saturating_sub(footer.len()).max(1);
    let focus = cursor_line(panel);
    let max_start = list.len().saturating_sub(list_rows);
    let start = focus
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let end = (start + list_rows).min(list.len());
    let mut out = list[start..end].to_vec();
    if !footer.is_empty() {
        while out.len() + footer.len() < body_rows {
            out.push(String::new());
        }
        out.extend(footer);
    }
    out
}

pub(super) fn apply_save(
    panel: &mut SettingsPanel,
    home: &std::path::Path,
    name: &str,
    value: Option<bool>,
    dry_run: bool,
) {
    let verb = match value {
        Some(true) => "on",
        Some(false) => "off",
        None => "reset to default",
    };
    if dry_run {
        panel.notice = format!("dry-run: would set {name} -> {verb} (not saved)");
        return;
    }
    match crate::flags::save(home, name, value) {
        Ok(()) => {
            panel.changed = true;
            if let Ok(next) = crate::flags::resolve_all(home) {
                panel.update_rows(next);
            }
            panel.notice = format!("{name} -> {verb}");
        }
        Err(cause) => panel.notice = format!("could not save {name}: {cause}"),
    }
}
