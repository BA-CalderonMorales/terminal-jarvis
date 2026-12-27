//! CardsPlan: centered-stage TUI `plan` card preserving every safety, platform,
//! freshness, and confirmation fact from `cli::logic::output_plan`, plus shared
//! width-aware card wrapping helpers.

use crate::cli::{logic::output_plan, wrap};
use crate::contracts::{Capability, CommandPlan, Effect, Harness, SupportState};
use crate::tui::screen::{center_line, centered_section, paint, visible_width, Role};
use std::path::Path;

pub(super) fn render(
    name: Option<&str>,
    cap: Capability,
    harnesses: &[Harness],
    home: &Path,
) -> Result<String, String> {
    let harness = find(name, harnesses, home)?;
    let plan = harness
        .plan(cap)
        .ok_or_else(|| format!("{} has no '{}' capability", harness.name, cap))?;
    let cmd = CommandPlan::new(plan.command.command.clone(), plan.command.args.clone());
    let width = crate::tui::screen::size().inner_cols();
    let groups = output_plan::groups_on(harness, plan, &cmd, &crate::catalog::today_utc());
    let head = format!(
        "{}  {}",
        paint(Role::Accent, "◆"),
        paint(Role::Title, &format!("Plan: {} {cap}", harness.name))
    );
    let mut lines = vec![center_line(&head, width)];
    for (idx, group) in groups.iter().enumerate() {
        let lw = group
            .rows
            .iter()
            .map(|r| r.label.len())
            .max()
            .unwrap_or(8)
            .max(8);
        lines.push(String::new());
        let heading = match group.heading.as_str() {
            "the facts" => "The Facts",
            "the command" => "The Command",
            other => other,
        };
        let role = if idx == 0 {
            Role::Accent
        } else {
            Role::Accent2
        };
        lines.push(centered_section(heading, role, width));
        for row in &group.rows {
            let r = match row.label.as_str() {
                "support" => support_role(plan.support),
                "retirement" => Role::Warn,
                "effect" | "intent" if plan.effect == Effect::Dangerous => Role::Warn,
                _ => Role::Value,
            };
            lines.extend(wrapped_pair(&row.label, &row.value, lw, r, width));
        }
    }
    Ok(lines.join("\n"))
}

pub(super) fn wrapped_pair(label: &str, val: &str, lw: usize, role: Role, w: usize) -> Vec<String> {
    if visible_width(val) <= w.saturating_sub(4 + lw) {
        let lbl = paint(Role::Label, &format!("{label:<lw$}"));
        return vec![format!("  {lbl}  {}", paint(role, val))];
    }
    let mut out = vec![format!("  {}", paint(Role::Label, label))];
    for line in wrap(val, w.saturating_sub(4)) {
        out.push(format!("    {}", paint(role, &line)));
    }
    out
}

pub(super) fn find<'a>(
    name: Option<&str>,
    harnesses: &'a [Harness],
    home: &Path,
) -> Result<&'a Harness, String> {
    let target = match name {
        Some(n) => n.to_string(),
        None => super::super::fleet::active(home).ok_or_else(|| {
            "no active harness is selected; pass a harness name or use one".to_string()
        })?,
    };
    harnesses
        .iter()
        .find(|h| h.name == target)
        .ok_or_else(|| format!("unknown harness '{target}'"))
}

pub(super) fn support_role(state: SupportState) -> Role {
    match state {
        SupportState::Verified | SupportState::Expected => Role::Ok,
        SupportState::Manual | SupportState::Unknown => Role::Warn,
        SupportState::Stub | SupportState::Unsupported | SupportState::Disabled => Role::Dim,
    }
}
