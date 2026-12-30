use super::super::view::EditorDraft;
use super::super::viewport_chrome::ViewportState;
use super::super::viewport_raw::Session;
use super::*;

#[test]
fn a_resize_continues_without_touching_the_prompt_mode_or_offset() {
    let state = ViewportState {
        header: String::new(),
        cwd: String::new(),
        tagline: String::new(),
        active: "codex".into(),
        harness_count: 1,
        debug: false,
    };
    let body: Vec<String> = (0..50).map(|line| line.to_string()).collect();
    let history = Vec::new();
    let names = vec!["codex".to_string()];
    let mut offset = 7;
    let mut draft = EditorDraft::default();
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
    editor.feed(Key::Char('h'));
    editor.feed(Key::Char('i'));

    let mut insert = Mode::Insert;
    assert!(matches!(
        key(&mut insert, &mut editor, Key::Resized, &mut session, 0),
        Flow::Continue(_)
    ));
    assert!(matches!(insert, Mode::Insert));
    assert_eq!(*session.offset, 7);
    assert_eq!(editor.tail_view(0, 40), "hi");

    let mut normal = Mode::Normal;
    assert!(matches!(
        key(&mut normal, &mut editor, Key::Resized, &mut session, 0),
        Flow::Continue(_)
    ));
    assert_eq!(*session.offset, 7);
}

#[test]
fn prompt_prefix_bounds_long_harness_names_on_narrow_terminals() {
    let state = ViewportState {
        header: String::new(),
        cwd: String::new(),
        tagline: String::new(),
        active: "my-custom-agent".into(),
        harness_count: 1,
        debug: false,
    };
    for normal in [false, true] {
        let (narrow, cells) = state.prompt_prefix(18, normal);
        assert!(
            cells <= 8,
            "narrow prefix consumed too much width: {cells} ({narrow:?})"
        );
        assert!(narrow.contains('❯'), "{narrow:?}");
    }
    let (wide, _) = state.prompt_prefix(78, false);
    assert!(
        wide.contains("my-custom-agent") && wide.contains('❯'),
        "{wide:?}"
    );
}
