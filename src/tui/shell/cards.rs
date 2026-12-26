//! Cards: theme-unified TUI `show` card (delegating `plan` and row helpers to `cards_plan`).

use crate::cli::wrap;
use crate::contracts::{Capability, Harness};
use crate::tui::screen::{paint, section, Role};
use std::path::Path;

#[path = "cards_plan.rs"]
mod plan_card;

use plan_card::{find, support_role, wrapped_pair};

pub fn show(name: Option<&str>, harnesses: &[Harness], home: &Path) -> Result<String, String> {
    let harness = find(name, harnesses, home)?;
    let width = crate::tui::screen::size().inner_cols().min(92);
    let mut lines = vec![format!(
        "{} {}",
        paint(Role::Title, &harness.display),
        paint(Role::Dim, &format!("({})", harness.name))
    )];
    for line in wrap(&harness.description, width) {
        lines.push(paint(Role::Dim, &line));
    }
    lines.push(String::new());
    lines.push(section("the facts", Role::Accent, width));
    lines.extend(wrapped_pair(
        "binary",
        &harness.binary,
        10,
        Role::Value,
        width,
    ));
    lines.extend(wrapped_pair(
        "setup",
        &harness.setup_hint(),
        10,
        Role::Value,
        width,
    ));
    if let Some(s) = &harness.sunset {
        let today = crate::catalog::today_utc();
        let note = format!("{} {} · successor {}", s.verb(&today), s.at, s.successor());
        lines.extend(wrapped_pair("retirement", &note, 10, Role::Warn, width));
    }
    lines.push(String::new());
    lines.push(section("what it can do", Role::Accent2, width));
    let sum_w = width.saturating_sub(25).max(12);
    for plan in &harness.capabilities {
        let chip = paint(
            support_role(plan.support),
            &format!("[{:^8}]", plan.support.as_str()),
        );
        let cap = paint(Role::Label, &format!("{:<9}", plan.capability.as_str()));
        let wrap_w = if width >= 40 {
            sum_w
        } else {
            width.saturating_sub(4)
        };
        let wrapped = wrap(&plan.summary, wrap_w);
        if width >= 40 {
            lines.push(format!(
                "  {cap}  {chip}  {}",
                paint(Role::Value, &wrapped[0])
            ));
            for cont in &wrapped[1..] {
                lines.push(format!("{}{}", " ".repeat(25), paint(Role::Value, cont)));
            }
        } else {
            lines.push(format!("  {cap}  {chip}"));
            for cont in wrapped {
                lines.push(format!("    {}", paint(Role::Value, &cont)));
            }
        }
    }
    Ok(lines.join("\n"))
}

pub fn plan(
    name: Option<&str>,
    cap: Capability,
    harnesses: &[Harness],
    home: &Path,
) -> Result<String, String> {
    plan_card::render(name, cap, harnesses, home)
}
