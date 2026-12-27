//! ViewportPaint: paints composed frames atomically via DEC 2026 synchronized
//! output -- tactile left accent rail, live empty placeholder, and stream pulse.

use super::viewport_chrome::ViewportState;
use crate::tui::screen::{emit, emit_hidden, frame, paint, parked, visible_width, Align, Role};
use std::sync::atomic::{AtomicUsize, Ordering};

const PULSE: [&str; 4] = ["◇", "◈", "◆", "◈"];
static STREAM_TICK: AtomicUsize = AtomicUsize::new(0);

/// Paints using cached chrome during idle fallback or active background runs.
pub fn paint_with_state(
    state: &ViewportState,
    section: &str,
    hint: &str,
    body: &[String],
    offset: usize,
    align: Align,
    running: bool,
) {
    let size = crate::tui::screen::size();
    let mut draft = state.base_draft(section, hint, body, align);
    draft.offset = offset;
    if let Some(q) = crate::tui::input::prompt_for(size.inner_cols().saturating_sub(4)) {
        let badge = if q.contains("[y/N]") {
            "y/N"
        } else if q.contains("[Y/n]") {
            "Y/n"
        } else {
            "y / n"
        };
        draft.composer_left = paint(Role::Warn, "CONFIRM ACTION");
        draft.composer_right = paint(Role::Warn, badge);
        draft.composer_role = Role::Warn;
        draft.prompt = format!("{} {} {q}", paint(Role::Warn, "▎"), paint(Role::Warn, "?"));
        draft.hint = "y confirm · n cancel · esc abort".into();
        let cells = visible_width(&draft.prompt) + 1;
        return emit(&parked(frame(size, &draft), size, cells));
    }
    if running {
        let g = PULSE[STREAM_TICK.fetch_add(1, Ordering::Relaxed) % PULSE.len()];
        draft.composer_right = paint(Role::Accent, &format!("{g} RUNNING"));
        draft.composer_role = Role::Accent;
        draft.prompt = format!(
            "{} {} {}",
            paint(Role::Accent, "▎"),
            paint(Role::Accent, g),
            paint(Role::Dim, "working in background · esc or ^C to cancel")
        );
        return emit_hidden(&frame(size, &draft));
    }
    let cells = visible_width(&draft.prompt) + 1;
    emit(&parked(frame(size, &draft), size, cells));
}

/// Paints the live composer row with left accent rail, inline cursor, and ghost/placeholder.
pub fn paint_prompt(
    s: &super::viewport_raw::Session<'_>,
    ed: &crate::tui::input::Editor,
    mode: super::viewport_nav::Mode,
    align: Align,
) {
    let sz = crate::tui::screen::size();
    let budget = sz.inner_cols().saturating_sub(s.state.prefix_cells);
    let (view, cursor_cells) = ed.view_window(budget);
    let normal = mode == super::viewport_nav::Mode::Normal;
    let ghost = if !normal && ed.line().is_empty() && budget >= 34 {
        paint(Role::Dim, "type a command, harness, or ^O palette")
    } else if !normal && ed.at_end() {
        super::complete::ghost(ed.line(), s.names)
            .filter(|g| visible_width(&view) + visible_width(g) <= budget)
            .map(|g| paint(Role::Dim, &g))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let hint = if normal {
        super::viewport_raw::normal_hint()
    } else {
        s.hint
    };
    let mut draft = s.state.base_draft(s.section, hint, s.body, align);
    draft.offset = *s.offset;
    let prefix = if normal {
        format!("{} {} ", paint(Role::Warn, "▎"), paint(Role::Warn, "❯"))
    } else {
        s.state.prefix.clone()
    };
    draft.prompt = format!("{prefix}{view}{ghost}");
    if normal {
        draft.composer_left = paint(Role::Warn, "NORMAL");
        draft.composer_right = paint(Role::Warn, "esc or i to type");
        draft.composer_role = Role::Warn;
    }
    emit(&parked(
        frame(sz, &draft),
        sz,
        s.state.prefix_cells + cursor_cells,
    ));
}
