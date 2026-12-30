//! Show: the harness detail surface. The rich card is grouped -- the facts,
//! the support, then what the harness can do -- `--plain` keeps key=value.

use super::super::{output_fields as fields, style, value_block};
use crate::cli::structs::value_block::{Group, Row};
use crate::contracts::{Harness, SupportState};

fn support_rows(harness: &Harness) -> Vec<Row> {
    let order = [
        SupportState::Verified,
        SupportState::Expected,
        SupportState::Manual,
        SupportState::Stub,
        SupportState::Unsupported,
        SupportState::Unknown,
        SupportState::Disabled,
    ];
    let mut counts = order.map(|state| (state, 0));
    for plan in &harness.capabilities {
        if let Some((_, count)) = counts.iter_mut().find(|(state, _)| *state == plan.support) {
            *count += 1;
        }
    }
    counts
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(state, count)| Row::new(state.as_str(), count.to_string()))
        .collect()
}

fn capability_rows(harness: &Harness) -> Vec<Row> {
    harness
        .capabilities
        .iter()
        .map(|p| {
            Row::new(
                &p.capability.to_string(),
                format!("[{}] {}", p.support.as_str(), p.summary),
            )
        })
        .collect()
}

pub fn show(harness: &Harness) -> String {
    show_on(harness, &crate::catalog::today_utc())
}

pub fn show_on(harness: &Harness, today: &str) -> String {
    if style::plain() {
        let mut out = format!(
            "{} ({})\n{}\nbinary: {}\nsetup: {}\nsupport: {}\n",
            harness.display,
            harness.name,
            harness.description,
            harness.binary,
            harness.setup_hint(),
            crate::cli::logic::output_truth::support_summary(harness)
        );
        if let Some(sunset) = &harness.sunset {
            out.push_str(&format!(
                "retirement: {} {} · replaced by {}\n",
                sunset.verb(today),
                sunset.at,
                sunset.successor()
            ));
        }
        for plan in &harness.capabilities {
            out.push_str(&crate::cli::logic::output_truth::plain_capability(plan));
        }
        return out;
    }
    let width = fields::width();
    let mut lines = vec![format!("{} ({})", harness.display, harness.name)];
    lines.extend(fields::section(String::new(), &harness.description, width));
    lines.push(String::new());
    let facts = [
        Row::new("binary", &harness.binary),
        Row::new("setup", harness.setup_hint()),
    ]
    .into_iter()
    .chain(super::graveyard::retirement_on(harness, today))
    .collect();
    lines.extend(value_block::card(
        &[
            Group::new("the facts", facts),
            Group::new("the support", support_rows(harness)),
            Group::new("what it can do", capability_rows(harness)),
        ],
        width,
    ));
    lines.join("\n")
}
