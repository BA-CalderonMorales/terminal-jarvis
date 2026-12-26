use super::{help_text, style, table};

pub fn text() -> String {
    if style::plain() {
        return help_text::PLAIN.to_string();
    }
    let rows = vec![
        vec![
            "tui | bare terminal-jarvis".into(),
            "Open the interactive harness switcher".into(),
        ],
        vec![
            "list | graveyard | show <h> | check".into(),
            "Inspect harnesses, retirements, and readiness".into(),
        ],
        vec![
            "use <harness> | current".into(),
            "Select and inspect the active harness".into(),
        ],
        vec![
            "plan [harness] <capability>".into(),
            "Preview a command without running it".into(),
        ],
        vec![
            "run | install | uninstall | update".into(),
            "Execute or manage a harness capability".into(),
        ],
        vec![
            "auth | config | cache | security".into(),
            "Inspect local setup and security posture".into(),
        ],
        vec![
            "gate [status|list|enable|disable|run]".into(),
            "Control optional local security gates".into(),
        ],
        vec![
            "settings [list|set|reset]".into(),
            "Toggle optional features and Labs flags".into(),
        ],
        vec![
            "version | --update [--dry-run]".into(),
            "Inspect or update Terminal Jarvis".into(),
        ],
    ];
    let flags = vec![
        vec![
            "--plain".into(),
            "Stable line-oriented output for automation".into(),
        ],
        vec!["--no-color".into(), "Disable terminal color".into()],
        vec!["--json".into(), "Emit one versioned JSON document".into()],
        vec![
            "--verbose".into(),
            "Expand check or version diagnostics".into(),
        ],
        vec![
            "--dry-run".into(),
            "Preview lifecycle operations without effects".into(),
        ],
        vec![
            "--no-input".into(),
            "Guarantee that no prompt is opened".into(),
        ],
        vec![
            "--confirm=OP:TARGET".into(),
            "Bind noninteractive intent".into(),
        ],
        vec![
            "--allow-dangerous".into(),
            "Separately opt in to dangerous execution".into(),
        ],
        vec!["--".into(), "Forward following flags to a child".into()],
        vec!["--info".into(), "Show version provenance".into()],
        vec![
            "--update --dry-run".into(),
            "Print the selected package-manager command".into(),
        ],
    ];
    let mut out = style::banner(
        "Terminal Jarvis",
        "Command center for orchestrating context switching between coding-agent harnesses",
    );
    out.push_str(&table::render("Commands", &["COMMAND", "PURPOSE"], &rows));
    out.push('\n');
    out.push_str(&table::render("Global Flags", &["FLAG", "PURPOSE"], &flags));
    out.push_str("\nExamples\n  terminal-jarvis tui\n  terminal-jarvis use opencode\n  terminal-jarvis plan codex headless\n  terminal-jarvis settings\n  terminal-jarvis gate enable trivy\n");
    out
}
