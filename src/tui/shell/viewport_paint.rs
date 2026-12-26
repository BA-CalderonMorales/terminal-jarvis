//! ViewportPaint: paints the composed frame without reading -- used during
//! streaming runs, converse turns, and live consent prompts.

use super::viewport_chrome::ViewportState;
use crate::tui::screen::{paint, Role};
use std::io::Write;

/// Paints using cached chrome so streaming loops never re-scan PATH per frame.
pub fn paint_with_state(
    state: &ViewportState,
    section: &str,
    hint: &str,
    body: &[String],
    offset: usize,
    bottom: bool,
) {
    let _ = std::io::stdout().flush();
    let size = crate::tui::screen::size();
    let mut draft = state.base_draft(section, hint, body, bottom);
    if let Some(question) = crate::tui::input::prompt_for(size.inner_cols().saturating_sub(2)) {
        let badge = if question.contains("[y/N]") {
            "y/N"
        } else if question.contains("[Y/n]") {
            "Y/n"
        } else {
            "y / n"
        };
        draft.composer_left = paint(Role::Warn, "CONFIRM ACTION");
        draft.composer_right = paint(Role::Warn, badge);
        draft.composer_role = Role::Warn;
        draft.prompt = format!("{} {question}", paint(Role::Warn, "?"));
        draft.hint = "y confirm · n cancel · esc abort".to_string();
        draft.bottom = true;
    } else if bottom {
        draft.composer_right = paint(Role::Accent, "RUNNING");
        draft.composer_role = Role::Accent;
    }
    draft.offset = offset;
    let cells = crate::tui::screen::visible_width(&draft.prompt) + 1;
    let painted = crate::tui::screen::parked(crate::tui::screen::frame(size, &draft), size, cells);
    print!("{painted}");
    std::io::stdout().flush().ok();
}

/// Paints the live composer row with inline cursor tracking and ghost completion.
pub fn paint_prompt(
    s: &super::viewport_raw::Session<'_>,
    ed: &crate::tui::input::Editor,
    mode: super::viewport_nav::Mode,
    bottom: bool,
) {
    use crate::tui::screen::{frame, parked, visible_width};
    let sz = crate::tui::screen::size();
    let budget = sz.inner_cols().saturating_sub(s.state.prefix_cells);
    let (view, cursor_cells) = ed.view_window(budget);
    let ghost = (mode == super::viewport_nav::Mode::Insert && ed.at_end())
        .then(|| super::complete::ghost(ed.line(), s.names))
        .flatten()
        .filter(|g| visible_width(&view) + visible_width(g) <= budget)
        .map(|g| paint(Role::Dim, &g))
        .unwrap_or_default();
    let hint = if mode == super::viewport_nav::Mode::Normal {
        super::viewport_raw::normal_hint()
    } else {
        s.hint
    };
    let mut draft = s.state.base_draft(s.section, hint, s.body, bottom);
    draft.offset = *s.offset;
    draft.prompt = format!("{}{view}{ghost}", s.state.prefix);
    if mode == super::viewport_nav::Mode::Normal {
        draft.composer_left = paint(Role::Warn, "NORMAL");
        draft.composer_right = paint(Role::Warn, "esc or i to type");
        draft.composer_role = Role::Warn;
    }
    let cells = s.state.prefix_cells + cursor_cells;
    print!("{}", parked(frame(sz, &draft), sz, cells));
    std::io::stdout().flush().ok();
}
