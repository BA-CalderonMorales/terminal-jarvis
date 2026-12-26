//! SettingsWindow: viewport slicing, details drawer, and persistence for `SettingsPanel`.

use super::view::list_lines;
use super::SettingsPanel;
use crate::flags::{env_name, Stage};
use crate::tui::screen::{center_line, centered_section, clip_line, paint, Role};
use std::path::Path;

pub(super) fn cursor_line(panel: &SettingsPanel) -> usize {
    let (mut line, mut feat, mut labs) = (5usize, false, false);
    for (i, row) in panel.rows.iter().enumerate() {
        if row.flag.stage != Stage::Labs && !feat {
            (line, feat) = (line + 1, true);
        } else if row.flag.stage == Stage::Labs && !labs {
            (line, labs) = (line + if feat { 3 } else { 2 }, true);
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
        let msg = paint(Role::Dim, "No optional features yet.");
        return vec![center_line(&msg, inner)];
    }
    let list = list_lines(panel, inner);
    let footer = detail(panel, inner, body_rows.saturating_sub(1).min(5));
    let list_rows = body_rows.saturating_sub(footer.len()).max(1);
    let max_start = list.len().saturating_sub(list_rows);
    let start = cursor_line(panel)
        .saturating_add(1)
        .saturating_sub(list_rows)
        .min(max_start);
    let mut out = list[start..(start + list_rows).min(list.len())].to_vec();
    out.extend(footer);
    out
}

pub(super) fn detail(panel: &SettingsPanel, w: usize, budget: usize) -> Vec<String> {
    let mut out = Vec::new();
    let notice = (!panel.notice.is_empty())
        .then(|| center_line(&clip_line(&paint(Role::Warn, &panel.notice), w), w));
    let reserve = usize::from(notice.is_some());
    if budget >= reserve + 3 {
        if let Some(sel) = panel.rows.get(panel.cursor) {
            if budget >= reserve + 4 {
                out.push(String::new());
            }
            let env = paint(Role::Dim, &format!("env: {}", env_name(&sel.flag.name)));
            let head = format!("{}  {env}", paint(Role::Accent, &sel.flag.name));
            let desc = paint(Role::Value, &sel.flag.description);
            out.extend([
                centered_section("Details", Role::Rule, w),
                center_line(&clip_line(&head, w), w),
                center_line(&clip_line(&desc, w), w),
            ]);
        }
    }
    if let Some(line) = notice.filter(|_| budget >= 1) {
        out.push(line);
    }
    out
}

pub(super) fn apply_save(
    p: &mut SettingsPanel,
    home: &Path,
    name: &str,
    val: Option<bool>,
    dry: bool,
) {
    let verb = match val {
        Some(true) => "on",
        Some(false) => "off",
        None => "reset to default",
    };
    if dry {
        p.notice = format!("dry-run: would set {name} -> {verb} (not saved)");
        return;
    }
    match crate::flags::save(home, name, val) {
        Ok(()) => {
            p.changed = true;
            if let Ok(next) = crate::flags::resolve_all(home) {
                p.update_rows(next);
            }
            p.notice = format!("{name} -> {verb}");
        }
        Err(cause) => p.notice = format!("could not save {name}: {cause}"),
    }
}
