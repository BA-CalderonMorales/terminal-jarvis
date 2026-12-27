#[path = "runner_report.rs"]
mod report;

#[cfg(test)]
pub(crate) use report::outcome_line_for;

use crate::gates::logic::interrupt::{memo_clear, memo_hit, memo_set};
use crate::gates::logic::loader::load;
use crate::gates::logic::verdict::{verdict_for, Verdict};
use crate::gates::structs::state::selected;
use crate::{context, security};
use std::path::Path;

/// Runs the enabled gate before a guarded action (headless stderr reporting).
pub fn preflight(home: &Path, narrate: bool) -> Result<Verdict, String> {
    preflight_with(home, narrate, None)
}

/// Runs the enabled gate, routing status lines through `on_line` when inside
/// the TUI viewport so raw `eprint!` never bleeds onto the composer row.
pub fn preflight_with(
    home: &Path,
    narrate: bool,
    mut on_line: Option<&mut dyn FnMut(&str)>,
) -> Result<Verdict, String> {
    let Some(selection) = selected(home).map_err(|error| error.to_string())? else {
        return Ok(Verdict::Passed);
    };
    let gates = load(&context::gates_root()).map_err(|error| error.to_string())?;
    let gate = gates
        .iter()
        .find(|gate| gate.name == selection.name)
        .ok_or_else(|| {
            format!(
                "enabled gate '{}' is not in the gate catalog",
                selection.name
            )
        })?;
    let workspace = std::env::current_dir()
        .ok()
        .map(|p| p.display().to_string());
    if workspace
        .as_deref()
        .is_some_and(|ws| memo_hit(&gate.name, ws))
    {
        return Ok(Verdict::Passed);
    }
    if !security::command_on_path(&gate.binary) {
        let warn = format!(
            "optional gate '{}' is enabled but '{}' is not on PATH; {} Run `terminal-jarvis gate disable` to stop the warning, or install the scanner to start scanning.",
            gate.name, gate.binary, gate.install_hint
        );
        if let Some(emit) = on_line.as_deref_mut() {
            emit(&format!("WARN  {warn}"));
        } else {
            eprintln!("warning: {warn}");
        }
        return Ok(Verdict::Passed);
    }
    if let Some(emit) = on_line.as_deref_mut() {
        if narrate {
            emit(&format!("running security gate '{}' ...", gate.name));
        }
    } else if narrate {
        eprintln!("running security gate '{}' ...", gate.name);
    } else {
        eprint!("security scan ({}) ...", gate.name);
    }
    let scan = super::stream::run(gate, narrate && on_line.is_none())?;
    if scan.code == 0 {
        if let Some(ws) = &workspace {
            memo_set(&gate.name, ws);
        }
        report::report_outcome(&gate.name, "passed", narrate, scan.heartbeat, on_line);
        return Ok(Verdict::Passed);
    }
    memo_clear();
    let verdict = verdict_for(&gate.name, scan.code, &scan.output);
    let state = match &verdict {
        Verdict::Interrupted { .. } => "interrupted",
        Verdict::Blocked(_) => "blocked",
        Verdict::Passed => unreachable!("handled above"),
    };
    report::report_outcome(&gate.name, state, narrate, scan.heartbeat, on_line);
    Ok(verdict)
}

#[cfg(test)]
#[path = "../tests/runner.rs"]
mod gates_runner_tests;
