//! CardsPanel: wraps canonical diagnostic text (`gate`, `auth`, `config`,
//! `cache`, `security`, `current`) into a centered, themed TUI card without
//! raw CLI `+---+` borders.

use crate::cli::args::Action;
use crate::cli::wrap;
use crate::tui::screen::{center_line, centered_section, paint, visible_width, Role};

pub fn panel_title(action: &Action) -> &'static str {
    match action {
        Action::Current => "Active Harness",
        Action::Gate(_) => "Security Gate",
        Action::Security(_) => "Security",
        Action::Auth(_) => "Auth",
        Action::Config(_) => "Config",
        Action::Cache(_) => "Cache",
        Action::Version { .. } => "Version",
        Action::SelfUpdate { .. } => "Self-Update",
        _ => "Info",
    }
}

pub fn styled_panel(title: &str, raw: &str, inner: usize) -> String {
    let width = inner;
    let head = format!(
        "{}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, &title.to_uppercase())
    );
    let mut lines = vec![
        center_line(&head, width),
        String::new(),
        centered_section(title, Role::Accent2, width),
    ];
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.chars().all(|c| "-=+".contains(c)) {
            continue;
        }
        let clean = t.trim_matches('|').trim();
        if let Some((k, v)) = clean.split_once(": ").or_else(|| clean.split_once(" = ")) {
            let (k, v) = (k.trim(), v.trim());
            let role = value_role(v);
            if visible_width(v) <= width.saturating_sub(20) {
                let lbl = paint(Role::Label, &format!("{k:<16}"));
                lines.push(format!("  {lbl}  {}", paint(role, v)));
            } else {
                lines.push(format!("  {}", paint(Role::Label, k)));
                for part in wrap(v, width.saturating_sub(4)) {
                    lines.push(format!("    {}", paint(role, &part)));
                }
            }
        } else {
            for part in wrap(clean, width.saturating_sub(2)) {
                lines.push(format!("  {}", paint(Role::Value, &part)));
            }
        }
    }
    lines.join("\n")
}

fn value_role(v: &str) -> Role {
    let low = v.to_ascii_lowercase();
    if low.starts_with("enabled") || low.starts_with("ready") || low == "ok" || low == "passed" {
        Role::Ok
    } else if low.starts_with("disabled") || low.starts_with("missing") || low.starts_with("warn") {
        Role::Warn
    } else {
        Role::Value
    }
}
