//! HomeHero: active helm status pill, detail subtitle, and readiness strip
//! shared by the settled `home_view` dashboard and the boot intro animation.

#[path = "home_crest.rs"]
mod crest_art;

use crate::contracts::Harness;
use crate::tui::screen::{center_line, meter, paint, visible_width, Role};
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn crest(width: usize, tall: bool) -> Vec<String> {
    crest_art::crest(width, tall)
}

pub(crate) fn helm_pill(
    active: Option<&str>,
    harnesses: &[Harness],
    ready: &BTreeSet<String>,
    today: &str,
) -> String {
    let Some(h) = active.and_then(|n| harnesses.iter().find(|h| h.name == n)) else {
        return paint(Role::Dim, "○ no active harness");
    };
    let name = paint(Role::Title, &h.name);
    if let Some(adj) = h.retirement_adjective(today) {
        let badge = paint(Role::Warn, &format!("({adj})"));
        return format!("{} {name} {badge}", paint(Role::Warn, "◐"));
    }
    if ready.contains(&h.name) {
        format!("{} {name}", paint(Role::Ok, "●"))
    } else {
        format!(
            "{} {name} {}",
            paint(Role::Warn, "○"),
            paint(Role::Dim, "(not ready)")
        )
    }
}

pub(crate) fn helm_detail(active: Option<&str>, harnesses: &[Harness], width: usize) -> String {
    let Some(h) = active.and_then(|name| harnesses.iter().find(|h| h.name == name)) else {
        let msg = if width >= 54 {
            "press ^P to pick an agent · type a number to switch"
        } else {
            "press ^P to pick an agent"
        };
        return msg.into();
    };
    let full = format!("{}  ·  {}", h.description, h.setup_hint());
    if visible_width(&full) <= width {
        full
    } else {
        h.description.clone()
    }
}

pub(crate) fn gate_name(state_home: &Path) -> Option<String> {
    crate::gates::selected(state_home)
        .ok()
        .flatten()
        .map(|s| s.name)
}

pub(crate) fn status_strip(
    helm: &str,
    ready: usize,
    maintained: usize,
    gate: Option<&str>,
    width: usize,
) -> String {
    let bar = meter(ready, maintained, if width >= 66 { 14 } else { 8 });
    let stats = format!(
        "{bar} {}",
        paint(Role::Value, &format!("{ready}/{maintained} ready"))
    );
    let dot = paint(Role::Dim, "·");
    let g = gate
        .map(|n| {
            format!(
                "  {dot}  {}{}",
                paint(Role::Dim, "gate:"),
                paint(Role::Ok, n)
            )
        })
        .unwrap_or_default();
    let full = format!("{helm}  {dot}  {stats}{g}");
    let line = if visible_width(&full) <= width {
        full
    } else {
        format!("{helm}  {dot}  {stats}")
    };
    center_line(&line, width)
}
