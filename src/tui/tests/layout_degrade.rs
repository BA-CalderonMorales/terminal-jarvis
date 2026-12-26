//! Header initials under color: the styled product name must abbreviate to its
//! plain initials, never to a leaked escape character.

use super::candidates;

#[test]
fn a_colored_identity_abbreviates_to_plain_initials() {
    let core = "\x1b[1;36mTerminal Jarvis\x1b[0m · ACTIVE none · READY 1/1 ready";
    let kept = candidates(core);
    assert_eq!(kept[0], "TJ · READY 1/1 ready");
    assert!(kept.iter().all(|line| !line.contains('\x1b')), "{kept:?}");
}

#[test]
fn a_plain_identity_abbreviates_the_same_way() {
    let kept = candidates("Terminal Jarvis · ACTIVE none · READY 0/23");
    assert_eq!(kept[0], "TJ · READY 0/23");
    assert_eq!(kept[1], "READY 0/23");
}

#[test]
fn trailing_retirement_never_displaces_the_ready_verdict() {
    let core = "Terminal Jarvis · ACTIVE none · READY 3/24 ready · RETIRED 1 · 1 retiring";
    let kept = candidates(core);
    assert_eq!(kept[0], "TJ · READY 3/24 ready");
    assert_eq!(kept[1], "READY 3/24 ready");
    let def = super::fallback(core);
    assert!(def.last().is_some_and(|last| last == "READY 3/24 ready"));
}

#[test]
fn styled_ready_clause_with_ansi_reset_is_selected_in_candidates_and_fallback() {
    let ready = "\x1b[2mREADY\x1b[0m 3/24 ready";
    let core = format!(
        "\x1b[1;36mTerminal Jarvis\x1b[0m · \x1b[2mACTIVE\x1b[0m none · {ready} · \x1b[2mRETIRED\x1b[0m 1 · \x1b[33m1 retiring\x1b[0m"
    );
    let kept = candidates(&core);
    assert_eq!(kept[0], format!("TJ · {ready}"));
    assert_eq!(kept[1], ready);
    let def = super::fallback(&core);
    assert_eq!(def.last().map(String::as_str), Some(ready));
}
