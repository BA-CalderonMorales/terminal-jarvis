//! Picker: interactive fleet switcher with live filtering, keyboard cursor,
//! and direct actions (Enter switch, ^R run, ^S inspect, ^I install).

use crate::contracts::Harness;
use crate::tui::input::Key;
use std::collections::BTreeSet;

#[path = "picker_detail.rs"]
mod detail;
#[path = "picker_empty.rs"]
mod empty;
#[path = "picker_run.rs"]
mod run;
#[path = "picker_text.rs"]
mod text;
#[path = "picker_view.rs"]
mod view;

pub use run::{choose, filter, listing, Picked};
pub const HINT: &str = "↑↓ move · enter use · ^R run · ^S show · ^I install · esc close";

#[derive(Debug, Eq, PartialEq)]
pub enum Step {
    Continue,
    Select(usize),
    Run(usize),
    Show(usize),
    Install(usize),
    CycleTheme,
    Close,
}

pub struct Picker<'a> {
    harnesses: &'a [Harness],
    active: Option<String>,
    ready: BTreeSet<String>,
    pub filter: String,
    pub cursor: usize,
}

impl<'a> Picker<'a> {
    pub fn new(
        harnesses: &'a [Harness],
        active: Option<String>,
        ready: BTreeSet<String>,
        filter: Option<&str>,
    ) -> Self {
        Self {
            harnesses,
            active,
            ready,
            filter: filter.unwrap_or("").into(),
            cursor: 0,
        }
    }

    pub fn step(&mut self, key: Key) -> Step {
        match key {
            Key::Escape | Key::Dead | Key::Interrupt => return Step::Close,
            Key::Enter => return self.pick_with(Step::Select),
            Key::Ctrl('r') => return self.pick_with(Step::Run),
            Key::Ctrl('s') => return self.pick_with(Step::Show),
            Key::Char('\t') => return self.pick_with(Step::Install),
            Key::Ctrl('t') => return Step::CycleTheme,
            Key::Up | Key::Ctrl('p') => self.cursor = self.cursor.saturating_sub(1),
            Key::Down | Key::Ctrl('n') => self.cursor = self.cursor.saturating_add(1),
            Key::PageUp => self.cursor = self.cursor.saturating_sub(10),
            Key::PageDown => self.cursor = self.cursor.saturating_add(10),
            Key::Backspace => {
                self.filter.pop();
                self.cursor = 0;
            }
            Key::ClearLine => {
                self.filter.clear();
                self.cursor = 0;
            }
            Key::Char(d) if self.filter.is_empty() && d.is_ascii_digit() => {
                let idx = d.to_digit(10).unwrap_or(0) as usize;
                if idx > 0 && idx <= self.harnesses.len() {
                    return Step::Select(idx - 1);
                }
            }
            Key::Char(c) if !c.is_control() => {
                self.filter.push(c);
                self.cursor = 0;
            }
            _ => {}
        }
        self.clamp();
        Step::Continue
    }
}

#[cfg(test)]
#[path = "../tests/picker_fixture.rs"]
mod fixture;

#[cfg(test)]
#[path = "../tests/picker_overlay.rs"]
mod tests;
