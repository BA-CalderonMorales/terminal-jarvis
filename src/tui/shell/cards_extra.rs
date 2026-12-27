//! CardsExtra: centered-stage TUI views for Graveyard and Theme palette card.

#[path = "cards_panel.rs"]
mod panel;

pub use panel::{panel_title, styled_panel};

use crate::cli::wrap;
use crate::contracts::Harness;
use crate::tui::screen::{center_line, centered_section, paint, visible_width, Role};

pub fn graveyard(harnesses: &[Harness], inner: usize) -> String {
    let width = inner;
    let today = crate::catalog::today_utc();
    let title = format!(
        "{}  {}",
        paint(Role::Warn, "◐"),
        paint(Role::Title, "GRAVEYARD")
    );
    let mut lines = vec![
        center_line(&title, width),
        center_line(&paint(Role::Dim, "retired and departing harnesses"), width),
    ];
    let departing: Vec<&Harness> = harnesses.iter().filter(|h| h.sunset.is_some()).collect();
    if departing.is_empty() {
        lines.push(String::new());
        let empty = paint(Role::Dim, "No retired harnesses in this catalog.");
        lines.push(center_line(&empty, width));
        return lines.join("\n");
    }
    lines.push(String::new());
    let head = format!("Departing ({})", departing.len());
    lines.push(centered_section(&head, Role::Warn, width));
    for h in departing {
        let Some(s) = &h.sunset else { continue };
        let adj = h.retirement_adjective(&today).unwrap_or("retired");
        let g = if adj == "retiring" { "◐" } else { "×" };
        let meta = format!(
            "  {} {}  {} {}  {} {}",
            paint(Role::Warn, g),
            paint(Role::Title, &h.name),
            paint(Role::Warn, adj),
            paint(Role::Dim, &s.at),
            paint(Role::Dim, "→"),
            paint(Role::Ok, s.successor())
        );
        if visible_width(&meta) <= width {
            lines.push(meta);
        } else {
            lines.push(format!(
                "  {} {}  {}",
                paint(Role::Warn, g),
                paint(Role::Title, &h.name),
                paint(Role::Warn, adj)
            ));
            let detail = format!("{} → {}", s.at, s.successor());
            for part in wrap(&detail, width.saturating_sub(4)) {
                lines.push(format!("    {}", paint(Role::Ok, &part)));
            }
        }
        for note in wrap(&s.note, width.saturating_sub(6)) {
            lines.push(format!("    {}", paint(Role::Dim, &note)));
        }
    }
    lines.join("\n")
}

pub fn theme_card(notice: &str, inner: usize) -> String {
    let width = inner;
    let active = crate::tui::screen::active_theme();
    let head = format!(
        "{}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, "THEMES")
    );
    let mut lines = vec![
        center_line(&head, width),
        center_line(&paint(Role::Ok, notice), width),
        String::new(),
        centered_section("Available Palettes", Role::Accent2, width),
    ];
    for name in crate::tui::screen::theme_names() {
        let row = if name == active {
            format!(
                "{} {}  {}",
                paint(Role::Accent, "●"),
                paint(Role::Title, name),
                paint(Role::Ok, "active")
            )
        } else {
            format!("{} {}", paint(Role::Dim, "○"), paint(Role::Dim, name))
        };
        lines.push(center_line(&row, width));
    }
    lines.push(String::new());
    let tip = paint(Role::Dim, "press ^T to cycle live · or type theme <name>");
    lines.push(center_line(&tip, width));
    lines.join("\n")
}
