//! CmdPalette: pure state machine for the ^O Command Palette overlay.

use crate::tui::input::Key;

pub const HINT: &str = "↑↓ move · type to filter · enter run · ^U clear · esc close";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaletteItem {
    pub group: &'static str,
    pub label: String,
    pub shortcut: &'static str,
    pub detail: String,
    pub command: String,
    pub prefill: bool,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Step {
    Continue,
    Run(String),
    Prefill(String),
    CycleTheme,
    Close,
}

pub struct CmdPalette {
    pub items: Vec<PaletteItem>,
    pub filter: String,
    pub cursor: usize,
}

impl CmdPalette {
    pub fn new(active: &str, theme: &str) -> Self {
        Self {
            items: super::cmd_palette_items::build(active, theme),
            filter: String::new(),
            cursor: 0,
        }
    }

    pub fn shown(&self) -> Vec<&PaletteItem> {
        let q = self.filter.to_lowercase();
        self.items
            .iter()
            .filter(|it| {
                q.is_empty()
                    || it.label.to_lowercase().contains(&q)
                    || it.command.to_lowercase().contains(&q)
                    || it.detail.to_lowercase().contains(&q)
                    || it.group.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn selected(&self) -> Option<&PaletteItem> {
        self.shown().get(self.cursor).copied()
    }

    pub fn step(&mut self, key: Key) -> Step {
        match key {
            Key::Escape | Key::Dead | Key::Interrupt | Key::Ctrl('o') => return Step::Close,
            Key::Ctrl('t') => return Step::CycleTheme,
            Key::Enter => {
                return match self.selected() {
                    Some(item) if item.prefill => Step::Prefill(item.command.clone()),
                    Some(item) => Step::Run(item.command.clone()),
                    None => Step::Continue,
                }
            }
            Key::Up | Key::Ctrl('p') => self.cursor = self.cursor.saturating_sub(1),
            Key::Down | Key::Ctrl('n') => self.cursor = self.cursor.saturating_add(1),
            Key::PageUp => self.cursor = self.cursor.saturating_sub(8),
            Key::PageDown => self.cursor = self.cursor.saturating_add(8),
            Key::Backspace => {
                self.filter.pop();
                self.cursor = 0;
            }
            Key::ClearLine => {
                self.filter.clear();
                self.cursor = 0;
            }
            Key::Char(c) if !c.is_control() => {
                self.filter.push(c);
                self.cursor = 0;
            }
            _ => {}
        }
        self.cursor = self.cursor.min(self.shown().len().saturating_sub(1));
        Step::Continue
    }
}

#[cfg(test)]
#[path = "../tests/cmd_palette.rs"]
mod tests;
