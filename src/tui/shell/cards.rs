//! Cards: theme-unified TUI `show` card (delegating `plan` to `cards_plan`).

use crate::contracts::{Capability, Harness, SupportState};
use crate::tui::screen::{clip_line, paint, pair, section, Role};
use std::path::Path;

#[path = "cards_plan.rs"]
mod plan_card;

pub fn show(name: Option<&str>, harnesses: &[Harness], home: &Path) -> Result<String, String> {
    let harness = find(name, harnesses, home)?;
    let width = crate::tui::screen::size().inner_cols().min(92);
    let mut lines = vec![
        format!(
            "{} {}",
            paint(Role::Title, &harness.display),
            paint(Role::Dim, &format!("({})", harness.name))
        ),
        paint(Role::Dim, &harness.description),
        String::new(),
        section("the facts", Role::Accent, width),
        format!("  {}", pair("binary", &harness.binary, 10)),
        format!("  {}", pair("setup", &harness.setup_hint(), 10)),
    ];
    if let Some(note) = retirement_note(harness) {
        let lbl = paint(Role::Label, "retirement");
        lines.push(format!("  {lbl}  {}", paint(Role::Warn, &note)));
    }
    lines.push(String::new());
    lines.push(section("what it can do", Role::Accent2, width));
    for plan in &harness.capabilities {
        let chip = paint(
            support_role(plan.support),
            &format!("[{:^8}]", plan.support.as_str()),
        );
        let cap = paint(Role::Label, &format!("{:<9}", plan.capability.as_str()));
        let row = format!("  {cap}  {chip}  {}", paint(Role::Value, &plan.summary));
        lines.push(clip_line(&row, width));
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

pub(super) fn find<'a>(
    name: Option<&str>,
    harnesses: &'a [Harness],
    home: &Path,
) -> Result<&'a Harness, String> {
    let target = match name {
        Some(n) => n.to_string(),
        None => super::fleet::active(home).ok_or_else(|| {
            "no active harness is selected; pass a harness name or use one".to_string()
        })?,
    };
    harnesses
        .iter()
        .find(|h| h.name == target)
        .ok_or_else(|| format!("unknown harness '{target}'"))
}

pub(super) fn retirement_note(harness: &Harness) -> Option<String> {
    let sunset = harness.sunset.as_ref()?;
    let today = crate::catalog::today_utc();
    Some(format!(
        "{} {} · successor {}",
        sunset.verb(&today),
        sunset.at,
        sunset.successor()
    ))
}

pub(super) fn support_role(state: SupportState) -> Role {
    match state {
        SupportState::Verified | SupportState::Expected => Role::Ok,
        SupportState::Manual | SupportState::Unknown => Role::Warn,
        SupportState::Stub | SupportState::Unsupported | SupportState::Disabled => Role::Dim,
    }
}
