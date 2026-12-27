//! HelpGroups: keyboard shortcuts and command groups for the TUI help view.

pub type Row = (&'static str, &'static str);

pub const KEYS: &[Row] = &[
    ("^O", "open the command palette"),
    ("^P", "open the interactive fleet picker"),
    ("^T", "cycle terminal color themes live"),
    ("← → / ^A ^E", "move cursor; ^W word, ^K end, ^U clear"),
    ("tab", "accept ghost completion / complete token"),
    ("esc / i", "toggle Normal mode and Insert mode"),
    ("↑ ↓ / j k", "scroll body (Normal) or recall history"),
    (
        "h / l / s / , / ?",
        "Normal shortcuts: home, agents, status, settings, help",
    ),
    ("q / ^D", "leave the command center"),
];

pub const GROUPS: &[(&str, &[&str])] = &[
    (
        "Your agents",
        &[
            "list [filter]",
            "graveyard",
            "show <harness>",
            "use <harness> | <n> | <name>",
            "run <harness> [args]",
        ],
    ),
    (
        "Preview and change",
        &[
            "plan [harness] <cap>",
            "install <harness>",
            "uninstall <harness>",
            "update <harness>",
        ],
    ),
    (
        "Security and setup",
        &[
            "gate [status|enable|disable]",
            "auth | config | cache | security",
            "settings [list|set|reset]",
        ],
    ),
    (
        "Session",
        &[
            "converse <n> <a> <b> <topic>",
            "/debug [on|off]",
            "home | clear",
            "exit | quit",
        ],
    ),
];
