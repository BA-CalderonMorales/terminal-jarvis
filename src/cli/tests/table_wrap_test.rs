use super::*;

#[test]
fn segments_split_at_breakable_characters() {
    assert_eq!(segments("a/b:c-d"), vec!["a/", "b:", "c-", "d"]);
}

#[test]
fn chunks_flush_on_character_width_overflow() {
    let mut lines = Vec::new();
    chunks("aかな", 2, &mut lines);
    assert_eq!(lines, vec!["a", "か", "な"]);
}

#[test]
fn csi_sequences_stay_intact_across_segmentation_and_wrapping() {
    let colored = "\x1b[1;33mretiring\x1b[0m";
    assert_eq!(segments(colored), vec![colored]);
    assert_eq!(wrap(colored, 10), vec![colored]);
    let mut lines = Vec::new();
    chunks(colored, 4, &mut lines);
    assert_eq!(lines, vec!["\x1b[1;33mreti", "ring\x1b[0m"]);
}
