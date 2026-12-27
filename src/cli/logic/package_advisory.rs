//! PackageAdvisory: pre-install vulnerability guidance for download/update.

use super::{args::Options, error, error::Failure};
use crate::contracts::{Capability, CapabilityPlan, Harness};
use crate::{gates, security};
use std::path::Path;

#[path = "package_prompt.rs"]
mod prompt_impl;
#[path = "package_report.rs"]
mod report;

/// `quiet` routes every announcement and warning through `row` instead of stderr,
/// so the streaming viewport never leaks `eprint!` onto the composer row.
pub fn check_quiet(
    harness: &Harness,
    plan: &CapabilityPlan,
    options: &Options,
    home: &Path,
    quiet: bool,
    row: &mut dyn FnMut(&str),
) -> error::Result<()> {
    if !matches!(plan.capability, Capability::Download | Capability::Update) || options.dry_run {
        return Ok(());
    }
    let gate_on = gates::selected(home)
        .map_err(|cause| {
            Failure::state(
                "gate_state_unreadable",
                cause.to_string(),
                "run `terminal-jarvis gate status`",
            )
        })?
        .is_some();
    let Some(package) = plan.package.as_deref() else {
        return report::uncheckable(harness, plan, gate_on, quiet, row);
    };
    if !gate_on {
        let msg = format!(
            "{} {} without a vulnerability check; `terminal-jarvis gate enable trivy` scans installs",
            report::verb(plan.capability),
            harness.name
        );
        return report::warn_ok(quiet, row, &msg);
    }
    report::announce(package, options, quiet, row);
    match security::package_check(package) {
        None => {
            if quiet {
                row("package check: skipped");
            } else {
                report::quiet_done(options, "skipped");
            }
            let msg = format!(
                "cannot pre-check {package} (npm and trivy must be on PATH); continuing without a package scan"
            );
            report::warn_ok(quiet, row, &msg)
        }
        Some(verdict) if verdict.clean => {
            report::clean(package, options, quiet, row);
            Ok(())
        }
        Some(verdict) => {
            let v = report::verb(plan.capability);
            if quiet {
                return Err(error::Failure::safety(
                    "package_findings",
                    format!(
                        "HIGH/CRITICAL findings for {package} before {v}: {}",
                        verdict.detail
                    ),
                    "review the findings, then run headless with --confirm to proceed",
                ));
            }
            eprintln!(
                "HIGH/CRITICAL findings for {package} before {v}:\n{}",
                verdict.detail
            );
            prompt_impl::continue_prompt(harness, plan, package, options)
        }
    }
}

#[cfg(test)]
#[path = "../tests/package_advisory_test.rs"]
mod tests;
