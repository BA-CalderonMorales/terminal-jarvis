//! Screen data shapes: terminal geometry (`Size`) and one composed frame (`Draft`).

use super::roles::Role;

/// Terminal geometry in cells.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Size {
    pub cols: usize,
    pub rows: usize,
}

impl Size {
    pub const MIN_COLS: usize = 20;
    pub const MIN_ROWS: usize = 10;

    pub fn usable(self) -> bool {
        self.cols >= Self::MIN_COLS && self.rows >= Self::MIN_ROWS
    }

    /// Body-zone height after top bar, top rule, composer rule, prompt, and footer.
    pub fn body_rows(self) -> usize {
        self.rows.saturating_sub(5).max(1)
    }

    /// Inner width between the 1-cell breathing margins.
    pub fn inner_cols(self) -> usize {
        self.cols.saturating_sub(2)
    }
}

/// One composed frame. `body` arrives pre-styled; clipping and framing happen in `paint`.
pub struct Draft {
    pub header: String,
    pub cwd: String,
    pub tagline: String,
    pub section: String,
    pub body: Vec<String>,
    pub composer_left: String,
    pub composer_right: String,
    pub composer_role: Role,
    pub prompt: String,
    pub offset: usize,
    pub hint: String,
    pub footer_right: String,
    /// Anchor body to the bottom (logs, transcripts, consent decisions).
    pub bottom: bool,
}

#[cfg(test)]
#[path = "../../tests/screen_size.rs"]
mod tests;
