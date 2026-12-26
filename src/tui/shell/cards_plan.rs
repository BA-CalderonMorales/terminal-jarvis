//! CardsPlan: theme-unified TUI `plan` card renderer.

use super::{find, retirement_note, support_role};
use crate::contracts::{Capability, CommandPlan, Harness};
use crate::tui::screen::{clip_line, paint, pair, section, Role};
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
    let sup = paint(support_role(plan.support), plan.support.as_str());
    let mut lines = vec![
        paint(Role::Title, &format!("Plan: {} {cap}", harness.name)),
        String::new(),
        section("the facts", Role::Accent, width),
        format!("  {}", pair("summary", &plan.summary, 11)),
        format!("  {}  {sup}", paint(Role::Label, "support    ")),
        format!("  {}", pair("evidence", plan.evidence.as_str(), 11)),
        format!("  {}", pair("executable", &plan.executable, 11)),
        format!("  {}", pair("source", &plan.source, 11)),
        String::new(),
        section("the command", Role::Accent2, width),
        format!("  {}", pair("command", &command.render(), 11)),
        format!("  {}", pair("environment", &harness.setup_hint(), 11)),
    ];
    if let Some(note) = retirement_note(harness) {
        let lbl = paint(Role::Label, "retirement ");
        lines.push(format!("  {lbl}  {}", paint(Role::Warn, &note)));
    }
    Ok(lines
        .into_iter()
        .map(|l| clip_line(&l, width))
        .collect::<Vec<_>>()
        .join("\n"))
}
