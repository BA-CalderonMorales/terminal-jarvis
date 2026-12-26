//! NarrowFrame pins: top bar drops cwd, gate, and full title in priority order
//! while keeping readiness alive; footer drops trailing clauses cleanly.

use crate::tui::screen::{frame, visible_width, Size};

#[test]
fn header_keeps_readiness_and_drops_cwd_when_narrow() {
    let painted = frame(Size { cols: 64, rows: 20 }, &super::tests::draft());
    let first = painted.split('\n').next().unwrap();
    assert!(first.contains("1/1 ready"), "{first}");
    assert!(first.contains("gate:trivy"), "{first}");
    assert!(
        !first.contains("terminal-jarvis"),
        "cwd dies first: {first}"
    );
}

#[test]
fn forty_column_header_keeps_initials_and_readiness_without_clipping() {
    let painted = frame(Size { cols: 40, rows: 20 }, &super::tests::draft());
    let first = painted.split('\n').next().unwrap();
    assert!(first.contains("TJ"), "initials survive: {first}");
    assert!(first.contains("1/1 ready"), "readiness survives: {first}");
    assert!(!first.contains("Terminal"), "full title drops: {first}");
    assert!(!first.contains('…'), "no mid-segment clip: {first}");
    assert!(visible_width(first) <= 40, "{first}");
}

#[test]
fn narrow_footer_keeps_leading_clauses_and_drops_trailing_ones() {
    let painted = frame(Size { cols: 38, rows: 20 }, &super::tests::draft());
    let last = painted.split('\n').next_back().unwrap();
    assert!(last.contains("^O") && last.contains("palette"), "{last}");
    assert!(!last.contains("? help"), "trailing clause yields: {last}");
    assert!(visible_width(last) <= 38, "{last}");
}

#[test]
fn the_primer_drops_the_purpose_column_when_narrow() {
    let narrow = crate::tui::screen::welcome("codex", 1, 3, 46);
    let wide = crate::tui::screen::welcome("codex", 1, 3, 78);
    assert!(narrow.iter().all(|line| visible_width(line) <= 46));
    assert!(!narrow.join("\n").contains("the command center"));
    assert!(wide.join("\n").contains("the command center"));
}

#[test]
fn compact_and_wide_frames_respect_exact_row_count() {
    for size in [
        Size { cols: 20, rows: 10 },
        Size { cols: 60, rows: 18 },
        Size { cols: 80, rows: 24 },
    ] {
        let mut draft = super::tests::draft();
        draft.tagline = crate::tui::screen::tagline("fixture", 1, 1, Some("trivy"));
        let painted = frame(size, &draft);
        assert_eq!(painted.lines().count(), size.rows);
        if size.cols >= 60 {
            assert!(painted.contains("trivy"), "gate visible at {size:?}");
        }
    }
}
