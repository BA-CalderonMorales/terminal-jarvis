//! Paint: composes the viewport as a calm 4-zone surface -- top telemetry bar,
//! hairline divider, consistent-margin workspace body, mode-colored composer
//! hairline, spacious prompt row, and dedicated footer bar.

use super::layout;
use super::sanitize;
use super::scroll;
pub use super::structs::Draft;
use super::structs::Size;
use super::theme;

pub fn frame(size: Size, draft: &Draft) -> String {
    let inner = size.inner_cols();
    let pad_side = usize::from(size.cols >= inner + 2);
    let body_rows = size.body_rows();
    let mut rows = Vec::with_capacity(size.rows);
    rows.push(margin(&layout::header(draft, inner), pad_side, size.cols));
    let top_rule = layout::top_rule(draft, inner, body_rows);
    rows.push(margin(&top_rule, pad_side, size.cols));
    let window = scroll::window(&draft.body, draft.offset, body_rows);
    let block = body_block(window, inner);
    let pad_top = if draft.bottom {
        body_rows.saturating_sub(block.len())
    } else {
        usize::from(block.len() + 2 <= body_rows)
    };
    let blank = " ".repeat(size.cols);
    rows.extend(std::iter::repeat_n(blank.clone(), pad_top));
    for row in block {
        rows.push(margin(&row, pad_side, size.cols));
    }
    while rows.len() < size.rows.saturating_sub(3) {
        rows.push(blank.clone());
    }
    let comp_rule = layout::composer_rule(draft, inner);
    rows.push(margin(&comp_rule, pad_side, size.cols));
    let prompt = layout::prompt_row(draft, inner);
    rows.push(margin(&prompt, pad_side, size.cols));
    rows.push(margin(&layout::footer(draft, inner), pad_side, size.cols));
    rows.truncate(size.rows);
    format!("\x1b[H{}", rows.join("\r\n"))
}

fn body_block(window: &[String], inner: usize) -> Vec<String> {
    let text: Vec<String> = window
        .iter()
        .map(|l| crate::tui::screen::clip_line(&sanitize::keep_color(l), inner))
        .collect();
    let max_line = text
        .iter()
        .map(|l| crate::tui::screen::visible_width(l))
        .max()
        .unwrap_or(0);
    let container = inner.min(92).max(max_line).min(inner);
    let indent = " ".repeat(inner.saturating_sub(container) / 2);
    text.iter()
        .map(|line| {
            let padded = layout::pad(&format!("{indent}{line}"), inner);
            if line.contains('\x1b') {
                padded
            } else {
                theme::dim(&padded)
            }
        })
        .collect()
}

fn margin(line: &str, side: usize, cols: usize) -> String {
    layout::pad(&format!("{}{line}", " ".repeat(side)), cols)
}

/// Parks the cursor on the composer prompt row (`rows - 1`) at `prompt_cells`.
pub fn parked(mut painted: String, size: Size, prompt_cells: usize) -> String {
    let side = usize::from(size.cols >= size.inner_cols() + 2);
    let row = size.rows.saturating_sub(1).max(1);
    let col = (prompt_cells + side).clamp(1, size.cols);
    painted.push_str(&format!("\x1b[{row};{col}H"));
    crate::tui::resize::settle(painted, size.cols, size.rows)
}

#[cfg(test)]
#[path = "../../tests/screen_paint.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/screen_narrow.rs"]
mod narrow_tests;

#[cfg(test)]
#[path = "../../tests/screen_parked.rs"]
mod parked_tests;
