//! PickerView: visible fleet list and window math for `Picker`.

use super::Picker;
use crate::contracts::Harness;
use crate::tui::switcher::MIN_DESCRIPTION;

impl<'a> Picker<'a> {
    pub fn shown(&self) -> Vec<(usize, &'a Harness)> {
        let needle = self.filter.to_lowercase();
        self.harnesses
            .iter()
            .enumerate()
            .filter(|(_, harness)| {
                needle.is_empty()
                    || harness.name.to_lowercase().contains(&needle)
                    || harness.description.to_lowercase().contains(&needle)
            })
            .collect()
    }

    pub fn selected(&self) -> Option<&'a Harness> {
        self.shown().get(self.cursor).map(|(_, harness)| *harness)
    }

    pub(crate) fn clamp(&mut self) {
        let len = self.shown().len();
        self.cursor = self.cursor.min(len.saturating_sub(1));
    }

    pub(crate) fn position(&self, name: &str) -> usize {
        self.harnesses
            .iter()
            .position(|harness| harness.name == name)
            .unwrap_or(0)
    }

    pub(crate) fn pick_with(&self, wrap: fn(usize) -> super::Step) -> super::Step {
        self.selected()
            .map_or(super::Step::Continue, |h| wrap(self.position(&h.name)))
    }

    pub fn rows(&self, inner: usize) -> Vec<String> {
        let shown = self.shown();
        let row_w = inner.min(92);
        let max_name = shown
            .iter()
            .map(|(_, h)| crate::tui::screen::visible_width(&h.name))
            .max()
            .unwrap_or(0);
        let num_w = shown
            .iter()
            .map(|(i, _)| (i + 1).to_string().len())
            .max()
            .unwrap_or(2)
            .max(2);
        let mark = self
            .active
            .as_ref()
            .map_or(0, |_| crate::tui::screen::visible_width(row::CURRENT));
        let chip_col = 4 + row::CHIP;
        let base = 2 + num_w + 2 + mark;
        let show_chip = base + max_name + chip_col <= row_w;
        let fixed = base + if show_chip { chip_col } else { 0 };
        let name_w = max_name.min(row_w.saturating_sub(fixed));
        let room = row_w
            .checked_sub(fixed + name_w + 2)
            .filter(|r| *r >= MIN_DESCRIPTION);
        let layout = row::RowLayout {
            name_w,
            room,
            row_w,
        };
        shown
            .iter()
            .enumerate()
            .map(|(idx, (pos, h))| {
                let chip = show_chip.then(|| crate::tui::switcher::chip(h, &self.ready));
                self.row(*pos + 1, h, chip, idx == self.cursor, layout)
            })
            .collect()
    }

    /// Viewport-sliced picker body with reserved bottom inspector card.
    pub fn window(&self, inner: usize, body_rows: usize) -> Vec<String> {
        super::detail::window(self, inner, body_rows)
    }
}

#[path = "picker_row.rs"]
mod row;

#[cfg(test)]
#[path = "../tests/picker_rows.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/picker_width.rs"]
mod width_tests;
