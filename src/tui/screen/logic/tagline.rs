//! Tagline: right-aligned top-bar fleet telemetry -- active harness dot,
//! fleet readiness count, optional retirement notice, and gate posture.

use crate::tui::screen::{paint, Role};

/// The top bar's right-side telemetry cluster: active harness, readiness, and
/// security gate in one concise, scannable line with zero duplication.
pub fn tagline(active: &str, ready: usize, total: usize, gate: Option<&str>) -> String {
    let all = total > 0 && ready == total;
    let (dot, name_role) = if active == "none" {
        (paint(Role::Dim, "○"), Role::Dim)
    } else {
        (paint(Role::Ok, "●"), Role::Accent)
    };
    let fleet = format!("{ready}/{total} ready");
    let gate_part = match gate {
        Some(name) => format!("{}{}", paint(Role::Dim, "gate:"), paint(Role::Ok, name)),
        None => paint(Role::Dim, "gate:off"),
    };
    format!(
        "{dot} {} · {} · {gate_part}",
        paint(name_role, active),
        paint(if all { Role::Ok } else { Role::Warn }, &fleet)
    )
}

#[cfg(test)]
#[path = "../../tests/tagline.rs"]
mod tests;
