//! CardsPlan: theme-unified TUI `plan` card preserving every safety, platform,
//! freshness, and confirmation fact from `cli::logic::output_plan`, plus shared
//! width-aware card wrapping helpers.

use crate::cli::{logic::output_plan, wrap};
use crate::contracts::{Capability, CommandPlan, Effect, Harness, SupportState};
use crate::tui::screen::{paint, section, visible_width, Role};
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
    let command = CommandPlan::new(plan.command.command.clone(), plan.command.args.clone());
    let width = crate::tui::screen::size().inner_cols().min(92);
    let today = crate::catalog::today_utc();
    let groups = output_plan::groups_on(harness, plan, &command, &today);
    let mut lines = vec![paint(Role::Title, &format!("Plan: {} {cap}", harness.name))];
    for (idx, group) in groups.iter().enumerate() {
        let label_w = group
            .rows
            .iter()
            .map(|r| r.label.chars().count())
            .max()
            .unwrap_or(8)
            .max(8);
        lines.push(String::new());
        let role = if idx == 0 {
            Role::Accent
        } else {
            Role::Accent2
        };
        lines.push(section(&group.heading, role, width));
        for row in &group.rows {
            let r = match row.label.as_str() {
                "support" => support_role(plan.support),
                "retirement" => Role::Warn,
                "effect" | "intent" if plan.effect == Effect::Dangerous => Role::Warn,
                _ => Role::Value,
            };
            lines.extend(wrapped_pair(&row.label, &row.value, label_w, r, width));
        }
    }
    Ok(lines.join("\n"))
}

pub(super) fn wrapped_pair(
    label: &str,
    value: &str,
    label_w: usize,
    role: Role,
    width: usize,
) -> Vec<String> {
    let avail = width.saturating_sub(4 + label_w);
    if visible_width(value) <= avail {
        let lbl = paint(Role::Label, &format!("{label:<label_w$}"));
        return vec![format!("  {lbl}  {}", paint(role, value))];
    }
    let mut out = vec![format!("  {}", paint(Role::Label, label))];
    for line in wrap(value, width.saturating_sub(4)) {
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
