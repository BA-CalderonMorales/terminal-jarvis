//! HomeGrid: the ready-agent quick-switch grid and quick-action strip for
//! `home_view`. Pure width-responsive layout helpers.

use crate::contracts::Harness;
use crate::tui::screen::{clip_line, meter, paint, section, Role};
use std::collections::BTreeSet;

pub(super) fn fleet_block(
    harnesses: &[Harness],
    ready: &BTreeSet<String>,
    ready_count: usize,
    maintained: usize,
    today: &str,
    width: usize,
) -> Vec<String> {
    let bar_w = if width >= 54 { 20 } else { 10 };
    let tip = if width >= 58 {
        "  type number or name to switch"
    } else {
        ""
    };
    let mut out = vec![
        section("Ready Fleet", Role::Ok, width),
        format!(
            "  {}  {}{}",
            meter(ready_count, maintained, bar_w),
            paint(Role::Value, &format!("{ready_count}/{maintained} ready")),
            paint(Role::Dim, tip)
        ),
    ];
    let ready_list: Vec<(usize, &Harness)> = harnesses
        .iter()
        .enumerate()
        .filter(|(_, h)| h.retirement_adjective(today).is_none() && ready.contains(&h.name))
        .collect();
    if ready_list.is_empty() {
        let msg = if width >= 58 {
            "No harnesses installed yet · press ^P to browse and install"
        } else {
            "None installed yet · press ^P to browse"
        };
        out.push(format!("  {}", paint(Role::Dim, msg)));
        return out;
    }
    let cols = 1 + usize::from(width >= 48) + usize::from(width >= 74);
    let cell_w = width.saturating_sub(2) / cols;
    let shown = ready_list.len().min(cols * 4);
    for chunk in ready_list[..shown].chunks(cols) {
        let mut row = String::from("  ");
        for (pos, h) in chunk {
            let name = clip_line(&h.name, cell_w.saturating_sub(6));
            let pad = " ".repeat(cell_w.saturating_sub(5 + name.chars().count()));
            let num = paint(Role::Dim, &format!("{:>2}", pos + 1));
            row.push_str(&format!(
                "{num} {} {}{pad}",
                paint(Role::Ok, "●"),
                paint(Role::Value, &name)
            ));
        }
        out.push(row.trim_end().to_string());
    }
    if ready_list.len() > shown {
        let rest = ready_list.len() - shown;
        out.push(format!(
            "  {}",
            paint(Role::Dim, &format!("+{rest} more ready · press ^P"))
        ));
    }
    out
}

pub(super) fn actions_block(width: usize) -> Vec<String> {
    let pairs = [
        ("^P / list", "Fleet picker"),
        ("^O", "Command palette"),
        ("^T / theme", "Switch theme"),
        ("status", "Readiness matrix"),
        ("settings", "Flags & Labs"),
        ("? / help", "Keys & commands"),
    ];
    let mut out = vec![section("Quick Actions", Role::Accent2, width)];
    let cols = if width >= 62 { 2 } else { 1 };
    let col_w = (width.saturating_sub(2)) / cols;
    for chunk in pairs.chunks(cols) {
        let mut row = String::from("  ");
        for (key, desc) in chunk {
            let pad = col_w.saturating_sub(12 + desc.len());
            row.push_str(&format!(
                "{}  {}{}",
                paint(Role::Label, &format!("{key:<10}")),
                paint(Role::Dim, desc),
                " ".repeat(pad)
            ));
        }
        out.push(row.trim_end().to_string());
    }
    out
}
