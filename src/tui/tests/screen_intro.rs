//! Intro animation contract: every frame fits exact geometry across narrow,
//! standard, and wide stages, finishes settled, and honors reduced-motion flags.

use super::{render_frame, should_play, IntroInput, FRAMES};
use crate::tui::screen::{visible_width, Size};

#[test]
fn every_intro_frame_fits_geometry_and_settles_on_last_step() {
    let fleet = vec!["─── Ready Fleet ───".to_string(), " 1 ● codex".to_string()];
    let actions = vec![
        "─── Quick Actions ───".to_string(),
        "^O palette".to_string(),
    ];
    let inp = IntroInput {
        header: "◆ Terminal Jarvis 0.1.26",
        cwd: "~/repo",
        tagline: "● codex · 1/3 ready",
        composer_left: "● codex",
        helm_pill: "● codex",
        helm_detail: "the CLI coding agent",
        ready: 1,
        maintained: 3,
        gate: Some("trivy"),
        fleet_rows: &fleet,
        action_rows: &actions,
        hint: "^O palette · ^P agents · ? help",
    };
    for cols in [50, 80, 120] {
        let sz = Size { cols, rows: 24 };
        for step in 0..FRAMES {
            let painted = render_frame(step, sz, &inp);
            assert!(painted.starts_with("\x1b[H"));
            let rows: Vec<&str> = painted.split('\n').collect();
            assert_eq!(rows.len(), sz.rows, "step {step} @ {cols}");
            assert!(
                rows.iter().all(|r| visible_width(r) <= sz.cols),
                "step {step} overflowed @ {cols}"
            );
            if step + 1 == FRAMES {
                assert!(painted.contains("❯"), "final frame missing composer");
                assert!(painted.contains("Ready Fleet"), "final frame missing fleet");
            }
        }
    }
}

#[test]
fn should_play_rejects_small_terminals_and_opt_out_envs() {
    let _lock = crate::ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    assert!(!should_play(Size { cols: 40, rows: 24 }));
    assert!(!should_play(Size { cols: 80, rows: 12 }));
    let prev = std::env::var("TJ_NO_ANIM").ok();
    std::env::set_var("TJ_NO_ANIM", "1");
    assert!(!should_play(Size { cols: 80, rows: 24 }));
    match prev {
        Some(v) => std::env::set_var("TJ_NO_ANIM", v),
        None => std::env::remove_var("TJ_NO_ANIM"),
    }
}
