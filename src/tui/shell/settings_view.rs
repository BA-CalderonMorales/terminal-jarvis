//! SettingsView: grouped renderer for `SettingsPanel` with solid focus bar.

use super::SettingsPanel;
use crate::flags::{env_name, Resolved, Source, Stage};
use crate::tui::screen::{active_theme, clip_line, paint, section, selected_row, Role};

pub(super) fn lines(panel: &SettingsPanel, inner: usize) -> Vec<String> {
    if panel.rows.is_empty() {
        return vec![paint(Role::Dim, "No optional features yet.")];
    }
    let mut out = list_lines(panel, inner);
    out.extend(render_notice_and_detail(panel, inner, 5, true));
    out
}

pub(super) fn list_lines(panel: &SettingsPanel, inner: usize) -> Vec<String> {
    let w = inner.min(92);
    let name_w = panel
        .rows
        .iter()
        .map(|r| r.flag.name.len())
        .max()
        .unwrap_or(0);
    let lbl = paint(Role::Label, "theme");
    let cur = paint(Role::Accent, active_theme());
    let tip = paint(Role::Dim, "(press t to preview and cycle)");
    let mut out = vec![
        section("Appearance", Role::Accent, w),
        clip_line(&format!("  {lbl}  {cur}  {tip}"), w),
        String::new(),
    ];
    let (mut feat, mut labs) = (false, false);
    for (i, row) in panel.rows.iter().enumerate() {
        if row.flag.stage != Stage::Labs && !feat {
            out.push(section("Features", Role::Accent, w));
            feat = true;
        } else if row.flag.stage == Stage::Labs && !labs {
            if feat {
                out.push(String::new());
            }
            out.push(section("Labs", Role::Accent2, w));
            out.push(paint(Role::Dim, "  experimental, off by default"));
            labs = true;
        }
        out.push(render_row(row, i == panel.cursor, name_w, w));
    }
    out
}

pub(super) fn render_notice_and_detail(
    panel: &SettingsPanel,
    inner: usize,
    budget: usize,
    pad: bool,
) -> Vec<String> {
    let w = inner.min(92);
    let mut out = Vec::new();
    let notice = (!panel.notice.is_empty())
        .then(|| clip_line(&paint(Role::Warn, &format!("  {}", panel.notice)), w));
    let reserve = usize::from(notice.is_some());
    if let Some(sel) = panel.rows.get(panel.cursor) {
        if budget >= reserve + 3 {
            if pad && budget >= reserve + 4 {
                out.push(String::new());
            }
            let env = paint(Role::Dim, &format!("env: {}", env_name(&sel.flag.name)));
            let head = format!("  {}  {env}", paint(Role::Accent, &sel.flag.name));
            let desc = format!("  {}", paint(Role::Value, &sel.flag.description));
            out.push(paint(Role::Rule, &"─".repeat(w)));
            out.push(clip_line(&head, w));
            out.push(clip_line(&desc, w));
        }
    }
    if let Some(line) = notice.filter(|_| budget >= 1) {
        out.push(line);
    }
    out
}

fn render_row(row: &Resolved, focused: bool, name_w: usize, w: usize) -> String {
    let state = if row.enabled { "[on ]" } else { "[off]" };
    let label = format!("{:<name_w$}", row.flag.name);
    let src = format!("({})", row.source.as_str());
    if focused {
        let plain = format!("▸ {state}  {label}  {}  {src}", row.flag.description);
        return selected_row(&plain, w);
    }
    let chip = paint(if row.enabled { Role::Ok } else { Role::Dim }, state);
    let sr = if row.source == Source::Env {
        Role::Warn
    } else {
        Role::Dim
    };
    let name = paint(Role::Label, &label);
    let desc = paint(Role::Dim, &row.flag.description);
    let s = paint(sr, &src);
    clip_line(&format!("  {chip}  {name}  {desc}  {s}"), w)
}
