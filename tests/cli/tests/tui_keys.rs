#![cfg(unix)] // PTY-driven: see tui_acceptance.rs for why this is Unix-only.

use crate::logic::frames::{frames, rows};
use crate::logic::pty;
use crate::logic::tui::{booted, launch, EXIT, FRAME, SERIAL};

fn frame_after(steps: &[&[u8]]) -> Vec<String> {
    let fixture = booted();
    let mut stages: Vec<(&[u8], Option<&[u8]>)> = vec![(b"", Some(FRAME))];
    for step in steps {
        stages.push((step, None));
        stages.push((b"", None));
    }
    stages.push(EXIT);
    let (_, bytes) = pty::run_pty_probe(
        launch(
            &fixture,
            &[("TERM", "xterm-256color"), ("TJ_DEBUG_SIZE", "80x24")],
        ),
        &stages,
    );
    let painted = frames(&bytes);
    rows(painted.last().expect("a final frame"))
}

fn prompt(screen: &[String]) -> String {
    screen
        .iter()
        .find(|row| row.contains('❯'))
        .cloned()
        .unwrap_or_default()
}

#[test]
fn esc_reaches_normal_mode_and_a_double_press_is_not_swallowed() {
    let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
    for input in [&b"\x1b"[..], &b"\x1b\x1b"[..]] {
        let screen = frame_after(&[input]);
        assert!(
            screen.iter().any(|row| row.contains("NORMAL")),
            "{input:?} did not reach Normal mode: {screen:?}"
        );
    }
}

#[test]
fn an_alt_combo_replays_its_key() {
    let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
    let screen = frame_after(&[b"\x1bq"]);
    assert!(
        prompt(&screen).contains("❯ q"),
        "the combo key was eaten: {screen:?}"
    );
}

#[test]
fn normal_mode_has_a_way_back_to_insert() {
    let _serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
    for way_out in [&b"i"[..], &b"\x1b"[..]] {
        let screen = frame_after(&[b"\x1b", way_out, b"hello"]);
        assert!(
            prompt(&screen).contains("hello"),
            "{way_out:?} did not leave Normal mode: {:?}",
            prompt(&screen)
        );
    }
    let normal = frame_after(&[b"\x1b"]);
    assert!(
        normal.iter().any(|row| row.contains("esc or i to type")),
        "Normal mode does not say the way out: {normal:?}"
    );
}
