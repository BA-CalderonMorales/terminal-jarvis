//! OverviewBanner: top-bar identity and retirement suffix shared between
//! the viewport top bar and the chat-mode banner.

use super::overview::Overview;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn retirement(o: &Overview) -> String {
    [(o.retired, "retired"), (o.retiring, "retiring")]
        .into_iter()
        .filter(|(c, _)| *c > 0)
        .map(|(c, w)| format!(" · {c} {w}"))
        .collect()
}

pub fn header(_o: &Overview) -> String {
    use crate::tui::screen::{paint, Role};
    let d = paint(Role::Accent, "◆");
    let t = paint(Role::Title, "Terminal Jarvis");
    let v = paint(Role::Dim, VERSION);
    format!("{d} {t} {v}")
}

pub fn retirement_telemetry(o: &Overview) -> String {
    use crate::tui::screen::{paint, Role};
    match (o.retired, o.retiring) {
        (0, 0) => String::new(),
        (r, 0) => format!(" · {}", paint(Role::Dim, &format!("{r} retired"))),
        (0, t) => format!(" · {}", paint(Role::Warn, &format!("{t} retiring"))),
        (r, t) => format!(
            " · {}",
            paint(Role::Warn, &format!("{t} retiring · {r} retired"))
        ),
    }
}

fn retirement_banner(o: &Overview, dim: fn(&str) -> String, warn: fn(&str) -> String) -> String {
    match (o.retired, o.retiring) {
        (0, 0) => String::new(),
        (r, 0) => format!(" · {} {}", dim("RETIRED"), warn(&r.to_string())),
        (0, t) => format!(" · {} {}", dim("RETIRING"), warn(&t.to_string())),
        (r, t) => format!(
            " · {} {}",
            dim("RETIRED"),
            warn(&format!("{r} · {t} retiring"))
        ),
    }
}

pub fn styled(o: &Overview) -> String {
    use crate::cli::style::{heading, label, warning};
    let ready = format!("{}/{} ready", o.ready, o.total);
    let verdict = if o.ready == o.total {
        ready
    } else {
        warning(&ready)
    };
    let ret = retirement_banner(o, label, warning);
    format!(
        "{} {} · {} {} · {} {verdict}{ret}",
        label("ACTIVE"),
        heading(&o.name),
        label("CWD"),
        o.cwd,
        label("READY")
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
    let line = retirement_telemetry(&o);
    assert!(
        line.contains("retiring") && !line.contains("0 retired"),
        "{line}"
    );
}
