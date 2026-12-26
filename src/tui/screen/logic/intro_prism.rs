//! IntroPrism: 3-line geometric prism bloom and 4-stop luminous wordmark
//! shimmer wave for the Terminal Jarvis boot animation.

use super::ease_out;
use crate::tui::screen::{center_line, paint, Role, Size};

fn wordmark_text(w: usize) -> &'static str {
    if w >= 46 {
        "T E R M I N A L   J A R V I S"
    } else {
        "TERMINAL JARVIS"
    }
}

fn shimmer(step: usize, w: usize, prefix_diamond: bool) -> String {
    let chars: Vec<char> = wordmark_text(w).chars().collect();
    let front = (ease_out(step.saturating_sub(3), 6) * (chars.len() + 4) as f32) as usize;
    let mut out = if prefix_diamond {
        format!("{}  ", paint(Role::Accent, "◆"))
    } else {
        String::new()
    };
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
    out
}

fn prism_rows(step: usize, inner: usize) -> Vec<String> {
    let c = |s: &str| center_line(s, inner);
    let (r, a, a2) = (Role::Rule, Role::Accent, Role::Accent2);
    match step {
        0 => vec![c(&paint(Role::Dim, "·"))],
        1 => vec![c(&paint(a2, "◇"))],
        2 => vec![c(&format!(
            "{}{}{}",
            paint(r, "╭"),
            paint(a, "◈"),
            paint(r, "╮")
        ))],
        _ => {
            let core = paint(if step < 6 { a } else { Role::Title }, "◈");
            vec![
                c(&format!(
                    "{}{}{}",
                    paint(r, "╭─"),
                    paint(a, "◆"),
                    paint(r, "─╮")
                )),
                c(&format!("{} {core} {}", paint(r, "│"), paint(r, "│"))),
                c(&format!(
                    "{}{}{}",
                    paint(r, "╰─"),
                    paint(a2, "◇"),
                    paint(r, "─╯")
                )),
            ]
        }
    }
}

pub(super) fn hero(step: usize, size: Size) -> Vec<String> {
    let inner = size.inner_cols();
    if size.rows >= 25 && inner >= 46 {
        let mut v = prism_rows(step, inner);
        if step >= 4 {
            v.push(String::new());
            let title = if step <= 9 {
                shimmer(step, inner, false)
            } else {
                paint(Role::Title, wordmark_text(inner))
            };
            v.push(center_line(&title, inner));
        }
        return v;
    }
    let top = match step {
        0 => paint(Role::Dim, "·"),
        1 => paint(Role::Accent2, "◇"),
        2 => paint(Role::Accent, "◈"),
        3..=9 => shimmer(step, inner, true),
        _ => format!(
            "{}  {}",
            paint(Role::Accent, "◆"),
            paint(Role::Title, wordmark_text(inner))
        ),
    };
    vec![center_line(&top, inner)]
}
