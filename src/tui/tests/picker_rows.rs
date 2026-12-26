use super::super::fixture::{fleet, long_fleet, picker, ready};
use super::*;
use crate::tui::input::Key;

#[test]
fn rows_carry_the_cursor_readiness_and_the_active_marker() {
    let harnesses = fleet();
    let mut picker = Picker::new(
        &harnesses,
        Some("gamma".to_string()),
        ready(&["beta"]),
        None,
    );
    picker.step(Key::Down);
    let rows = picker.rows(80);
    assert!(rows[0].contains("1") && rows[0].contains("alpha"));
    assert!(rows[0].contains("[install]"));
    assert!(
        rows[1].contains('▸'),
        "focused row carries cursor: {}",
        rows[1]
    );
    assert!(rows[1].contains("[ready]"));
    assert!(!rows[1].contains("active"));
    assert!(rows[2].contains("active"));
}

#[test]
fn narrow_frames_drop_the_description_before_the_verdict() {
    let harnesses = fleet();
    let picker = picker(&harnesses);
    let rows = picker.rows(28);
    assert!(rows[0].contains("[install]"), "{}", rows[0]);
    assert!(!rows[0].contains("probe"));
}

#[test]
fn the_cursor_row_names_the_selection_and_window_keeps_cursor_visible() {
    let harnesses = long_fleet();
    let mut picker = picker(&harnesses);
    for _ in 0..harnesses.len() {
        let win = picker.window(80, 12);
        assert!(win.len() <= 12, "window overflowed: {}", win.len());
        let expected = picker.selected().unwrap().name.as_str();
        assert!(
            win.iter().any(|r| r.contains('▸') && r.contains(expected)),
            "focused {expected} missing in window: {win:?}"
        );
        picker.step(Key::Down);
    }
}

#[test]
fn direct_shortcuts_emit_run_show_and_install_actions() {
    let harnesses = fleet();
    let mut picker = picker(&harnesses);
    picker.step(Key::Ctrl('n'));
    assert_eq!(picker.step(Key::Ctrl('r')), super::super::Step::Run(1));
    assert_eq!(picker.step(Key::Ctrl('s')), super::super::Step::Show(1));
    assert_eq!(picker.step(Key::Char('\t')), super::super::Step::Install(1));
}

#[test]
fn a_retired_harness_reads_sunset_before_its_readiness() {
    let mut harnesses = fleet().to_vec();
    harnesses[0].sunset = Some(crate::contracts::Sunset {
        at: "2026-06-18".into(),
        note: "the vendor retired it".into(),
        replaced_by: None,
    });
    let picker = Picker::new(&harnesses, None, ready(&["alpha"]), None);
    let rows = picker.rows(80);
    assert!(rows[0].contains("[sunset]"), "{}", rows[0]);
    assert!(!rows[0].contains("[ready]"), "{}", rows[0]);
}
