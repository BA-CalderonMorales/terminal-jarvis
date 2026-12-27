//! View: active display surface identity for breadcrumbs, vertical alignment,
//! and live `^T` theme refreshes without replaying side effects, plus `EditorDraft`.

use crate::cli::args::Action;
use crate::contracts::{Capability, Harness};
use crate::tui::screen::Align;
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
    Graveyard,
    Theme,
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
            Self::Graveyard => "Graveyard",
            Self::Theme => "Theme",
            Self::Other(label) => label,
        }
    }

    pub fn align(&self) -> Align {
        if matches!(self, Self::Help) {
            Align::Top
        } else {
            Align::Center
        }
    }

    pub fn from_action(action: &Action) -> Option<Self> {
        match action {
            Action::Check => Some(Self::Status),
            Action::Show(name) => Some(Self::Show(name.clone())),
            Action::Plan {
                harness,
                capability,
            } => Some(Self::Plan(harness.clone(), *capability)),
            Action::Graveyard => Some(Self::Graveyard),
            Action::Gate(_) | Action::Security(_) => Some(Self::Other("Security".into())),
            Action::Settings(_) => Some(Self::Other("Settings".into())),
            Action::Use(_) => Some(Self::Other("Command Center".into())),
            Action::Current => Some(Self::Other("Active".into())),
            _ => None,
        }
    }

    /// Re-renders pure display views on `^T`; returns `None` for side-effecting outputs.
    pub fn rerender(&self, harnesses: &[Harness], root: &Path, home: &Path) -> Option<Vec<String>> {
        let inner = crate::tui::screen::size().inner_cols();
        let text = match self {
            Self::Home => return Some(super::viewport::welcome(harnesses, root, home)),
            Self::Status => super::status::render_for(harnesses, root, home, inner),
            Self::Help => super::help::text(inner),
            Self::Show(name) => super::cards::show(name.as_deref(), harnesses, home).ok()?,
            Self::Plan(name, cap) => {
                super::cards::plan(name.as_deref(), *cap, harnesses, home).ok()?
            }
            Self::Graveyard => super::cards_extra::graveyard(harnesses, inner),
            Self::Theme => super::cards_extra::theme_card("theme updated", inner),
            Self::Other(_) => return None,
        };
        Some(text.lines().map(String::from).collect())
    }
}
