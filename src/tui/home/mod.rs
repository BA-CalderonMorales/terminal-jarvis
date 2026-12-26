//! Home dashboard: the welcome shown when the tui starts. Deliberately small
//! -- banner, active harness, readiness, working directory, one hint line.
//! The tool list is not part of the welcome; `list` renders it and a bare
//! number selects, so first-run users see something they can admire.

#[path = "logic/overview.rs"]
mod overview;

#[path = "logic/overview_banner.rs"]
mod overview_banner;

#[path = "cwd.rs"]
mod cwd;

pub use cwd::cwd_label;
pub use overview::{collect, from_ready, plain, Overview};
pub use overview_banner::{header, retirement_telemetry, styled};

use crate::contracts::Harness;
use std::io::Write;
use std::path::Path;

/// Chat-mode banner: title left, status right when the width allows.
pub fn render(out: &mut dyn Write, harnesses: &[Harness], catalog_root: &Path, state_home: &Path) {
    let o = collect(harnesses, catalog_root, state_home);
    let status = styled(&o);
    let retired = {
        let total = o.retired + o.retiring;
        if total == 0 {
            String::new()
        } else {
            let kind = match (o.retired > 0, o.retiring > 0) {
                (true, true) => "retired or retiring",
                (true, false) => "retired",
                (false, true) => "retiring",
                (false, false) => unreachable!(),
            };
            let noun = if total == 1 { "harness" } else { "harnesses" };
            format!("type graveyard · {total} {kind} {noun}")
        }
    };
    let title = "Terminal Jarvis";
    let subtitle =
        "Command center for orchestrating context switching between coding-agent harnesses";
    let width = crate::tui::term::columns();
    if title.chars().count() + 3 + plain(&o).chars().count() > width {
        let _ = writeln!(
            out,
            "{}\n{}\n{}\n",
            crate::tui::screen::accent(title),
            crate::tui::screen::dim(subtitle),
            status
        );
        if !retired.is_empty() {
            let _ = writeln!(out, "{}", crate::tui::screen::dim(&retired));
        }
    } else {
        let gap = " ".repeat(width - title.chars().count() - plain(&o).chars().count());
        let _ = writeln!(
            out,
            "{}{}{}\n{}\n",
            crate::tui::screen::accent(title),
            gap,
            status,
            crate::tui::screen::dim(subtitle)
        );
        if !retired.is_empty() {
            let _ = writeln!(out, "{}", crate::tui::screen::dim(&retired));
        }
    }
}
