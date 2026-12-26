//! ViewportPaint: the composed frame painted without reading -- the converse
//! loop and the stream repaint between turns while a child owns the wait, so
//! the cursor's place stays honest.

use super::viewport_chrome::ViewportState;
use std::io::Write;

/// Paints using cached chrome so streaming loops never re-scan `$PATH` and
/// diagnostics on every frame.
pub fn paint_with_state(
    state: &ViewportState,
    hint: &str,
    body: &[String],
    offset: usize,
    bottom: bool,
) {
    let _ = std::io::stdout().flush();
    let size = crate::tui::screen::size();
    let mut draft = state.base_draft(hint, body, bottom);
    // A pending decision owns the prompt row: the cursor and the question are
    // the same place, and the modeline hint stands down for it.
    if let Some(question) = crate::tui::input::prompt_for(size.inner_cols()) {
        draft.prompt = question;
        draft.hint = String::new();
        draft.bottom = true;
    }
    draft.offset = offset;
    let cells = crate::tui::screen::visible_width(&draft.prompt) + 1;
    let painted = crate::tui::screen::parked(crate::tui::screen::frame(size, &draft), size, cells);
    print!("{painted}");
    std::io::stdout().flush().ok();
}
