//! Viewport prompt: composes the Command Center frame once cleanly without
//! double-painting and reads one user action.

use crate::contracts::Harness;
use std::path::Path;

pub fn welcome(harnesses: &[Harness], catalog_root: &Path, state_home: &Path) -> Vec<String> {
    let inner = crate::tui::screen::size().inner_cols();
    super::home_view::render(harnesses, catalog_root, state_home, inner)
}

pub use super::viewport_paint::paint_with_state;

pub fn prompt(
    state_loop: &mut super::state::LoopState,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
) -> Option<String> {
    let names: Vec<String> = harnesses.iter().map(|h| h.name.clone()).collect();
    loop {
        let chrome = super::viewport_chrome::ViewportState::collect(
            &state_loop.indicator,
            harnesses,
            catalog_root,
            state_home,
        );
        let Some(_guard) = crate::tui::term::enable_raw() else {
            paint_with_state(
                &chrome,
                state_loop.view.title(),
                &state_loop.hint,
                &state_loop.body,
                state_loop.offset,
                state_loop.align,
                false,
            );
            return crate::tui::input::raw_line();
        };
        let mut session = super::viewport_raw::Session {
            state: &chrome,
            section: state_loop.view.title(),
            hint: &state_loop.hint,
            body: &state_loop.body,
            history: &state_loop.history,
            offset: &mut state_loop.offset,
            draft: &mut state_loop.draft,
            names: &names,
        };
        let ind = state_loop.indicator.clone();
        let mut refresh = || {
            super::viewport_chrome::ViewportState::collect(
                &ind,
                harnesses,
                catalog_root,
                state_home,
            )
        };
        match super::viewport_raw::run(&mut session, state_loop.align, &mut refresh) {
            super::viewport_raw::PromptResult::Input(line) => return Some(line),
            super::viewport_raw::PromptResult::ThemeCycled => {
                if let Some(body) = state_loop
                    .view
                    .rerender(harnesses, catalog_root, state_home)
                {
                    state_loop.body = body;
                }
            }
            super::viewport_raw::PromptResult::Dead => return None,
        }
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
