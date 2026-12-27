//! RunnerReport: clean/narrated gate outcome formatting for both headless
//! stderr and TUI streaming rows.

use crate::gates::logic::live::live_width;

pub(super) fn report_outcome(
    gate: &str,
    state: &str,
    narrate: bool,
    heartbeat: bool,
    on_line: Option<&mut dyn FnMut(&str)>,
) {
    if let Some(emit) = on_line {
        let msg = if narrate {
            format!("security gate '{gate}' {state}")
        } else {
            format!("security scan ({gate}): {state}")
        };
        emit(&msg);
    } else if narrate && state == "passed" {
        eprintln!("security gate '{gate}' passed");
    } else if let Some(line) = outcome_line_for(gate, state, narrate, heartbeat) {
        eprintln!("{line}");
    }
}

pub(crate) fn outcome_line_for(gate: &str, state: &str, narrate: bool, hb: bool) -> Option<String> {
    (!narrate).then(|| {
        let prefix = format!("security scan ({gate}) ...");
        let result = format!("security scan ({gate}): {state}");
        let floor = if hb {
            live_width(&prefix)
        } else {
            prefix.len() + 1
        };
        format!(
            "\r{result}{}",
            " ".repeat(floor.saturating_sub(result.len()) + 1)
        )
    })
}
