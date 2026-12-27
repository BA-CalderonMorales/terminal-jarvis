//! One authorization chain for ordinary runs and conversation turns.
use super::{args::Options, error, gate_skip, guard_intent, guard_policy};
use crate::contracts::{CapabilityPlan, Harness};
use std::path::Path;

pub type Ask<'a> = dyn FnMut(&str, &str, bool) -> error::Result<()> + 'a;
pub struct Request<'a> {
    pub harness: &'a Harness,
    pub plan: &'a CapabilityPlan,
    pub extra: &'a [String],
    pub options: &'a Options,
    pub home: &'a Path,
    pub explicit: bool,
}

pub struct Authorized<'a> {
    plan: &'a CapabilityPlan,
    extra: Vec<String>,
    preview: bool,
}

pub fn check<'a>(request: Request<'a>, ask: &mut Ask<'_>) -> error::Result<Authorized<'a>> {
    policy(&request)?;
    guard_intent::check_with(
        request.harness,
        request.plan,
        request.extra,
        request.options,
        request.explicit,
        ask,
    )?;
    finish(request, None)
}

pub fn check_streaming<'a>(
    request: Request<'a>,
    paint: &mut dyn FnMut(&str),
) -> error::Result<Authorized<'a>> {
    policy(&request)?;
    guard_intent::check_with(
        request.harness,
        request.plan,
        request.extra,
        request.options,
        request.explicit,
        &mut |lead, token, default_yes| super::guard_prompt::ask(paint, lead, token, default_yes),
    )?;
    finish(request, Some(paint))
}

fn policy(request: &Request<'_>) -> error::Result<()> {
    guard_policy::check(
        request.harness,
        request.plan,
        request.options,
        std::io::IsTerminal::is_terminal(&std::io::stdin()),
    )
}

fn finish<'a>(
    request: Request<'a>,
    on_line: Option<&mut dyn FnMut(&str)>,
) -> error::Result<Authorized<'a>> {
    if !request.options.dry_run {
        let target = format!("{}:{}", request.plan.capability, request.harness.name);
        crate::gates::preflight_with(request.home, request.options.narrate, on_line)
            .map_err(|msg| {
                error::Failure::safety("gate_blocked", msg, "run `terminal-jarvis gate status`")
            })
            .and_then(|verdict| gate_skip::route(request.options, verdict, &target))?;
    }
    Ok(Authorized {
        plan: request.plan,
        extra: request.extra.to_vec(),
        preview: request.options.dry_run,
    })
}

impl Authorized<'_> {
    pub fn spawn(self) -> std::io::Result<crate::runtime::LiveRunning> {
        if self.preview {
            return Err(std::io::Error::other("a preview cannot spawn an agent"));
        }
        crate::runtime::spawn_live(self.plan, &self.extra)
    }
}

#[cfg(test)]
#[path = "../tests/authorization.rs"]
mod tests;
