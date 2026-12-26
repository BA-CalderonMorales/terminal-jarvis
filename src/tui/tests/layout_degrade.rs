//! HeaderDegrade tests: colored/plain identity shortening to `TJ` and
//! right-telemetry clause priority keeping readiness alive on narrow frames.

use super::{left_candidates, right_candidates};

#[test]
fn colored_and_plain_identities_abbreviate_to_plain_initials() {
    let styled = left_candidates("\x1b[1;38;5;81m◆ Terminal Jarvis\x1b[0m", "~/work");
    assert_eq!(styled.last().map(String::as_str), Some("TJ"));
    assert!(!styled.last().unwrap().contains('\x1b'));

    let plain = left_candidates("Terminal Jarvis 0.1.26", "~/work");
    assert_eq!(plain.len(), 3);
    assert_eq!(plain[2], "TJ");
}

#[test]
fn right_telemetry_drops_gate_before_readiness_and_preserves_ansi_ready() {
    let tel = "● claude · \x1b[38;5;221m3/24 ready\x1b[0m · gate:trivy · 1 retiring";
    let kept = right_candidates(tel);
    assert_eq!(kept[0], tel);
    assert!(kept[1].contains("● claude") && kept[1].contains("3/24 ready"));
    assert!(!kept[1].contains("gate:trivy"));
    assert_eq!(kept[2], "\x1b[38;5;221m3/24 ready\x1b[0m");
}
