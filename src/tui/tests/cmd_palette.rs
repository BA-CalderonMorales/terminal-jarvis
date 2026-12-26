//! CmdPalette tests: live filtering, keyboard navigation, prefill vs execute,
//! active-harness contextual actions, and clean close behavior.

use super::{CmdPalette, Step};
use crate::tui::input::Key;

#[test]
fn palette_includes_active_harness_actions_only_when_selected() {
    let none = CmdPalette::new("none", "default");
    assert!(!none.items.iter().any(|i| i.group == "Active"));
    let active = CmdPalette::new("claude", "default");
    assert!(active.items.iter().any(|i| i.command == "run claude"));
    assert!(active.items.iter().any(|i| i.command == "show claude"));
    assert!(active
        .items
        .iter()
        .any(|i| i.command == "plan claude " && i.prefill));
}

#[test]
fn filtering_narrows_and_executes_or_prefills() {
    let mut palette = CmdPalette::new("claude", "default");
    for c in "cycle theme".chars() {
        assert_eq!(palette.step(Key::Char(c)), Step::Continue);
    }
    assert_eq!(palette.shown().len(), 1);
    assert_eq!(palette.step(Key::Enter), Step::Run("/theme".into()));

    palette.step(Key::ClearLine);
    for c in "converse".chars() {
        palette.step(Key::Char(c));
    }
    assert_eq!(
        palette.step(Key::Enter),
        Step::Prefill("converse 2 ".into())
    );
}

#[test]
fn navigation_clamps_and_escape_or_ctrl_o_closes() {
    let mut palette = CmdPalette::new("claude", "default");
    palette.step(Key::Up);
    assert_eq!(palette.cursor, 0);
    palette.step(Key::Ctrl('n'));
    assert_eq!(palette.cursor, 1);
    palette.step(Key::Ctrl('p'));
    assert_eq!(palette.cursor, 0);
    assert_eq!(palette.step(Key::Ctrl('o')), Step::Close);
    assert_eq!(palette.step(Key::Escape), Step::Close);
}
