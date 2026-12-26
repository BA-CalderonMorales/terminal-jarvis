//! Gallery: renders each shell layout at 50/80/120 cols for visual review:
//! `cargo test --lib gallery -- --nocapture`.

use crate::contracts::Harness;
use crate::tui::screen::{frame, max_offset, Align, Draft, Role, Size};

fn h(name: &str, desc: &str) -> Harness {
    Harness {
        name: name.into(),
        display: name.into(),
        description: desc.into(),
        binary: name.into(),
        env_mode: crate::contracts::EnvMode::None,
        env: vec![],
        capabilities: vec![],
        sunset: None,
    }
}

fn show(name: &str, section: &str, body: &[String], sz: Size, align: Align) {
    let offset = if align == Align::Top {
        max_offset(body.len(), sz.body_rows())
    } else {
        0
    };
    let draft = Draft {
        header: "◆ Terminal Jarvis 0.1.26".into(),
        cwd: "~/Projects/terminal-jarvis".into(),
        tagline: "● codex · 1/3 ready · gate:trivy".into(),
        section: section.into(),
        body: body.to_vec(),
        composer_left: "● codex".into(),
        composer_right: "INSERT".into(),
        composer_role: Role::Rule,
        prompt: "▎ ❯ type a command, harness, or ^O palette".into(),
        offset,
        hint: "^O palette · ^P agents · ^T theme · tab complete · esc mode · ? help".into(),
        footer_right: "default".into(),
        align,
    };
    println!("\n----- {name} @ {}x{} -----", sz.cols, sz.rows);
    for line in frame(sz, &draft).split("\r\n") {
        println!(
            "|{}|",
            crate::tui::screen::layout_degrade::strip_escapes(line)
        );
    }
}

#[test]
fn gallery() {
    use crate::tui::shell::{cmd_palette, cmd_palette_view, help, home_view, picker, status};
    let _env = help::tests::env_guard();
    let hs = [
        h("codex", "the CLI coding agent"),
        h("claude", "Anthropic's coding agent"),
        h("opencode", "the open source coding agent"),
    ];
    let (r, home) = (
        std::env::temp_dir(),
        std::env::temp_dir().join("tj-gallery-home"),
    );
    for sz in [
        Size { cols: 50, rows: 24 },
        Size { cols: 80, rows: 24 },
        Size {
            cols: 120,
            rows: 30,
        },
    ] {
        let w = sz.inner_cols();
        let hv = home_view::render_sized(&hs, &r, &home, w, sz.rows >= 25, None);
        let sv: Vec<String> = status::render_for(&hs, &r, &home, w)
            .lines()
            .map(String::from)
            .collect();
        let kv: Vec<String> = help::text(w).lines().map(String::from).collect();
        show("home", "Command Center", &hv, sz, Align::Center);
        show("status", "Readiness", &sv, sz, Align::Center);
        show("help", "Help", &kv, sz, Align::Top);
    }
    let sz80 = Size { cols: 80, rows: 24 };
    let pal = cmd_palette::CmdPalette::new("codex", "default");
    show(
        "palette",
        "Command Palette",
        &cmd_palette_view::window(&pal, 78, 19),
        sz80,
        Align::Center,
    );
    let ready = std::collections::BTreeSet::from(["codex".into()]);
    let pick = picker::Picker::new(&hs, Some("codex".into()), ready, None);
    show(
        "picker",
        "Fleet Picker",
        &pick.window(78, 19),
        sz80,
        Align::Center,
    );
}
