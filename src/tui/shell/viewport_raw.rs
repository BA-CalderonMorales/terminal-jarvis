//! ViewportRaw: raw-mode composer session over frozen chrome with mode-colored
//! hairline, inline cursor tracking, ghost completion, and ^O/^P/^T shortcuts.

use super::cmd_palette_run::{self, PalettePick};
use super::view::EditorDraft;
use super::viewport_chrome::ViewportState;
use super::viewport_nav::{self, Flow, Mode};
use crate::tui::input::{read_key, Editor, Key};
use crate::tui::screen::Align;

pub struct Session<'a> {
    pub state: &'a ViewportState,
    pub section: &'a str,
    pub hint: &'a str,
    pub body: &'a [String],
    pub history: &'a [String],
    pub offset: &'a mut usize,
    pub draft: &'a mut EditorDraft,
    pub names: &'a [String],
}

pub enum PromptResult {
    Input(String),
    ThemeCycled,
    Dead,
}

pub fn run(
    session: &mut Session<'_>,
    align: Align,
    refresh: &mut dyn FnMut() -> ViewportState,
) -> PromptResult {
    let saved = session.draft.take();
    let mut editor = Editor::default();
    if !saved.text.is_empty() {
        editor.restore(&saved.text, saved.cursor);
    }
    let mut mode = if saved.normal {
        Mode::Normal
    } else {
        Mode::Insert
    };
    let mut history_at = session.history.len();
    loop {
        super::viewport_paint::paint_prompt(session, &editor, mode, align);
        let next = read_key().unwrap_or(Key::Dead);
        if next == Key::Resized {
            let rows = crate::tui::screen::size().body_rows();
            *session.offset = crate::tui::screen::clamp(*session.offset, session.body.len(), rows);
        }
        match viewport_nav::key(&mut mode, &mut editor, next, session, history_at) {
            Flow::Continue(next_at) => history_at = next_at,
            Flow::CycleTheme => {
                save_draft(&editor, mode == Mode::Normal, session.draft);
                crate::tui::screen::cycle_theme();
                return PromptResult::ThemeCycled;
            }
            Flow::Palette => match cmd_palette_run::open(session.state, refresh) {
                PalettePick::Run(cmd) => {
                    save_draft(&editor, mode == Mode::Normal, session.draft);
                    return PromptResult::Input(cmd);
                }
                PalettePick::Prefill { text, themed } => {
                    editor.rewrite(&text);
                    mode = Mode::Insert;
                    if themed {
                        save_draft(&editor, false, session.draft);
                        return PromptResult::ThemeCycled;
                    }
                }
                PalettePick::Closed { themed } if themed => {
                    save_draft(&editor, mode == Mode::Normal, session.draft);
                    return PromptResult::ThemeCycled;
                }
                PalettePick::Closed { .. } => {}
            },
            Flow::Submit(line) => {
                save_draft(&editor, mode == Mode::Normal, session.draft);
                return PromptResult::Input(line);
            }
            Flow::Dead => return PromptResult::Dead,
        }
    }
}

fn save_draft(editor: &Editor, normal: bool, out: &mut EditorDraft) {
    if !editor.line().is_empty() || normal {
        *out = EditorDraft {
            text: editor.line().to_string(),
            cursor: editor.cursor(),
            normal,
        };
    }
}

pub(super) fn normal_hint() -> &'static str {
    "esc/i insert · jk scroll · h home · l agents · s status · , settings · ? help · q quit"
}
