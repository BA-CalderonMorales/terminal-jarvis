//! View: identifies the active display surface for accurate breadcrumb titles
//! and live `^T` theme refreshes without replaying side-effecting commands,
//! plus `EditorDraft` to preserve text, cursor, and mode across refreshes.

use crate::cli::args;
use crate::contracts::{Capability, Harness};
use std::path::Path;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EditorDraft {
    pub text: String,
    pub cursor: usize,
    pub normal: bool,
}

impl EditorDraft {
    pub fn take(&mut self) -> Self {
        std::mem::take(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum View {
    Home,
    Status,
    Help,
    Show(Option<String>),
    Plan(Option<String>, Capability),
    Other(String),
}

impl View {
    pub fn title(&self) -> &str {
        match self {
            Self::Home => "Command Center",
            Self::Status => "Readiness",
            Self::Help => "Help",
            Self::Show(_) => "Harness",
            Self::Plan(_, _) => "Plan",
            Self::Other(label) => label,
        }
    }

    pub fn from_action(action: &args::Action) -> Option<Self> {
        match action {
            args::Action::Check => Some(Self::Status),
            args::Action::Show(name) => Some(Self::Show(name.clone())),
            args::Action::Plan {
                harness,
                capability,
            } => Some(Self::Plan(harness.clone(), *capability)),
            args::Action::Graveyard => Some(Self::Other("Graveyard".into())),
            args::Action::Gate(_) | args::Action::Security(_) => {
                Some(Self::Other("Security".into()))
            }
            args::Action::Settings(_) => Some(Self::Other("Settings".into())),
            args::Action::Use(_) | args::Action::Current => Some(Self::Other("Active".into())),
            _ => None,
        }
    }

    /// Re-renders pure display views on `^T`; returns `None` for side-effecting
    /// or transient outputs so nothing replays.
    pub fn rerender(
        &self,
        harnesses: &[Harness],
        catalog_root: &Path,
        state_home: &Path,
    ) -> Option<Vec<String>> {
        let inner = crate::tui::screen::size().inner_cols();
        let text = match self {
            Self::Home => {
                return Some(super::viewport::welcome(
                    harnesses,
                    catalog_root,
                    state_home,
                ))
            }
            Self::Status => super::status::render_for(harnesses, catalog_root, state_home, inner),
            Self::Help => super::help::text(inner),
            Self::Show(name) => super::cards::show(name.as_deref(), harnesses, state_home).ok()?,
            Self::Plan(name, cap) => {
                super::cards::plan(name.as_deref(), *cap, harnesses, state_home).ok()?
            }
            Self::Other(_) => return None,
        };
        Some(text.lines().map(String::from).collect())
    }
}
