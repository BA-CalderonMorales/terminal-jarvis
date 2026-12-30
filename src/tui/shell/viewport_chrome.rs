//! ViewportChrome: frozen top-bar telemetry and composer defaults for one
//! prompt or overlay session, backed by `fleet::readiness` memoization.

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
        _home: &Path,
    ) -> Self {
        Self::from_overview(ind, &home::from_ready(hs, active, ready), hs.len())
    }

    fn from_overview(indicator: &Indicator, o: &home::Overview, harness_count: usize) -> Self {
        let label = match o.name.as_str() {
            "none" => "tj",
            other => other,
        };
        let prefix = format!("{} {} ", paint(Role::Accent, label), paint(Role::Dim, "❯"));
        let theme = format!("theme:{}", crate::tui::screen::active_theme());
        Self {
            header: home::header(o),
            cwd: o.cwd.clone(),
            tagline: paint(Role::Dim, &theme),
            active: o.name.clone(),
            harness_count,
            debug: indicator.debug,
            prefix_cells: crate::tui::screen::visible_width(&prefix) + 1,
            prefix,
        }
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
        let count = format!("{} {noun}", self.harness_count);
        Draft {
            header: self.header.clone(),
            cwd: self.cwd.clone(),
            tagline: self.tagline.clone(),
            section: section.to_string(),
            body: body.to_vec(),
            composer_left: self.composer_context(),
            composer_right: paint(Role::Dim, &count),
            composer_role: Role::Accent,
            prompt: self.prefix.clone(),
            offset: 0,
            hint: hint.to_string(),
            footer_right: format!("active:{}", self.active),
            align,
        }
    }
}
