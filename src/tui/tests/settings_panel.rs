use super::{SettingsPanel, Step};
use crate::flags::{Flag, Resolved, Source, Stage};
use crate::tui::input::Key;
use crate::tui::screen::visible_width;

fn row(name: &str, stage: Stage, enabled: bool, source: Source) -> Resolved {
    Resolved {
        flag: Flag {
            name: name.into(),
            default: false,
            stage,
            description: "Toggle test feature.".into(),
            since: "0.1.26".into(),
        },
        enabled,
        source,
    }
}

#[test]
fn toggle_reset_and_env_lock_behave_truthfully() {
    let mut panel = SettingsPanel::new(vec![
        row("alpha-lab", Stage::Labs, false, Source::Default),
        row("beta-stable", Stage::Stable, true, Source::Env),
    ]);
    assert_eq!(panel.step(Key::Enter), Step::Continue);
    assert!(panel.notice.contains("TJ_FLAG_BETA_STABLE"));
    assert_eq!(panel.step(Key::Char('j')), Step::Continue);
    assert_eq!(
        panel.step(Key::Char(' ')),
        Step::Toggle {
            name: "alpha-lab".into(),
            on: true
        }
    );
    assert_eq!(
        panel.step(Key::Char('r')),
        Step::Reset {
            name: "alpha-lab".into()
        }
    );
    assert_eq!(panel.step(Key::Char('k')), Step::Continue);
    assert_eq!(panel.cursor, 0);
    assert_eq!(panel.step(Key::Char('G')), Step::Continue);
    assert_eq!(panel.cursor, 1);
    assert_eq!(panel.step(Key::Char('g')), Step::Continue);
    assert_eq!(panel.cursor, 0);
    assert_eq!(panel.step(Key::Char('t')), Step::CycleTheme);
    assert_eq!(panel.step(Key::Char('q')), Step::Close);
    assert_eq!(panel.step(Key::Escape), Step::Close);
}

#[test]
fn lines_group_features_before_labs_fit_width_and_scroll() {
    let rows: Vec<Resolved> = (0..12)
        .map(|i| {
            let stage = if i < 4 { Stage::Stable } else { Stage::Labs };
            row(&format!("flag-{i:02}"), stage, i % 2 == 0, Source::Settings)
        })
        .collect();
    let mut panel = SettingsPanel::new(rows);
    let lines = panel.lines(48);
    let body = lines.join("\n");
    assert!(
        body.contains("Appearance") && body.contains("theme"),
        "{body}"
    );
    assert!(body.find("Features").unwrap() < body.find("Labs").unwrap());
    assert!(body.contains("TJ_FLAG_FLAG_00"), "{body}");
    assert!(lines.iter().all(|l| visible_width(l) <= 48));

    let top = panel.window(48, 8);
    assert!(top.len() <= 8);
    assert!(top.join("\n").contains("flag-00"), "{top:?}");
    panel.step(Key::Char('G'));
    let bottom = panel.window(48, 8);
    assert!(bottom.len() <= 8);
    assert!(bottom.join("\n").contains("flag-11"), "{bottom:?}");
}

#[test]
fn notice_stays_visible_at_compact_80x11_window() {
    let mut panel = SettingsPanel::new(vec![
        row("flag-a", Stage::Labs, false, Source::Env),
        row("flag-b", Stage::Labs, false, Source::Default),
    ]);
    panel.step(Key::Enter);
    assert!(panel.notice.contains("TJ_FLAG_FLAG_A"));
    let win = panel.window(80, 8);
    assert!(win.len() <= 8, "{}", win.len());
    assert!(win.join("\n").contains(&panel.notice), "{win:?}");
}
