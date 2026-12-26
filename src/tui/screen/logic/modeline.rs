//! Modeline: renders the spacious composer input row and the dedicated
//! bottom footer bar with keycap highlighting and graceful narrow degradation.

use super::canvas;
use super::roles::Role;
use super::sanitize;
use super::theme;
use super::Draft;

/// Row `rows - 1`: the full-width composer input line (zero hint collision).
pub fn prompt_row(draft: &Draft, inner: usize) -> String {
    let left = sanitize::keep_color(&draft.prompt);
    pad(&canvas::clip_line(&left, inner), inner)
}

/// Row `rows`: dedicated footer bar -- key hints left, active theme/status right.
pub fn footer(draft: &Draft, inner: usize) -> String {
    let raw_hint = sanitize::keep_color(&draft.hint);
    let right_raw = sanitize::keep_color(&draft.footer_right);
    let right = if right_raw.is_empty() || right_raw.contains('\x1b') {
        right_raw
    } else {
        theme::paint(Role::Dim, &right_raw)
    };
    let right_w = canvas::visible_width(&right);
    let budget = if right_w > 0 && right_w + 4 < inner {
        inner - right_w - 2
    } else {
        inner
    };
    let left = fit_clauses(&raw_hint, budget);
    let left_w = canvas::visible_width(&left);
    if right_w > 0 && left_w + right_w + 2 <= inner {
        let gap = " ".repeat(inner - left_w - right_w);
        format!("{left}{gap}{right}")
    } else {
        pad(&left, inner)
    }
}

/// Keeps as many ` · ` clauses as fit within `budget` without cutting mid-clause,
/// styling the leading keycap of each clause in `Role::Label` and its label dim.
fn fit_clauses(hint: &str, budget: usize) -> String {
    if hint.is_empty() || budget == 0 {
        return String::new();
    }
    if hint.contains('\x1b') {
        return canvas::clip_line(hint, budget);
    }
    let sep = " · ";
    let mut plain = String::new();
    let mut styled = String::new();
    for (idx, raw) in hint.split(sep).enumerate() {
        let clause = raw.trim();
        if clause.is_empty() {
            continue;
        }
        let add_sep = if idx > 0 && !plain.is_empty() {
            sep
        } else {
            ""
        };
        let next_w =
            canvas::visible_width(&plain) + add_sep.chars().count() + canvas::visible_width(clause);
        if next_w > budget {
            break;
        }
        plain.push_str(add_sep);
        plain.push_str(clause);
        if !add_sep.is_empty() {
            styled.push_str(&theme::paint(Role::Rule, add_sep));
        }
        styled.push_str(&style_clause(clause));
    }
    if styled.is_empty() {
        theme::paint(Role::Dim, &canvas::clip_line(hint, budget))
    } else {
        styled
    }
}

fn style_clause(clause: &str) -> String {
    match clause.split_once(' ') {
        Some((key, desc)) if key.chars().count() <= 10 => {
            format!(
                "{} {}",
                theme::paint(Role::Label, key),
                theme::paint(Role::Dim, desc)
            )
        }
        _ => theme::paint(Role::Dim, clause),
    }
}

pub fn pad(line: &str, inner: usize) -> String {
    let width = canvas::visible_width(line);
    let fill = inner.saturating_sub(width);
    format!("{line}{}", " ".repeat(fill))
}
