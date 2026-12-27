//! ShellState: the mutable session state one command can change -- body,
//! history, view breadcrumb, scroll offset, draft, hint -- plus typed-flag overlay.

use crate::cli::args;

/// The mutable session state one command can change.
pub struct LoopState {
    pub body: Vec<String>,
    pub view: super::view::View,
    pub history: Vec<String>,
    pub converse: Option<crate::converse::Live>,
    /// A first-use notice already shown: Enter accepts it, anything else cancels.
    pub pending_converse: Option<crate::converse::Seed>,
    pub offset: usize,
    /// Unsubmitted draft (text, cursor, mode) preserved across overlays and ^T.
    pub draft: super::view::EditorDraft,
    pub hint: String,
    /// Vertical placement of the body zone (Center, Top, or Bottom for streams).
    pub align: crate::tui::screen::Align,
    pub options: args::Options,
    pub debug: bool,
    pub indicator: crate::tui::input::Indicator,
}

impl LoopState {
    pub fn boot(
        harnesses: &[crate::contracts::Harness],
        root: &std::path::Path,
        home: &std::path::Path,
        options: args::Options,
    ) -> Self {
        let mut s = Self {
            converse: None,
            pending_converse: None,
            view: super::view::View::Home,
            offset: 0,
            draft: super::view::EditorDraft::default(),
            history: Vec::new(),
            body: super::viewport::welcome(harnesses, root, home),
            hint: super::status::modeline(home, false, false),
            align: crate::tui::screen::Align::Center,
            options,
            debug: false,
            indicator: crate::tui::input::Indicator {
                active: "none".into(),
                debug: false,
            },
        };
        super::status::refresh_indicator(&mut s.indicator, home, false);
        s
    }
}

/// An empty line accepts a pending first-use notice; any typed command cancels it.
pub fn notice(state: &mut LoopState, input: &str) -> Option<crate::converse::Seed> {
    if !input.is_empty() {
        state.pending_converse = None;
        return None;
    }
    state.pending_converse.take()
}

/// Flags typed on a command line overlay the session's for that command.
pub fn overlay(base: &args::Options, typed: &args::Options) -> args::Options {
    args::Options {
        confirm: typed.confirm.clone().or_else(|| base.confirm.clone()),
        no_input: base.no_input || typed.no_input,
        verbose: base.verbose || typed.verbose,
        dry_run: base.dry_run || typed.dry_run,
        allow_dangerous: base.allow_dangerous || typed.allow_dangerous,
        ..base.clone()
    }
}

#[cfg(test)]
#[path = "../tests/state.rs"]
mod tests;
