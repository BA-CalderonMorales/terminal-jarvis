//! EditorOps: UTF-8 safe inline cursor mutations for `Editor`.

use super::editor::{Editor, Feed};

fn byte_at(buf: &str, idx: usize) -> usize {
    buf.char_indices().nth(idx).map_or(buf.len(), |(b, _)| b)
}

pub(super) fn insert(ed: &mut Editor, c: char) -> Feed {
    let at = byte_at(&ed.buf, ed.cursor);
    ed.buf.insert(at, c);
    ed.cursor += 1;
    Feed::Edited
}

pub(super) fn backspace(ed: &mut Editor) -> Feed {
    if ed.cursor > 0 {
        let start = byte_at(&ed.buf, ed.cursor - 1);
        let end = byte_at(&ed.buf, ed.cursor);
        ed.buf.replace_range(start..end, "");
        ed.cursor -= 1;
    }
    Feed::Edited
}

pub(super) fn delete(ed: &mut Editor) -> Feed {
    if ed.cursor < ed.buf.chars().count() {
        let start = byte_at(&ed.buf, ed.cursor);
        let end = byte_at(&ed.buf, ed.cursor + 1);
        ed.buf.replace_range(start..end, "");
    }
    Feed::Edited
}

pub(super) fn move_to(ed: &mut Editor, to: usize) -> Feed {
    ed.cursor = to.min(ed.buf.chars().count());
    Feed::Edited
}

pub(super) fn kill_to_end(ed: &mut Editor) -> Feed {
    let at = byte_at(&ed.buf, ed.cursor);
    ed.buf.truncate(at);
    Feed::Edited
}

pub(super) fn kill_word(ed: &mut Editor) -> Feed {
    let chars: Vec<char> = ed.buf.chars().collect();
    let mut to = ed.cursor;
    while to > 0 && chars[to - 1].is_whitespace() {
        to -= 1;
    }
    while to > 0 && !chars[to - 1].is_whitespace() {
        to -= 1;
    }
    let (start, end) = (byte_at(&ed.buf, to), byte_at(&ed.buf, ed.cursor));
    ed.buf.replace_range(start..end, "");
    ed.cursor = to;
    Feed::Edited
}

pub(super) fn clear(ed: &mut Editor) -> Feed {
    ed.buf.clear();
    ed.cursor = 0;
    Feed::Edited
}
