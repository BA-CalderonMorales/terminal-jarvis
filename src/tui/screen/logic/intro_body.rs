//! IntroBody: progressive telemetry reveal, readiness meter sweep, and
//! center-out expanding stage hairlines for the boot intro animation.

#[path = "intro_prism.rs"]
mod prism;

use super::{ease_out, IntroInput};
use crate::tui::screen::{center_line, layout, meter, paint, Role, Size};

pub(super) fn compose(step: usize, size: Size, inp: &IntroInput<'_>) -> Vec<String> {
    let inner = size.inner_cols();
    let mut out = prism::hero(step, size);
    if step >= 5 {
        let sub = paint(Role::Dim, "command center for coding agents");
        out.push(center_line(&sub, inner));
    }
    if step >= 6 {
        let anim_r = (inp.ready * (step - 5).min(5) + 2) / 5;
        let bar = meter(anim_r, inp.maintained, if inner >= 66 { 14 } else { 8 });
        let dot = paint(Role::Dim, "·");
        let g = inp
            .gate
            .map(|n| {
                format!(
                    "  {dot}  {}{}",
                    paint(Role::Dim, "gate:"),
                    paint(Role::Ok, n)
                )
            })
            .unwrap_or_default();
        let cnt = paint(Role::Value, &format!("{anim_r}/{} ready", inp.maintained));
        out.extend([
            String::new(),
            center_line(&format!("{}  {dot}  {bar} {cnt}{g}", inp.helm_pill), inner),
            center_line(&paint(Role::Dim, inp.helm_detail), inner),
        ]);
    }
    if step >= 10 {
        out.push(String::new());
        out.extend(inp.fleet_rows.iter().cloned());
    }
    if step >= 12 {
        out.push(String::new());
        out.extend(inp.action_rows.iter().cloned());
    }
    out
}

pub(super) fn expand_rules(painted: String, step: usize, size: Size) -> String {
    if step >= 6 {
        return painted;
    }
    let inner = size.inner_cols();
    let w = ((inner as f32) * ease_out(step, 5)).round().max(4.0) as usize;
    let expand = center_line(&paint(Role::Rule, &"─".repeat(w.min(inner))), inner);
    let bar = layout::pad(
        &format!("{}{expand}", " ".repeat(size.side_margin())),
        size.cols,
    );
    let mut rows: Vec<String> = painted
        .trim_start_matches("\x1b[H")
        .split("\r\n")
        .map(String::from)
        .collect();
    if rows.len() > 4 {
        rows[1] = bar.clone();
        let comp = rows.len().saturating_sub(3);
        rows[comp] = bar;
    }
    format!("\x1b[H{}", rows.join("\r\n"))
}
