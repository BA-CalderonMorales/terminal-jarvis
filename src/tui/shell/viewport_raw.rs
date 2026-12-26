//! ViewportRaw: raw-mode composer session over frozen chrome with mode-colored
//! hairline, inline cursor tracking, ghost completion, and ^O/^P/^T shortcuts.

use super::cmd_palette_run::{self, PalettePick};
use super::viewport_chrome::ViewportState;
use super::viewport_nav::{self, Flow, Mode};
use crate::tui::input::{read_key, Editor, Key};

pub struct Session<'a> {
    pub state: &'a ViewportState,
    pub section: &'a str,
    pub hint: &'a str,
    pub body: &'a [String],
    pub history: &'a [String],
    pub offset: &'a mut usize,
    pub draft: &'a mut String,
    pub names: &'a [String],
}

pub enum PromptResult {
    Input(String),
    ThemeCycled,
    Dead,
}

pub fn run(session: &mut Session<'_>, bottom: bool) -> PromptResult {
    let mut editor = Editor::default();
    if !session.draft.is_empty() {
        editor.rewrite(session.draft);
        session.draft.clear();
    }
    let (mut mode, mut history_at) = (Mode::Insert, session.history.len());
    loop {
        super::viewport_paint::paint_prompt(session, &editor, mode, bottom);
        let next = read_key().unwrap_or(Key::Dead);
        if next == Key::Resized {
            let rows = crate::tui::screen::size().body_rows();
            *session.offset = crate::tui::screen::clamp(*session.offset, session.body.len(), rows);
        }
        match viewport_nav::key(&mut mode, &mut editor, next, session, history_at) {
            Flow::Continue(next_at) => history_at = next_at,
            Flow::CycleTheme => {
                save_draft(&editor, session.draft);
                crate::tui::screen::cycle_theme();
                return PromptResult::ThemeCycled;
            }
            Flow::Palette => match cmd_palette_run::open(session.state) {
                PalettePick::Run(cmd) => {
                    save_draft(&editor, session.draft);
                    return PromptResult::Input(cmd);
                }
                PalettePick::Prefill(text) => {
                    editor.rewrite(&text);
                    mode = Mode::Insert;
                }
                PalettePick::Closed => {}
            },
            Flow::Submit(line) => {
                save_draft(&editor, session.draft);
                return PromptResult::Input(line);
            }
            Flow::Dead => return PromptResult::Dead,
        }
    }
}

fn save_draft(editor: &Editor, out: &mut String) {
    if !editor.line().is_empty() {
        *out = editor.line().to_string();
    }
}

pub(super) fn normal_hint() -> &'static str {
    "esc/i insert · jk scroll · l agents · s status · , settings · ^O palette · ? help · q quit"
}
