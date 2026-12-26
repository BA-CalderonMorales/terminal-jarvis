use crate::cli::logic::{output_fields as fields, output_plan, style, table, value_block};
use crate::contracts::{Capability, CommandPlan, Harness};

pub fn list(harnesses: &[Harness]) -> String {
    list_on(harnesses, &crate::catalog::today_utc())
}

pub fn list_on(harnesses: &[Harness], today: &str) -> String {
    if style::plain() {
        return harnesses
            .iter()
            .map(|h| {
                format!(
                    "{} support={} status={} - {}\n",
                    h.name,
                    crate::cli::logic::output_truth::support_summary(h),
                    crate::cli::logic::output_truth::status(h, today),
                    h.description
                )
            })
            .collect();
    }
    let mut ready = 0usize;
    let rows = harnesses
        .iter()
        .map(|h| {
            let raw = crate::cli::logic::output_truth::status(h, today);
            let is_ready = h.sunset.is_none()
                && crate::diagnostics::has_executable_support(h)
                && crate::security::command_on_path(&h.binary);
            if is_ready {
                ready += 1;
            }
            let status = match raw {
                "retiring" => style::warning("retiring"),
                "retired" => style::dim("retired"),
                _ if is_ready => style::success("ready"),
                other => other.to_string(),
            };
            vec![h.name.clone(), status, h.description.clone()]
        })
        .collect::<Vec<_>>();
    let table = table::render(
        "Available Harnesses",
        &["NAME", "STATUS", "DESCRIPTION"],
        &rows,
    );
    format!("{table}{}", footer(harnesses, today, ready))
}

fn footer(harnesses: &[Harness], today: &str, ready: usize) -> String {
    let count = |word: &str| {
        harnesses
            .iter()
            .filter(|h| h.retirement_adjective(today) == Some(word))
            .count()
    };
    let (retired, retiring) = (count("retired"), count("retiring"));
    let base = format!(
        "{} harnesses · {retired} retired · {retiring} retiring",
        harnesses.len()
    );
    let full = format!("{base} · {ready} ready");
    let line = if full.chars().count() <= table::terminal_width() {
        full
    } else {
        base
    };
    format!("\n{line}\n")
}

pub fn plan(harness: &Harness, capability: Capability) -> String {
    plan_with_extra(harness, capability, &[])
}

pub fn plan_with_extra(harness: &Harness, capability: Capability, extra: &[String]) -> String {
    plan_with_extra_on(harness, capability, extra, &crate::catalog::today_utc())
}

pub fn plan_with_extra_on(
    harness: &Harness,
    capability: Capability,
    extra: &[String],
    today: &str,
) -> String {
    let plan = harness
        .plan(capability)
        .expect("validated harness capability");
    let mut command = CommandPlan::new(plan.command.command.clone(), plan.command.args.clone());
    command.args.extend_from_slice(extra);
    if style::plain() {
        return output_plan::plain_on(harness, plan, &command, today);
    }
    let mut lines = vec![format!("Plan: {} {capability}", harness.name)];
    lines.extend(value_block::card(
        &output_plan::groups_on(harness, plan, &command, today),
        fields::width(),
    ));
    lines.join("\n")
}
