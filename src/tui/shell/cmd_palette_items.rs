//! CmdPaletteItems: catalog of Terminal Jarvis actions surfaced by ^O.

use super::cmd_palette::PaletteItem;

type Spec = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    bool,
);

#[rustfmt::skip]
const FLEET: &[Spec] = &[
    ("Fleet", "Switch agent (Fleet Picker)", "^P", "Filter, inspect, install, or switch harnesses", "list", false),
    ("Fleet", "Fleet readiness dashboard", "status", "See ready, installable, and retiring harnesses", "status", false),
    ("Fleet", "Retired harnesses (Graveyard)", "graveyard", "View sunset dates, stories, and successors", "graveyard", false),
];

#[rustfmt::skip]
const ACTIVE: &[(&str, &str, &str, &str, bool)] = &[
    ("Launch", "run", "Open the active harness interactive UI", "", false),
    ("Inspect", "show", "Capabilities, setup, and support truth", "", false),
    ("Install", "install", "Install through the active security gate", "", false),
    ("Update", "update", "Update through the active security gate", "", false),
    ("Preview plan for", "plan", "Prefill a capability plan preview", " ", true),
];

#[rustfmt::skip]
const SESSION: &[Spec] = &[
    ("Preferences", "Open Settings & Labs flags", "settings", "Toggle features, Labs flags, and themes", "settings", false),
    ("Preferences", "Security gate status", "gate", "Inspect or toggle the local security scanner", "gate", false),
    ("Session", "Command Center home", "home", "Return to the live command center overview", "home", false),
    ("Session", "Converse between two agents...", "converse", "Prefill a multi-turn agent conversation", "converse 2 ", true),
    ("Session", "Keyboard & command help", "?", "View grouped shortcuts and command reference", "help", false),
    ("Session", "Quit Terminal Jarvis", "exit", "Leave the command center cleanly", "exit", false),
];

fn item(g: &'static str, l: String, s: &'static str, d: &str, c: String, p: bool) -> PaletteItem {
    PaletteItem {
        group: g,
        label: l,
        shortcut: s,
        detail: d.into(),
        command: c,
        prefill: p,
    }
}

fn from_spec(s: &Spec) -> PaletteItem {
    item(s.0, s.1.into(), s.2, s.3, s.4.into(), s.5)
}

pub fn build(active: &str, theme: &str) -> Vec<PaletteItem> {
    let mut out: Vec<PaletteItem> = FLEET.iter().map(from_spec).collect();
    if active != "none" {
        for &(verb, short, desc, suffix, prefill) in ACTIVE {
            let label = if prefill {
                format!("{verb} {active}...")
            } else {
                format!("{verb} {active}")
            };
            let cmd = format!("{short} {active}{suffix}");
            out.push(item("Active", label, short, desc, cmd, prefill));
        }
    }
    out.push(item(
        "Preferences",
        format!("Cycle theme (now: {theme})"),
        "^T",
        "Switch live between all 6 terminal palettes",
        "/theme".into(),
        false,
    ));
    out.extend(SESSION.iter().map(from_spec));
    out
}
