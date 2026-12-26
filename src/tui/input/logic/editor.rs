//! Editor: one-line buffer with true inline cursor movement, readline edits
//! (^A/^E/^K/^W/^U, Left/Right/Delete), and horizontal cursor-tracking view.

use super::editor_ops;
use super::structs::Key;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Move {
    Older,
    Newer,
    Top,
    Bottom,
    PageOlder,
    PageNewer,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Feed {
    Edited,
    Idle,
    Moved(Move),
    Submit(String),
    Dead,
}

/// Draft command line with character-indexed cursor so UTF-8 never splits.
#[derive(Default)]
pub struct Editor {
    pub(super) buf: String,
    pub(super) cursor: usize,
}

impl Editor {
    pub fn feed(&mut self, key: Key) -> Feed {
        match key {
            Key::Char(c) => editor_ops::insert(self, c),
            Key::Backspace => editor_ops::backspace(self),
            Key::Delete => editor_ops::delete(self),
            Key::Left => editor_ops::move_to(self, self.cursor.saturating_sub(1)),
            Key::Right => editor_ops::move_to(self, self.cursor + 1),
            Key::Ctrl('a') => editor_ops::move_to(self, 0),
            Key::Ctrl('e') => editor_ops::move_to(self, self.buf.chars().count()),
            Key::Ctrl('k') => editor_ops::kill_to_end(self),
            Key::Ctrl('w') => editor_ops::kill_word(self),
            Key::ClearLine => editor_ops::clear(self),
            Key::Enter => {
                self.cursor = 0;
                Feed::Submit(std::mem::take(&mut self.buf))
            }
            Key::Up => Feed::Moved(Move::Older),
            Key::Down => Feed::Moved(Move::Newer),
            Key::PageUp => Feed::Moved(Move::PageOlder),
            Key::PageDown => Feed::Moved(Move::PageNewer),
            Key::Home => Feed::Moved(Move::Top),
            Key::End => Feed::Moved(Move::Bottom),
            Key::Dead => Feed::Dead,
            _ => Feed::Idle,
        }
    }

    pub fn line(&self) -> &str {
        &self.buf
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn at_end(&self) -> bool {
        self.cursor == self.buf.chars().count()
    }

    pub fn rewrite(&mut self, text: &str) {
        self.restore(text, text.chars().count());
    }

    pub fn restore(&mut self, text: &str, cursor: usize) {
        self.buf = text.to_string();
        self.cursor = cursor.min(self.buf.chars().count());
    }

    pub fn recall(&mut self, text: Option<&String>) {
        editor_ops::clear(self);
        if let Some(text) = text {
            self.rewrite(text);
        }
    }

    pub fn view_window(&self, budget: usize) -> (String, usize) {
        super::editor_view::slice(&self.buf, self.cursor, budget)
    }

    pub fn tail_view(&self, prefix_cells: usize, inner: usize) -> String {
        self.view_window(inner.saturating_sub(prefix_cells)).0
    }
}
