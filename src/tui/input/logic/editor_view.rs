//! EditorView: horizontal cursor-tracking window for `Editor` so long lines
//! scroll smoothly around the active cursor without splitting wide glyphs.

/// Returns `(visible_text, cursor_cells)` fitting inside `budget` cells.
pub fn slice(buf: &str, cursor: usize, budget: usize) -> (String, usize) {
    if budget == 0 {
        return (String::new(), 0);
    }
    let chars: Vec<(char, usize)> = buf
        .chars()
        .map(|c| (c, crate::cli::char_cells(c)))
        .collect();
    let cursor = cursor.min(chars.len());
    let mut start = 0usize;
    let mut before_w: usize = chars[..cursor].iter().map(|(_, w)| *w).sum();
    let need = if cursor < chars.len() {
        chars[cursor].1
    } else {
        0
    };
    while before_w + need > budget && start < cursor {
        before_w = before_w.saturating_sub(chars[start].1);
        start += 1;
    }
    let mut out = String::new();
    let mut used = 0usize;
    let mut cursor_cells = 0usize;
    for (idx, &(c, w)) in chars.iter().enumerate().skip(start) {
        if used + w > budget {
            break;
        }
        if idx < cursor {
            cursor_cells += w;
        }
        used += w;
        out.push(c);
    }
    (out, cursor_cells)
}
