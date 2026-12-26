//! Empty picker filter: always paints calm guidance when a filter matches
//! nothing, naming the query and how to edit or close.

use super::super::fixture::{fleet, ready};
use super::super::Picker;
use super::painted;
use crate::contracts::Harness;
use crate::tui::screen::visible_width;

fn no_match(harnesses: &[Harness]) -> Picker<'_> {
    Picker::new(harnesses, None, ready(&["beta"]), Some("zzz-no-agent"))
}

#[test]
fn an_empty_filter_explains_why_and_how_to_clear_or_close() {
    let harnesses = fleet();
    let rows = painted(&no_match(&harnesses), 60);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[0].contains("No agents match"));
    assert!(rows[0].contains("zzz-no-agent"), "{rows:?}");
    assert!(rows[1].contains("^U clears") && rows[1].contains("Esc closes"));
    assert!(rows.iter().all(|row| visible_width(row) <= 60));
}

#[test]
fn a_matching_filter_paints_the_picker_rows() {
    let harnesses = fleet();
    let picker = Picker::new(&harnesses, None, ready(&[]), Some("alpha"));
    assert_eq!(painted(&picker, 80), picker.rows(80));
}
