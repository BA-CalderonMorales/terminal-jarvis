//! SettingsView: grouped renderer for `SettingsPanel` with focused detail card.

use super::SettingsPanel;
use crate::flags::{env_name, Resolved, Source, Stage};
use crate::tui::screen::{clip_line, paint, section, Role};

pub(super) fn lines(panel: &SettingsPanel, inner: usize) -> Vec<String> {
    if panel.rows.is_empty() {
        return vec![paint(Role::Dim, "No optional features yet.")];
    }
    let mut out = list_lines(panel, inner);
    out.extend(render_notice_and_detail(panel, inner, 5, true));
    out
}

pub(super) fn list_lines(panel: &SettingsPanel, inner: usize) -> Vec<String> {
    let width = inner.min(88);
    let name_w = panel
        .rows
        .iter()
        .map(|r| r.flag.name.len())
        .max()
        .unwrap_or(0);
    let (mut out, mut feat, mut labs) = (Vec::new(), false, false);
    for (i, row) in panel.rows.iter().enumerate() {
        if row.flag.stage != Stage::Labs && !feat {
            out.push(section("Features", Role::Accent, width));
            feat = true;
        }
        if row.flag.stage == Stage::Labs && !labs {
            if !out.is_empty() {
                out.push(String::new());
            }
            out.push(section("Labs", Role::Accent2, width));
            out.push(paint(Role::Dim, "  experimental, off by default"));
            labs = true;
        }
        out.push(render_row(row, i == panel.cursor, name_w, inner));
    }
    out
}

pub(super) fn render_notice_and_detail(
    panel: &SettingsPanel,
    inner: usize,
    budget: usize,
    pad: bool,
) -> Vec<String> {
    let width = inner.min(88);
    let mut out = Vec::new();
    let notice = (!panel.notice.is_empty())
        .then(|| clip_line(&paint(Role::Warn, &format!("  {}", panel.notice)), inner));
    let reserve = usize::from(notice.is_some());
    if let Some(sel) = panel.rows.get(panel.cursor) {
        if budget >= reserve + 3 {
            if pad && budget >= reserve + 4 {
                out.push(String::new());
            }
            let env = paint(Role::Dim, &format!("env: {}", env_name(&sel.flag.name)));
            let head = format!("  {}  {env}", paint(Role::Accent, &sel.flag.name));
            let desc = format!("  {}", paint(Role::Value, &sel.flag.description));
            out.push(paint(Role::Rule, &"─".repeat(width)));
            out.push(clip_line(&head, inner));
            out.push(clip_line(&desc, inner));
        }
    }
    if let Some(line) = notice {
        if budget >= 1 {
            out.push(line);
        }
    }
    out
}

fn render_row(row: &Resolved, focused: bool, name_w: usize, inner: usize) -> String {
    let ptr = if focused {
        paint(Role::Accent, "▸")
    } else {
        " ".into()
    };
    let chip = paint(
        if row.enabled { Role::Ok } else { Role::Dim },
        if row.enabled { "[on ]" } else { "[off]" },
    );
    let label = format!("{:<name_w$}", row.flag.name);
    let name = paint(if focused { Role::Title } else { Role::Label }, &label);
    let desc = paint(
        if focused { Role::Value } else { Role::Dim },
        &row.flag.description,
    );
    let src_role = if row.source == Source::Env {
        Role::Warn
    } else {
        Role::Dim
    };
    let src = paint(src_role, &format!("({})", row.source.as_str()));
    clip_line(&format!("{ptr} {chip}  {name}  {desc}  {src}"), inner)
}
