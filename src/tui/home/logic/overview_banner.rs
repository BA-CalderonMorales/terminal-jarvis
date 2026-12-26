//! The dashboard's one-line verdict: active harness, working directory,
//! readiness, and -- only when the catalog has any -- how many tools are
//! retired. Split from the overview data so each file stays one idea.

use super::overview::Overview;

/// Only a catalog that has retirements pays for the extra clause, so a
/// maintained-only fleet keeps the header it always had. A scheduled
/// retirement is its own word: the tool still runs today.
pub fn retirement(o: &Overview) -> String {
    let mut tail = String::new();
    for (count, word) in [(o.retired, "retired"), (o.retiring, "retiring")] {
        if count > 0 {
            tail.push_str(&format!(" · {count} {word}"));
        }
    }
    tail
}

/// The viewport header: one merged line, priority-ordered so a narrow
/// terminal loses the working directory before the readiness verdict. Every
/// clause names a role, so the header follows the theme like the body does.
pub fn header(o: &Overview) -> String {
    use crate::tui::screen::{paint, Role};
    let ready_role = if o.ready == o.total {
        Role::Ok
    } else {
        Role::Warn
    };
    format!(
        "{} · {} {} · {} {}{}",
        paint(Role::Title, "Terminal Jarvis"),
        paint(Role::Dim, "ACTIVE"),
        paint(Role::Accent, &o.name),
        paint(Role::Dim, "READY"),
        paint(ready_role, &format!("{}/{} ready", o.ready, o.total)),
        retirement_banner(o, |l| paint(Role::Dim, l), |v| paint(Role::Warn, v))
    )
}

/// Omits zero counts so a scheduled retirement never renders as `RETIRED 0`.
fn retirement_banner(
    o: &Overview,
    dim: impl Fn(&str) -> String,
    warn: impl Fn(&str) -> String,
) -> String {
    match (o.retired, o.retiring) {
        (0, 0) => String::new(),
        (retired, 0) => format!(" · {} {}", dim("RETIRED"), warn(&retired.to_string())),
        (0, retiring) => format!(" · {} {}", dim("RETIRING"), warn(&retiring.to_string())),
        (retired, retiring) => format!(
            " · {} {}",
            dim("RETIRED"),
            warn(&format!("{retired} · {retiring} retiring"))
        ),
    }
}

fn verdict(o: &Overview) -> String {
    use crate::cli::style;
    if o.ready == o.total {
        format!("{}/{} ready", o.ready, o.total)
    } else {
        style::warning(&format!("{}/{} ready", o.ready, o.total))
    }
}

/// The same line, styled for a terminal that honors ANSI.
pub fn styled(o: &Overview) -> String {
    use crate::cli::style;
    format!(
        "{} {} · {} {} · {} {}{}",
        style::label("ACTIVE"),
        style::heading(&o.name),
        style::label("CWD"),
        o.cwd,
        style::label("READY"),
        verdict(o),
        retirement_banner(o, style::label, style::warning)
    )
}

#[cfg(test)]
#[test]
fn retiring_only_banner_never_prints_retired_zero() {
    let o = Overview {
        name: "none".into(),
        cwd: "~".into(),
        ready: 1,
        total: 2,
        retired: 0,
        retiring: 1,
    };
    let line = header(&o);
    assert!(line.contains("RETIRING"), "{line}");
    assert!(!line.contains("RETIRED 0"), "{line}");
}
