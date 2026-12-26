//! ViewportChrome: frozen top-bar telemetry and composer defaults for one
//! prompt or overlay session, collected once so keystrokes never re-scan PATH.

use crate::contracts::Harness;
use crate::tui::home;
use crate::tui::input::Indicator;
use crate::tui::screen::{paint, Draft, Role};
use std::path::Path;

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
    pub fn collect(
        indicator: &Indicator,
        harnesses: &[Harness],
        catalog_root: &Path,
        state_home: &Path,
    ) -> Self {
        let o = home::collect(harnesses, catalog_root, state_home);
        Self::from_overview(indicator, &o, state_home)
    }

    pub fn from_ready(
        indicator: &Indicator,
        harnesses: &[Harness],
        active: Option<&str>,
        ready: usize,
        state_home: &Path,
    ) -> Self {
        let o = home::from_ready(harnesses, active, ready);
        Self::from_overview(indicator, &o, state_home)
    }

    fn from_overview(indicator: &Indicator, o: &home::Overview, state_home: &Path) -> Self {
        let prefix = format!("{} ", paint(Role::Accent, "❯"));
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

    pub fn base_draft(&self, section: &str, hint: &str, body: &[String], bottom: bool) -> Draft {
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
            bottom,
        }
    }
}

fn gate(state_home: &Path) -> Option<String> {
    crate::gates::selected(state_home)
        .ok()
        .flatten()
        .map(|selection| selection.name)
}
