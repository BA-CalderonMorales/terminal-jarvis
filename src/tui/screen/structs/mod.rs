//! Screen data shapes: terminal geometry (`Size`), body alignment (`Align`),
//! and one composed frame (`Draft`).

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

    /// Full horizontal inner width between 1-cell breathing side margins.
    pub fn inner_cols(self) -> usize {
        self.cols.saturating_sub(2)
    }

    /// 1-cell left breathing margin whenever width allows both sides.
    pub fn side_margin(self) -> usize {
        usize::from(self.cols >= self.inner_cols() + 2)
    }
}

/// Vertical and horizontal placement of the body zone inside the full-width canvas.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Align {
    /// Center vertically when content fits, and center narrower blocks horizontally.
    Center,
    /// Anchor to the top rail (long scrollable lists).
    #[default]
    Top,
    /// Anchor to the bottom rail without horizontal recentering (long streams).
    Bottom,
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
    pub align: Align,
}

#[cfg(test)]
#[path = "../../tests/screen_size.rs"]
mod tests;
