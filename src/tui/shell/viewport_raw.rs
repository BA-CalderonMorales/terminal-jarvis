//! ViewportRaw: one raw-mode prompt session over the frozen chrome. The
//! scroll offset lives in the caller's state (turns and prompts share one).

use super::viewport_chrome::ViewportState;
use super::viewport_nav::{self, Mode};
use crate::tui::input::{read_key, Editor, Key};
use std::io::Write;

/// One raw-mode prompt session over the frozen chrome. The scroll offset lives
/// in the caller's state (turns and prompts share one position).
pub struct Session<'a> {
    pub state: &'a ViewportState,
    pub hint: &'a str,
    pub body: &'a [String],
    pub history: &'a [String],
    pub offset: &'a mut usize,
    pub draft: &'a mut String,
    /// The harness names Tab completes against.
    pub names: &'a [String],
}

pub fn run(session: &mut Session<'_>, bottom: bool) -> Option<String> {
    let mut editor = Editor::default();
    if !session.draft.is_empty() {
        editor.rewrite(session.draft);
        session.draft.clear();
    }
    let mut mode = Mode::Insert;
    let mut history_at = session.history.len();
    loop {
        let size = crate::tui::screen::size();
        let badge = match mode {
            Mode::Normal => " -- NORMAL --",
            Mode::Insert => "",
        };
        let tail = editor.tail_view(session.state.prefix_cells, size.inner_cols());
        let prompt = format!("{}{badge}{tail}", session.state.prefix);
        let hint = match mode {
            Mode::Normal => normal_hint(&prompt, size, *session.offset, session.body.len()),
            Mode::Insert => session.hint,
        };
        let mut draft = session.state.base_draft(hint, session.body, bottom);
        draft.offset = *session.offset;
        draft.prompt = prompt;
        let cells = session.state.prefix_cells
            + crate::tui::screen::visible_width(badge)
            + crate::tui::screen::visible_width(&tail);
        let painted =
            crate::tui::screen::parked(crate::tui::screen::frame(size, &draft), size, cells);
        print!("{painted}");
        std::io::stdout().flush().ok();
        let next = read_key().unwrap_or(Key::Dead);
        if next == Key::Resized {
            let rows = crate::tui::screen::size().body_rows();
            *session.offset = crate::tui::screen::clamp(*session.offset, session.body.len(), rows);
        }
        match viewport_nav::key(&mut mode, &mut editor, next, session, history_at) {
            viewport_nav::Flow::Continue(next_at) => history_at = next_at,
            viewport_nav::Flow::Submit(line) => {
                if !editor.line().is_empty() {
                    *session.draft = editor.line().to_string();
                }
                return Some(line);
            }
            viewport_nav::Flow::Dead => return None,
        }
    }
}

pub(super) fn normal_hint(
    prompt: &str,
    size: crate::tui::screen::Size,
    offset: usize,
    len: usize,
) -> &'static str {
    const LONG: &str = "esc or i to type · l list · s status · , settings · ? help · q quit";
    const SHORT: &str = "esc or i to type";
    let inner = size.inner_cols();
    if inner <= 60 {
        return SHORT;
    }
    let left_w = crate::tui::screen::visible_width(prompt);
    let sb = crate::tui::screen::badge(offset, len, size.body_rows());
    let sb_w = if sb.is_empty() {
        0
    } else {
        crate::tui::screen::visible_width(&sb) + 3
    };
    if left_w + sb_w + crate::tui::screen::visible_width(LONG) + 2 <= inner {
        LONG
    } else {
        SHORT
    }
}
