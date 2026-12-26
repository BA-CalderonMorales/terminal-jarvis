#[test]
fn help_advertises_the_keys_the_surface_honours() {
    let text = super::text(120);
    for key in ["^O", "^P", "^T", "tab", "esc / i", "q / ^D"] {
        assert!(
            text.contains(key),
            "help hides how to reach `{key}`:\n{text}"
        );
    }
}
