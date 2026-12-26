//! Viewport prompt: paints the composed frame and reads one line. In a
//! usable viewport the read is a raw-mode key session with scroll and an
//! in-frame editor; anything else falls back to the classic line reader.

use crate::contracts::Harness;
use std::path::Path;

pub fn welcome(harnesses: &[Harness], catalog_root: &Path, state_home: &Path) -> Vec<String> {
    let o = crate::tui::home::collect(harnesses, catalog_root, state_home);
    let inner = crate::tui::screen::size().inner_cols();
    crate::tui::screen::welcome(&o.name, o.ready, o.total, inner)
}

pub use super::viewport_paint::paint_with_state;

pub fn prompt(
    state_loop: &mut super::state::LoopState,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
) -> Option<String> {
    let state = super::viewport_chrome::ViewportState::collect(
        &state_loop.indicator,
        harnesses,
        catalog_root,
        state_home,
    );
    paint_with_state(
        &state,
        &state_loop.hint,
        &state_loop.body,
        state_loop.offset,
        state_loop.bottom,
    );
    let names: Vec<String> = harnesses
        .iter()
        .map(|harness| harness.name.clone())
        .collect();
    let mut session = super::viewport_raw::Session {
        state: &state,
        hint: &state_loop.hint,
        body: &state_loop.body,
        history: &state_loop.history,
        offset: &mut state_loop.offset,
        draft: &mut state_loop.draft,
        names: &names,
    };
    match crate::tui::term::enable_raw() {
        Some(_guard) => super::viewport_raw::run(&mut session, state_loop.bottom),
        None => crate::tui::input::raw_line(),
    }
}

/// Chat-mode boot banner: the welcome frame above the first prompt.
pub fn chat_banner(harnesses: &[Harness], catalog_root: &Path, state_home: &Path) {
    let mut out = std::io::stdout();
    crate::tui::home::render(&mut out, harnesses, catalog_root, state_home);
}

/// The scroll offset that follows the bottom of `body`.
pub fn pinned(body: &[String]) -> usize {
    crate::tui::screen::max_offset(body.len(), crate::tui::screen::size().body_rows())
}
