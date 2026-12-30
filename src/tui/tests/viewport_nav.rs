use super::super::view::EditorDraft;
use super::super::viewport_chrome::ViewportState;
use super::super::viewport_raw::Session;
use super::*;

fn blank_state() -> ViewportState {
    ViewportState {
        header: String::new(),
        cwd: String::new(),
        tagline: String::new(),
        active: "codex".into(),
        harness_count: 1,
        debug: false,
        prefix: String::new(),
        prefix_cells: 0,
    }
}

#[test]
fn eof_ends_a_normal_mode_session() {
    let state = blank_state();
    let (body, history, names) = (Vec::new(), Vec::new(), vec!["codex".to_string()]);
    let (mut offset, mut draft) = (0, EditorDraft::default());
    let mut session = Session {
        state: &state,
        section: "Command Center",
        hint: "",
        body: &body,
        history: &history,
        offset: &mut offset,
        draft: &mut draft,
        names: &names,
    };
    let mut mode = Mode::Normal;
    let mut editor = Editor::default();
    assert!(matches!(
        key(&mut mode, &mut editor, Key::Dead, &mut session, 0),
        Flow::Dead
    ));
}

#[test]
fn tab_completes_in_insert_and_global_shortcuts_work_in_both_modes() {
    let state = blank_state();
    let (body, history, names) = (Vec::new(), Vec::new(), vec!["codex".to_string()]);
    let (mut offset, mut draft) = (0, EditorDraft::default());
    let mut session = Session {
        state: &state,
        section: "Command Center",
        hint: "",
        body: &body,
        history: &history,
        offset: &mut offset,
        draft: &mut draft,
        names: &names,
    };
    let mut editor = Editor::default();
    for c in "run co".chars() {
        editor.feed(Key::Char(c));
    }
    let mut insert = Mode::Insert;
    assert!(matches!(
        key(&mut insert, &mut editor, Key::Char('\t'), &mut session, 0),
        Flow::Continue(_)
    ));
    assert_eq!(editor.line(), "run codex");
    assert!(matches!(
        key(&mut insert, &mut editor, Key::Ctrl('o'), &mut session, 0),
        Flow::Palette
    ));
    assert!(matches!(
        key(&mut insert, &mut editor, Key::Ctrl('p'), &mut session, 0),
        Flow::Submit(cmd) if cmd == "list"
    ));
    assert!(matches!(
        key(&mut insert, &mut editor, Key::Ctrl('t'), &mut session, 0),
        Flow::CycleTheme
    ));

    let before = editor.line().to_string();
    let mut normal = Mode::Normal;
    assert!(matches!(
        key(&mut normal, &mut editor, Key::Char('\t'), &mut session, 0),
        Flow::Continue(_)
    ));
    assert_eq!(editor.line(), before, "Normal scrolls; it never edits");
    assert!(matches!(
        key(&mut normal, &mut editor, Key::Char(','), &mut session, 0),
        Flow::Submit(cmd) if cmd == "settings"
    ));
    assert_eq!(editor.line(), before, "shortcuts keep the draft intact");
    assert!(super::super::viewport_raw::normal_hint().contains("esc/i insert"));
}
