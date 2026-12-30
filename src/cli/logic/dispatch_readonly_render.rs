use super::{output, style, table};
use crate::contracts::{Harness, ReadOnlyHost, SunsetState};

pub(super) fn current(active: Option<String>) -> String {
    let name = active.unwrap_or_else(|| "none".into());
    if style::plain() {
        return format!("active harness = {name}\n");
    }
    table::fields("Active Harness", &[("HARNESS", name)])
}

pub(super) fn list(harnesses: &[Harness], today: &str, host: &dyn ReadOnlyHost) -> String {
    if style::plain() {
        return output::list_on(harnesses, today);
    }
    let mut ready = 0usize;
    let rows = harnesses
        .iter()
        .map(|h| {
            let raw = h.retirement_adjective(today).unwrap_or("maintained");
            let ok = h.sunset.is_none()
                && crate::diagnostics::has_executable_support(h)
                && host.command_on_path(&h.binary);
            if ok {
                ready += 1;
            }
            let st = match raw {
                "retiring" => style::warning("retiring"),
                "retired" => style::dim("retired"),
                _ if ok => style::success("ready"),
                other => other.to_string(),
            };
            vec![h.name.clone(), st, h.description.clone()]
        })
        .collect::<Vec<_>>();
    let tbl = table::render(
        "Available Harnesses",
        &["NAME", "STATUS", "DESCRIPTION"],
        &rows,
    );
    let count = |word: &str| {
        harnesses
            .iter()
            .filter(|h| h.retirement_adjective(today) == Some(word))
            .count()
    };
    let base = format!(
        "{} harnesses · {} retired · {} retiring",
        harnesses.len(),
        count("retired"),
        count("retiring")
    );
    let full = format!("{base} · {ready} ready");
    let foot = if full.chars().count() <= table::terminal_width() {
        full
    } else {
        base
    };
    format!("{tbl}\n{foot}\n")
}

pub(super) fn graveyard(harnesses: &[Harness], today: &str, host: &dyn ReadOnlyHost) -> String {
    if !style::plain() {
        return output::graveyard(harnesses);
    }
    harnesses
        .iter()
        .filter_map(|h| {
            h.sunset.as_ref().map(|s| {
                let st = match s.state(today) {
                    SunsetState::Done => "retired",
                    SunsetState::Scheduled => "scheduled",
                };
                let bin = if host.command_on_path(&h.binary) {
                    "still on PATH; uninstall removes it"
                } else {
                    "not installed"
                };
                format!(
                    "{} state={st} retired={} replaced_by={} binary={bin} note={}\n",
                    h.name,
                    s.at,
                    s.successor(),
                    s.note
                )
            })
        })
        .collect()
}
