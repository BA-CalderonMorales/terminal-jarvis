//! HomeCrest: Blood-inspired 3-line block wordmark on tall/wide stages and
//! compact diamond title on smaller terminals.

use crate::tui::screen::{center_line, paint, Role};

pub(super) fn crest(width: usize, tall: bool) -> Vec<String> {
    if tall && width >= 66 {
        let art = [
            "▄▄▄▄▄ ▄▄▄ ▄▄▄  ▄▄   ▄▄ ▄ ▄   ▄  ▄▄▄  ▄       ▄  ▄▄▄  ▄▄▄  ▄ ▄ ▄ ▄▄▄",
            "  █   █▄  █▄▀  █ █ █ █ █ ██  █ █▄▄█  █       █ █▄▄█  █▄▀  █ █ █ █▄▄",
            "  █   █▄▄ █ █  █  ▀  █ █ █ ▀▄█ █  █  █▄▄  █▄▄█ █  █  █ █  ▀▄▀ █ ▄▄█",
        ];
        return art
            .into_iter()
            .map(|line| center_line(&paint(Role::Title, line), width))
            .collect();
    }
    let mark = format!(
        "{}  {}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, "TERMINAL JARVIS"),
        paint(Role::Accent, "◆")
    );
    vec![center_line(&mark, width)]
}
