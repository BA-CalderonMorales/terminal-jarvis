//! ViewportChrome: frozen top-bar telemetry and composer defaults for one
//! prompt or overlay session, backed by `fleet::readiness` memoization so view
//! transitions never re-scan PATH redundantly.

use super::fleet;
use crate::contracts::Harness;
use crate::tui::home;
use crate::tui::input::Indicator;
use crate::tui::screen::{paint, Align, Draft, Role};
use std::path::Path;

#[derive(Clone)]
pub struct ViewportState {
    pub header: String,
    pub cwd: String,
    pub tagline: String,
    pub active: String,
    pub debug: bool,
    pub prefix: String,
    pub prefix_cells: usize,
}

impl ViewportState {
    pub fn collect(ind: &Indicator, hs: &[Harness], root: &Path, home: &Path) -> Self {
        let active = fleet::active(home);
        let (_, ready) = fleet::readiness(hs, root, home);
        Self::from_ready(ind, hs, active.as_deref(), ready, home)
    }

    pub fn from_ready(
        ind: &Indicator,
        hs: &[Harness],
        active: Option<&str>,
        ready: usize,
        home: &Path,
    ) -> Self {
        Self::from_overview(ind, &home::from_ready(hs, active, ready), home)
    }

    fn from_overview(indicator: &Indicator, o: &home::Overview, state_home: &Path) -> Self {
        let prefix = format!("{} {} ", paint(Role::Accent, "▎"), paint(Role::Accent, "❯"));
        let tagline = format!(
            "{}{}",
            crate::tui::screen::tagline(&o.name, o.ready, o.total, gate(state_home).as_deref()),
            home::retirement_telemetry(o)
        );
        Self {
            header: home::header(o),
            cwd: o.cwd.clone(),
            tagline,
            active: o.name.clone(),
            debug: indicator.debug,
            prefix_cells: crate::tui::screen::visible_width(&prefix) + 1,
            prefix,
        }
    }

    pub fn composer_context(&self) -> String {
        let (dot, role) = if self.active == "none" {
            (paint(Role::Dim, "○"), Role::Dim)
        } else {
            (paint(Role::Ok, "●"), Role::Accent)
        };
        let dbg = if self.debug {
            format!(" {}", paint(Role::Warn, "debug"))
        } else {
            String::new()
        };
        format!("{dot} {}{dbg}", paint(role, &self.active))
    }

    pub fn base_draft(&self, section: &str, hint: &str, body: &[String], align: Align) -> Draft {
        Draft {
            header: self.header.clone(),
            cwd: self.cwd.clone(),
            tagline: self.tagline.clone(),
            section: section.to_string(),
            body: body.to_vec(),
            composer_left: self.composer_context(),
            composer_right: paint(Role::Dim, "INSERT"),
            composer_role: Role::Rule,
            prompt: self.prefix.clone(),
            offset: 0,
            hint: hint.to_string(),
            footer_right: crate::tui::screen::active_theme().to_string(),
            align,
        }
    }
}

fn gate(state_home: &Path) -> Option<String> {
    crate::gates::selected(state_home)
        .ok()
        .flatten()
        .map(|s| s.name)
}
