//! ViewportNav: global shortcuts (^O/^P/^T) plus vim Normal/Insert modes.

use super::viewport_page::page;
use super::viewport_raw::Session;
use crate::tui::input::{Editor, Feed, Key, Move};
use crate::tui::screen::{max_offset, step};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Mode {
    Normal,
    Insert,
}

pub enum Flow {
    Continue(usize),
    Submit(String),
    Palette,
    CycleTheme,
    Dead,
}

pub fn key(
    mode: &mut Mode,
    editor: &mut Editor,
    key: Key,
    session: &mut Session<'_>,
    history_at: usize,
) -> Flow {
    match key {
        Key::Ctrl('o') => return Flow::Palette,
        Key::Ctrl('p') => return Flow::Submit("list".into()),
        Key::Ctrl('t') => return Flow::CycleTheme,
        _ => {}
    }
    let rows = crate::tui::screen::size().body_rows();
    match *mode {
        Mode::Normal => normal_key(mode, key, session, rows, history_at),
        Mode::Insert => insert_key(mode, editor, key, session, rows, history_at),
    }
}

fn normal_key(mode: &mut Mode, key: Key, s: &mut Session<'_>, rows: usize, at: usize) -> Flow {
    let len = s.body.len();
    match key {
        Key::Char('j') | Key::Down => *s.offset = step(*s.offset, Move::Newer, len, rows),
        Key::Char('k') | Key::Up => *s.offset = step(*s.offset, Move::Older, len, rows),
        Key::PageUp | Key::PageDown => *s.offset = page(s.body, *s.offset, key == Key::PageDown),
        Key::Char('g') => *s.offset = 0,
        Key::Char('G') => *s.offset = max_offset(len, rows),
        Key::Char('h') => return Flow::Submit("home".into()),
        Key::Char('l') => return Flow::Submit("list".into()),
        Key::Char('s') => return Flow::Submit("status".into()),
        Key::Char(',') => return Flow::Submit("settings".into()),
        Key::Char('?') => return Flow::Submit("help".into()),
        Key::Char('q') | Key::Dead => return Flow::Dead,
        Key::Escape | Key::Char('i') => *mode = Mode::Insert,
        _ => {}
    }
    Flow::Continue(at)
}

fn insert_key(
    mode: &mut Mode,
    ed: &mut Editor,
    key: Key,
    s: &mut Session<'_>,
    rows: usize,
    at: usize,
) -> Flow {
    match key {
        Key::Escape => *mode = Mode::Normal,
        Key::Char('\t') => {
            super::complete::apply(ed, s.names);
        }
        Key::Up => return recall(ed, s.history, at.saturating_sub(1)),
        Key::Down => return recall(ed, s.history, (at + 1).min(s.history.len())),
        other => match ed.feed(other) {
            Feed::Edited | Feed::Idle => {}
            Feed::Moved(d) => *s.offset = step(*s.offset, d, s.body.len(), rows),
            Feed::Submit(line) => return Flow::Submit(line),
            Feed::Dead => return Flow::Dead,
        },
    }
    Flow::Continue(at)
}

fn recall(ed: &mut Editor, history: &[String], at: usize) -> Flow {
    ed.recall(history.get(at));
    Flow::Continue(at)
}

#[cfg(test)]
#[path = "../tests/viewport_nav.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/viewport_resize.rs"]
mod resize_tests;
