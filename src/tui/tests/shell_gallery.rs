//! Gallery: renders each shell layout at 50/80/120 cols for visual review:
//! `cargo test --lib gallery -- --nocapture`.

use crate::contracts::Harness;
use crate::tui::screen::{frame, Draft, Role, Size};

fn harness(name: &str, description: &str) -> Harness {
    Harness {
        name: name.into(),
        display: name.into(),
        description: description.into(),
        binary: name.into(),
        env_mode: crate::contracts::EnvMode::None,
        env: vec![],
        capabilities: vec![],
        sunset: None,
    }
}

fn show(name: &str, section: &str, body: &[String], cols: usize, bottom: bool) {
    let draft = Draft {
        header: "◆ Terminal Jarvis 0.1.26".into(),
        cwd: "~/Projects/terminal-jarvis".into(),
        tagline: "● codex · 1/3 ready · gate:trivy".into(),
        section: section.into(),
        body: body.to_vec(),
        composer_left: "● codex".into(),
        composer_right: "INSERT".into(),
        composer_role: Role::Rule,
        prompt: "❯ ".into(),
        offset: 0,
        hint: "^O palette · ^P agents · ^T theme · tab complete · esc mode · ? help".into(),
        footer_right: "default".into(),
        bottom,
    };
    println!("\n----- {name} @ {cols} cols -----");
    for line in frame(Size { cols, rows: 24 }, &draft).split("\r\n") {
        let plain = crate::tui::screen::layout_degrade::strip_escapes(line);
        println!("|{plain}|");
    }
}

fn lines(text: &str) -> Vec<String> {
    text.lines().map(String::from).collect()
}

fn install_card() -> Vec<String> {
    use crate::tui::screen::paint;
    use crate::tui::shell::{session, stream_rows, verdict};
    let mut rows = vec![
        paint(Role::Accent, &session::chapter("install droid")),
        paint(
            Role::Value,
            "install droid · remote script · app.factory.ai",
        ),
    ];
    for line in [
        "INFO  Downloading Factory CLI v0.244.0 for linux-x64",
        "WARN  PATH does not include ~/.local/bin yet",
        "INFO  Installed to /home/bmoe/.local/bin/droid",
    ] {
        rows.push(stream_rows::render(line));
    }
    let elapsed = std::time::Duration::from_millis(3_200);
    let (_, card, _) = verdict::text("droid", "installed", true, &Ok((0, String::new())), elapsed);
    rows.push(paint(Role::Ok, &format!("✓ {card}")));
    rows
}

#[test]
fn gallery() {
    let _env = crate::tui::shell::help::tests::env_guard();
    let harnesses = [
        harness("codex", "the CLI coding agent"),
        harness("claude", "Anthropic's coding agent"),
        harness("opencode", "the open source coding agent"),
    ];
    let root = std::env::temp_dir();
    let home = root.join("tj-gallery-home");
    for cols in [50usize, 80, 120] {
        let inner = cols - 2;
        let welcome = crate::tui::shell::home_view::render(&harnesses, &root, &home, inner);
        let status = lines(&crate::tui::shell::status::render_for(
            &harnesses, &root, &home, inner,
        ));
        let help = lines(&crate::tui::shell::help::text(inner));
        show("home", "Command Center", &welcome, cols, false);
        show("status", "Readiness", &status, cols, false);
        show("help", "Help", &help, cols, false);
        show("install card", "install droid", &install_card(), cols, true);
    }
    let pal = crate::tui::shell::cmd_palette::CmdPalette::new("codex", "default");
    let pal_rows = crate::tui::shell::cmd_palette_view::window(&pal, 78, 19);
    show("palette", "Command Palette", &pal_rows, 80, false);
    let ready = std::collections::BTreeSet::from(["codex".to_string()]);
    let pick =
        crate::tui::shell::picker::Picker::new(&harnesses, Some("codex".into()), ready, None);
    show("picker", "Fleet Picker", &pick.window(78, 19), 80, false);
}
