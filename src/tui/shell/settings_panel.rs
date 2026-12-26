//! SettingsPanel: pure state machine for the TUI settings overlay.

use crate::flags::{env_name, Resolved, Source};
use crate::tui::input::Key;

#[path = "settings_view.rs"]
mod view;

pub const HINT: &str = "↑↓/jk move · space/enter toggle · r reset · esc/q close";

#[derive(Debug, Eq, PartialEq)]
pub enum Step {
    Continue,
    Toggle { name: String, on: bool },
    Reset { name: String },
    Close,
}

pub struct SettingsPanel {
    pub rows: Vec<Resolved>,
    pub cursor: usize,
    pub notice: String,
    pub changed: bool,
}

impl SettingsPanel {
    pub fn new(rows: Vec<Resolved>) -> Self {
        let mut panel = Self {
            rows: Vec::new(),
            cursor: 0,
            notice: String::new(),
            changed: false,
        };
        panel.update_rows(rows);
        panel
    }

    pub fn update_rows(&mut self, mut rows: Vec<Resolved>) {
        rows.sort_by_key(|r| (r.flag.stage as u8, r.flag.name.clone()));
        self.cursor = self.cursor.min(rows.len().saturating_sub(1));
        self.rows = rows;
    }

    pub fn step(&mut self, key: Key) -> Step {
        match key {
            Key::Escape | Key::Interrupt | Key::Dead | Key::Char('q') => Step::Close,
            Key::Up | Key::Char('k') => self.move_to(self.cursor.saturating_sub(1)),
            Key::Down | Key::Char('j') => self.move_to(self.cursor.saturating_add(1)),
            Key::PageUp => self.move_to(self.cursor.saturating_sub(6)),
            Key::PageDown => self.move_to(self.cursor.saturating_add(6)),
            Key::Char('g') => self.move_to(0),
            Key::Char('G') => self.move_to(self.rows.len().saturating_sub(1)),
            Key::Enter | Key::Char(' ') => self.change(false),
            Key::Char('r') => self.change(true),
            _ => Step::Continue,
        }
    }

    fn move_to(&mut self, target: usize) -> Step {
        self.cursor = target.min(self.rows.len().saturating_sub(1));
        self.notice.clear();
        Step::Continue
    }

    fn change(&mut self, reset: bool) -> Step {
        let Some(row) = self.rows.get(self.cursor) else {
            return Step::Continue;
        };
        if row.source == Source::Env {
            let var = env_name(&row.flag.name);
            self.notice = format!("{} is pinned by {var} for this session", row.flag.name);
            return Step::Continue;
        }
        self.notice.clear();
        let name = row.flag.name.clone();
        if reset {
            Step::Reset { name }
        } else {
            Step::Toggle {
                name,
                on: !row.enabled,
            }
        }
    }

    pub fn lines(&self, inner: usize) -> Vec<String> {
        view::lines(self, inner)
    }

    pub fn offset(&self, total_lines: usize, body_rows: usize) -> usize {
        let span = total_lines.saturating_sub(body_rows);
        let focus = view::cursor_line(self);
        let start = focus.saturating_add(1).saturating_sub(body_rows).min(span);
        span - start
    }
}

#[cfg(test)]
#[path = "../tests/settings_panel.rs"]
mod tests;
