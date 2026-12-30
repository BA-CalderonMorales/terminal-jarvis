use crate::contracts::{CapabilityPlan, Harness, SupportState};

/// The lifecycle word a fleet list shows: `maintained` until upstream
/// announces a retirement, then `retiring` or `retired` by the given date.
pub fn status(harness: &Harness, today: &str) -> &'static str {
    harness.retirement_adjective(today).unwrap_or("maintained")
}

pub fn support_summary(harness: &Harness) -> String {
    let states = [
        SupportState::Verified,
        SupportState::Expected,
        SupportState::Manual,
        SupportState::Stub,
        SupportState::Unsupported,
        SupportState::Disabled,
        SupportState::Unknown,
    ];
    let summary = states
        .iter()
        .filter_map(|state| {
            let count = harness
                .capabilities
                .iter()
                .filter(|plan| plan.support == *state)
                .count();
            (count > 0).then(|| format!("{}={count}", state.as_str()))
        })
        .collect::<Vec<_>>()
        .join(",");
    if summary.is_empty() {
        "unclaimed".to_string()
    } else {
        summary
    }
}

pub fn capability_row(plan: &CapabilityPlan) -> Vec<String> {
    vec![
        plan.capability.to_string(),
        plan.support.as_str().to_string(),
        plan.evidence.as_str().to_string(),
        effect(plan),
        platforms(plan),
        freshness(plan),
    ]
}

pub fn plain_capability(plan: &CapabilityPlan) -> String {
    format!(
        "capability={} support={} evidence={} effect={} platforms={} executable={} source={} verified_at={} summary={}\n",
        plan.capability,
        plan.support.as_str(),
        plan.evidence.as_str(),
        effect(plan),
        platforms(plan),
        plan.executable,
        plan.source,
        plan.verified_at,
        plan.summary
    )
}

pub fn effect(plan: &CapabilityPlan) -> String {
    format!(
        "{} network={} interaction={}",
        plan.effect.as_str(),
        plan.network,
        plan.interaction.as_str()
    )
}

pub fn platforms(plan: &CapabilityPlan) -> String {
    if plan.platforms.is_empty() {
        "none".to_string()
    } else {
        plan.platforms.join(",")
    }
}

pub fn freshness(plan: &CapabilityPlan) -> String {
    freshness_at(plan, &crate::catalog::today_utc())
}

pub fn freshness_at(plan: &CapabilityPlan, today: &str) -> String {
    let as_of = if today.len() == 10 {
        format!("{today}T00:00:00Z")
    } else {
        today.to_string()
    };
    let status = crate::catalog::freshness_at(plan, &as_of);
    format!("{} ({status})", plan.verified_at)
}

#[cfg(test)]
#[path = "../tests/output_truth_test.rs"]
mod tests;
