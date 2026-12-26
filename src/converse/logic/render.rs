//! Render: the transcript as chat bubbles -- first harness left in primary
//! accent, reply right in secondary accent, with clean readable body text.

use crate::cli::wrap;
use crate::converse::transcript::Transcript;
use crate::tui::screen::{paint, Role};

const BUBBLE_MAX: usize = 60;

/// The chapter header: emitted once when the conversation opens.
pub fn header(transcript: &Transcript) -> Vec<String> {
    vec![
        paint(
            Role::Title,
            &format!("── converse: {} ⇄ {} ──", transcript.a, transcript.b),
        ),
        paint(Role::Dim, &format!("topic: {}", transcript.topic)),
        String::new(),
    ]
}

/// Bubbles for `transcript.turns[from..]` -- the not-yet-rendered delta.
pub fn turns(transcript: &Transcript, from: usize, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for turn in transcript.turns.iter().skip(from) {
        let left = turn.speaker == transcript.a;
        lines.extend(bubble(&turn.speaker, &turn.text, width, left));
        lines.push(String::new());
    }
    lines
}

/// One rounded box: consistent speaker-colored border + readable `Role::Value` body.
fn bubble(speaker: &str, text: &str, width: usize, left: bool) -> Vec<String> {
    let bubble_w = width.saturating_sub(6).clamp(24, BUBBLE_MAX);
    let text_w = bubble_w.saturating_sub(4);
    let border_role = if left { Role::Accent } else { Role::Accent2 };
    let rule_len = bubble_w.saturating_sub(speaker.chars().count() + 5);
    let name_row = format!(
        "{} {} {}",
        paint(border_role, "╭─"),
        paint(border_role, speaker),
        paint(border_role, &format!("{}╮", "─".repeat(rule_len)))
    );
    let mut wrapped = wrap(text, text_w);
    while wrapped
        .last()
        .map(|row| row.trim().is_empty())
        .unwrap_or(false)
    {
        wrapped.pop();
    }
    let bar = paint(border_role, "│");
    let mut out = vec![name_row];
    for line in wrapped {
        let cells = line.chars().map(crate::cli::char_cells).sum::<usize>();
        out.push(format!(
            "{bar} {}{} {bar}",
            paint(Role::Value, &line),
            " ".repeat(text_w.saturating_sub(cells))
        ));
    }
    out.push(paint(
        border_role,
        &format!("╰{}╯", "─".repeat(bubble_w.saturating_sub(2))),
    ));
    let indent = if left {
        0
    } else {
        width.saturating_sub(bubble_w + 1)
    };
    out.iter()
        .map(|line| format!("{}{line}", " ".repeat(indent)))
        .collect()
}
