//! Emit: atomic DEC 2026 synchronized frame output so supporting terminals
//! never tear or flash the cursor during repaints or boot animations.

use std::io::Write;

fn write_sync(rendered: &str, show_cursor: bool) {
    let tail = if show_cursor { "\x1b[?25h" } else { "" };
    let mut out = std::io::stdout().lock();
    let _ = write!(out, "\x1b[?2026h\x1b[?25l{rendered}{tail}\x1b[?2026l");
    let _ = out.flush();
}

/// Emits one composed frame atomically and restores the cursor.
pub fn emit(rendered: &str) {
    write_sync(rendered, true);
}

/// Emits one animation frame atomically while keeping the cursor hidden.
pub fn emit_hidden(rendered: &str) {
    write_sync(rendered, false);
}
