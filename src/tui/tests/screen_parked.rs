//! Parked contract: the cursor lands on the composer prompt row (`rows - 1`),
//! accounting for the 1-cell side margin, and scroll badges live on the top hairline.

use super::tests::{draft, harness_prompt};
use crate::tui::screen::{frame, parked, visible_width, Size};

#[test]
fn scroll_badge_sits_on_the_top_hairline_and_footer_keeps_hints() {
    let size = Size { cols: 80, rows: 24 };
    let mut d = draft();
    d.body = (0..50).map(|i| format!("line {i}")).collect();
    let painted = frame(size, &d);
    let rows: Vec<&str> = painted.split('\n').collect();
    let top_rule = rows[1];
    let footer = rows[size.rows - 1];
    assert!(
        top_rule.contains(&format!("\u{2191} {}", d.body.len() - size.body_rows())),
        "scroll badge belongs on top hairline: {top_rule}"
    );
    assert!(
        footer.contains("palette") && footer.contains("default"),
        "footer keeps hints and active theme: {footer}"
    );
}

#[test]
fn cursor_parks_on_the_composer_prompt_row_after_the_prompt() {
    let size = Size { cols: 80, rows: 24 };
    let prompt_str = harness_prompt();
    let prompt_cells = visible_width(prompt_str) + 1;
    let painted = parked(frame(size, &draft()), size, prompt_cells);
    let expected = format!("\x1b[{};{}H", size.rows - 1, prompt_cells + 1);
    assert!(
        painted.ends_with(&expected),
        "cursor must sit on row {}, col {}: got tail {:?}",
        size.rows - 1,
        prompt_cells + 1,
        &painted[painted.len().saturating_sub(24)..]
    );
    let wide = Size {
        cols: 120,
        rows: 30,
    };
    let wide_painted = parked(frame(wide, &draft()), wide, prompt_cells);
    let wide_expected = format!(
        "\x1b[{};{}H",
        wide.rows - 1,
        prompt_cells + wide.side_margin()
    );
    assert!(
        wide_painted.ends_with(&wide_expected),
        "wide cursor must track centered stage margin"
    );
}
