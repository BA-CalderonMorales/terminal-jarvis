//! ViewportChrome: frozen top-bar telemetry and composer defaults for one
//! prompt or overlay session, backed by `fleet::readiness` memoization.

#[path = "logic/viewport_prefix.rs"]
mod viewport_prefix;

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
    pub harness_count: usize,
    pub debug: bool,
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
        Self::from_overview(ind, &home::from_ready(hs, active, ready), hs.len(), home)
    }

    fn from_overview(ind: &Indicator, o: &home::Overview, count: usize, state_home: &Path) -> Self {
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
            harness_count: count,
            debug: ind.debug,
        }
    }

    pub fn prompt_prefix(&self, inner: usize, normal: bool) -> (String, usize) {
        viewport_prefix::prompt_prefix(&self.active, inner, normal)
    }

    pub fn composer_context(&self) -> String {
        let mode = paint(Role::Accent, "INSERT");
        if self.debug {
            format!("{mode} {}", paint(Role::Warn, "debug"))
        } else {
            mode
        }
    }

    pub fn base_draft(&self, section: &str, hint: &str, body: &[String], align: Align) -> Draft {
        let noun = match self.harness_count {
            1 => "harness",
            _ => "harnesses",
        };
        Draft {
            header: self.header.clone(),
            cwd: self.cwd.clone(),
            tagline: self.tagline.clone(),
            section: section.to_string(),
            body: body.to_vec(),
            composer_left: self.composer_context(),
            composer_right: paint(Role::Dim, &format!("{} {noun}", self.harness_count)),
            composer_role: Role::Accent,
            prompt: self.prompt_prefix(80, false).0,
            offset: 0,
            hint: hint.to_string(),
            footer_right: format!("theme:{}", crate::tui::screen::active_theme()),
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
