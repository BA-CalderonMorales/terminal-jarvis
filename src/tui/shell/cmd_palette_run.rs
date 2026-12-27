//! CmdPaletteRun: raw-mode event loop for the ^O Command Palette overlay.

use super::cmd_palette::{CmdPalette, Step, HINT};
use super::cmd_palette_view;
use super::viewport_chrome::ViewportState;
use crate::tui::input::{read_key, window_slice, Key};
use crate::tui::screen::{emit, frame, paint, parked, size, Align, Role};

pub enum PalettePick {
    Run(String),
    Prefill { text: String, themed: bool },
    Closed { themed: bool },
}

pub fn open(initial: &ViewportState, refresh: &mut dyn FnMut() -> ViewportState) -> PalettePick {
    let mut chrome = initial.clone();
    let mut palette = CmdPalette::new(&chrome.active, crate::tui::screen::active_theme());
    let mut themed = false;
    loop {
        let size = size();
        let inner = size.inner_cols();
        let body = cmd_palette_view::window(&palette, inner, size.body_rows());
        let mut draft = chrome.base_draft("Command Palette", HINT, &body, Align::Center);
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
            inner.saturating_sub(4),
        );
        draft.prompt = format!(
            "{} {} {view}",
            paint(Role::Accent2, "▎"),
            paint(Role::Accent2, ">")
        );
        let cells = 5 + cur;
        emit(&parked(frame(size, &draft), size, cells));
        match palette.step(read_key().unwrap_or(Key::Dead)) {
            Step::Run(cmd) => return PalettePick::Run(cmd),
            Step::Prefill(text) => return PalettePick::Prefill { text, themed },
            Step::CycleTheme => {
                let next = crate::tui::screen::cycle_theme();
                palette.items = super::cmd_palette_items::build(&chrome.active, next);
                let len = palette.shown().len();
                palette.cursor = palette.cursor.min(len.saturating_sub(1));
                chrome = refresh();
                themed = true;
            }
            Step::Close => return PalettePick::Closed { themed },
            Step::Continue => {}
        }
    }
}
