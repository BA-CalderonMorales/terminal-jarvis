//! SettingsView: grouped renderer for `SettingsPanel` with focused detail card.

use super::SettingsPanel;
use crate::flags::{env_name, Resolved, Source, Stage};
use crate::tui::screen::{clip_line, paint, section, Role};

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

pub(super) fn lines(panel: &SettingsPanel, inner: usize) -> Vec<String> {
    let width = inner.min(88);
    if panel.rows.is_empty() {
        return vec![paint(Role::Dim, "No optional features yet.")];
    }
    let name_w = panel
        .rows
        .iter()
        .map(|r| r.flag.name.len())
        .max()
        .unwrap_or(0);
    let mut out = Vec::new();
    let (mut feat, mut labs) = (false, false);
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
    if let Some(sel) = panel.rows.get(panel.cursor) {
        let env = paint(Role::Dim, &format!("env: {}", env_name(&sel.flag.name)));
        let head = format!("  {}  {env}", paint(Role::Accent, &sel.flag.name));
        let desc = format!("  {}", paint(Role::Value, &sel.flag.description));
        out.push(String::new());
        out.push(paint(Role::Rule, &"─".repeat(width)));
        out.push(clip_line(&head, inner));
        out.push(clip_line(&desc, inner));
    }
    if !panel.notice.is_empty() {
        let note = paint(Role::Warn, &format!("  {}", panel.notice));
        out.push(clip_line(&note, inner));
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
