//! Layout: top telemetry bar, hairline breadcrumb rule, and composer hairline.

use super::{
    canvas::{self, fit},
    layout_degrade as degrade, modeline,
    roles::Role,
    sanitize, scroll, theme, Draft,
};

pub fn header(draft: &Draft, inner: usize) -> String {
    let left_raw = sanitize::keep_color(&draft.header);
    let cwd = if draft.cwd.is_empty() {
        String::new()
    } else {
        theme::paint(Role::Dim, &sanitize::keep_color(&draft.cwd))
    };
    let lefts = degrade::left_candidates(&left_raw, &cwd);
    let rights = degrade::right_candidates(&sanitize::keep_color(&draft.tagline));
    for right in &rights {
        for left in &lefts {
            let (lw, rw) = (canvas::visible_width(left), canvas::visible_width(right));
            if !right.is_empty() && lw + rw + 2 <= inner {
                return format!("{left}{}{right}", " ".repeat(inner - lw - rw));
            }
        }
    }
    if let Some(r) = rights
        .iter()
        .find(|r| !r.is_empty() && canvas::visible_width(r) <= inner)
    {
        return modeline::pad(r, inner);
    }
    modeline::pad(&fit(lefts.last().map_or("", String::as_str), inner), inner)
}

#[path = "nav_strip.rs"]
mod nav_strip;

pub fn top_rule(draft: &Draft, inner: usize, body_rows: usize) -> String {
    let badge = scroll::badge(draft.offset, draft.body.len(), body_rows);
    let clean = sanitize::keep_color(&draft.section);
    let right = (!badge.is_empty()).then(|| theme::paint(Role::Accent, &badge));
    let reserve = right.as_deref().map_or(0, |r| canvas::visible_width(r) + 8);
    let left = nav_strip::render(&clean, inner.saturating_sub(reserve));
    titled_rule(left.as_deref(), right.as_deref(), Role::Rule, inner)
}

pub fn composer_rule(draft: &Draft, inner: usize) -> String {
    let (l, r) = (
        sanitize::keep_color(&draft.composer_left),
        sanitize::keep_color(&draft.composer_right),
    );
    let (left, right) = ((!l.is_empty()).then_some(l), (!r.is_empty()).then_some(r));
    titled_rule(
        left.as_deref(),
        right.as_deref(),
        draft.composer_role,
        inner,
    )
}

pub fn titled_rule(left: Option<&str>, right: Option<&str>, role: Role, inner: usize) -> String {
    let (l, r) = (left.unwrap_or(""), right.unwrap_or(""));
    let (lw, rw) = (canvas::visible_width(l), canvas::visible_width(r));
    let rule = |n: usize| theme::paint(role, &"─".repeat(n));
    if lw == 0 && rw == 0 {
        return rule(inner);
    }
    if lw > 0 && rw > 0 && lw + rw + 8 <= inner {
        return format!(
            "{} {l} {} {r} {}",
            rule(1),
            rule(inner - lw - rw - 6),
            rule(1)
        );
    }
    if lw > 0 && lw + 4 <= inner {
        return format!("{} {l} {}", rule(1), rule(inner - lw - 3));
    }
    if rw > 0 && rw + 4 <= inner {
        return format!("{} {r} {}", rule(inner - rw - 3), rule(1));
    }
    let fitted = fit(if lw > 0 { l } else { r }, inner);
    let safe = if fitted.contains('\x1b') {
        format!("{fitted}\x1b[0m")
    } else {
        fitted
    };
    modeline::pad(&safe, inner)
}

pub use modeline::{footer, pad, prompt_row};

#[cfg(test)]
#[test]
fn clipped_titled_rule_does_not_leak_color() {
    let line = titled_rule(Some("\x1b[32mgate trivy · codex"), None, Role::Rule, 16);
    assert!(line.contains("\x1b[0m") && canvas::visible_width(&line) <= 16);
}
