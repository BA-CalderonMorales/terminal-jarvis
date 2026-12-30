//! IntroPrism: calm bloom animation settling into the block wordmark crest
//! from `home_crest`.

use super::ease_out;
use crate::tui::screen::{center_line, paint, Role, Size};

const BLOCK: [&str; 3] = [
    "▄▄▄▄▄ ▄▄▄ ▄▄▄  ▄▄   ▄▄ ▄ ▄   ▄  ▄▄▄  ▄       ▄  ▄▄▄  ▄▄▄  ▄ ▄ ▄ ▄▄▄",
    "  █   █▄  █▄▀  █ █ █ █ █ ██  █ █▄▄█  █       █ █▄▄█  █▄▀  █ █ █ █▄▄",
    "  █   █▄▄ █ █  █  ▀  █ █ █ ▀▄█ █  █  █▄▄  █▄▄█ █  █  █ █  ▀▄▀ █ ▄▄█",
];

fn compact_shimmer(step: usize, w: usize) -> String {
    let chars: Vec<char> = "TERMINAL JARVIS".chars().collect();
    let front = (ease_out(step.saturating_sub(2), 6) * (chars.len() + 4) as f32) as usize;
    let mut out = format!("{}  ", paint(Role::Accent, "◆"));
    for (i, ch) in chars.iter().enumerate() {
        let role = if i + 3 < front {
            Role::Title
        } else if i + 1 < front {
            Role::Accent
        } else if i <= front {
            Role::Accent2
        } else {
            Role::Dim
        };
        out.push_str(&paint(role, &ch.to_string()));
    }
    let tail = if step >= 8 {
        format!("  {}", paint(Role::Accent, "◆"))
    } else {
        String::new()
    };
    center_line(&format!("{out}{tail}"), w)
}

pub(super) fn hero(step: usize, size: Size) -> Vec<String> {
    let inner = size.inner_cols();
    if size.rows >= 25 && inner >= 66 {
        let role = match step {
            0..=2 => Role::Dim,
            3..=5 => Role::Accent2,
            6..=7 => Role::Accent,
            _ => Role::Title,
        };
        return BLOCK
            .into_iter()
            .map(|line| center_line(&paint(role, line), inner))
            .collect();
    }
    let line = match step {
        0 => center_line(&paint(Role::Dim, "·"), inner),
        1 => center_line(&paint(Role::Accent2, "◇"), inner),
        2 => center_line(&paint(Role::Accent, "◈"), inner),
        3..=9 => compact_shimmer(step, inner),
        _ => center_line(
            &format!(
                "{}  {}  {}",
                paint(Role::Accent, "◆"),
                paint(Role::Title, "TERMINAL JARVIS"),
                paint(Role::Accent, "◆")
            ),
            inner,
        ),
    };
    vec![line]
}
