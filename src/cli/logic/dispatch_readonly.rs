#[path = "dispatch_readonly_render.rs"]
mod render;

use super::{args::Action, dispatch_support, error, output, style, table};
use crate::contracts::{Harness, ReadOnlyHost};
use std::path::Path;

/// Dispatches pure read-only queries using only `&dyn ReadOnlyHost`.
pub fn try_dispatch(
    action: &Action,
    harnesses: &[Harness],
    home: &Path,
    host: &dyn ReadOnlyHost,
) -> Option<error::Result<(i32, String)>> {
    let today = host.today_utc();
    let result = match action {
        Action::List => Ok((0, render::list(harnesses, &today, host))),
        Action::Graveyard => Ok((0, render::graveyard(harnesses, &today, host))),
        Action::Current => host
            .active_harness(home)
            .map_err(dispatch_support::session_error)
            .map(|name| (0, render::current(name))),
        Action::Show(name) => selected(name.as_deref(), home, host)
            .and_then(|s| dispatch_support::find(harnesses, &s))
            .map(|h| (0, output::show_on(h, &today))),
        Action::Plan {
            harness,
            capability,
        } => selected(harness.as_deref(), home, host)
            .and_then(|s| dispatch_support::find(harnesses, &s))
            .map(|h| (0, output::plan_with_extra_on(h, *capability, &[], &today))),
        Action::Help => Ok((0, output::help().to_string())),
        _ => return None,
    };
    Some(result)
}

fn selected(explicit: Option<&str>, home: &Path, host: &dyn ReadOnlyHost) -> error::Result<String> {
    if let Some(name) = explicit {
        return Ok(name.to_string());
    }
    host.active_harness(home)
        .map_err(dispatch_support::session_error)?
        .ok_or_else(|| {
            error::Failure::state(
                "active_harness_missing",
                "no active harness is selected",
                "run `terminal-jarvis use <harness>` or pass a harness",
            )
        })
}

#[cfg(test)]
#[path = "../tests/readonly_test.rs"]
mod tests;
