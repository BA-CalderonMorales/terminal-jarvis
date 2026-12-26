//! CmdPaletteRun: raw-mode event loop for the ^O Command Palette overlay.

use super::cmd_palette::{CmdPalette, Step, HINT};
use super::cmd_palette_view;
use super::viewport_chrome::ViewportState;
use crate::tui::input::{read_key, window_slice, Key};
use crate::tui::screen::{frame, paint, parked, size, Role};
use std::io::Write;

pub enum PalettePick {
    Run(String),
    Prefill(String),
    Closed,
}

pub fn open(chrome: &ViewportState) -> PalettePick {
    let mut palette = CmdPalette::new(&chrome.active, crate::tui::screen::active_theme());
    loop {
        let size = size();
        let inner = size.inner_cols();
        let body = cmd_palette_view::window(&palette, inner, size.body_rows());
        let mut draft = chrome.base_draft("Command Palette", HINT, &body, false);
        let count = format!("{}/{}", palette.shown().len(), palette.items.len());
        draft.composer_left = format!(
            "{} {}",
            paint(Role::Accent2, "PALETTE"),
            paint(Role::Dim, &count)
        );
        draft.composer_right = paint(Role::Accent2, "FILTER");
        draft.composer_role = Role::Accent2;
        let (view, cur) = window_slice(
            &palette.filter,
            palette.filter.chars().count(),
            inner.saturating_sub(2),
        );
        draft.prompt = format!("{} {view}", paint(Role::Accent2, ">"));
        let cells = 3 + cur;
        print!("{}", parked(frame(size, &draft), size, cells));
        std::io::stdout().flush().ok();
        match palette.step(read_key().unwrap_or(Key::Dead)) {
            Step::Run(cmd) => return PalettePick::Run(cmd),
            Step::Prefill(text) => return PalettePick::Prefill(text),
            Step::Close => return PalettePick::Closed,
            Step::Continue => {}
        }
    }
}
