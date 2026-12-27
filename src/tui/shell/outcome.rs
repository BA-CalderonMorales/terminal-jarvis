//! Outcome: applies one resolved command to the loop state.

use super::view::View;
use super::{status, Next};
use crate::contracts::Harness;
use crate::tui::screen::Align;
use std::path::Path;

pub fn step(
    next: Next,
    sink: Vec<u8>,
    state: &mut super::state::LoopState,
    home: &Path,
    harnesses: &[Harness],
    root: &Path,
) -> bool {
    match next {
        Next::Exit => false,
        Next::Again {
            picker_shown,
            reset,
            view,
        } => {
            state.hint = status::modeline(home, picker_shown, state.debug);
            status::refresh_indicator(&mut state.indicator, home, state.debug);
            absorb(state, sink, reset, view, harnesses, root, home);
            true
        }
        Next::Stream { action, options } => {
            super::stream::apply(&action, &options, state, harnesses, root, home)
        }
        Next::Converse(seed) => {
            state.view = View::Other("Converse".into());
            let width = crate::tui::screen::size().inner_cols();
            match crate::converse::wire::open(seed.clone(), home, width) {
                Ok((live, lines)) if crate::tui::screen::active() => {
                    state.body = lines;
                    state.converse = Some(live);
                    state.offset = super::viewport::pinned(&state.body);
                    state.hint = crate::converse::wire::hint(&state.converse).unwrap_or_default();
                }
                Ok(_) => state.body = vec!["converse runs in the viewport tui only".into()],
                Err(lines) => {
                    state.body = lines;
                    state.offset = super::viewport::pinned(&state.body);
                    state.pending_converse = seed;
                    state.hint = "enter accepts the notice · any other command cancels".into();
                }
            }
            state.align = Align::Bottom;
            true
        }
        Next::Debug(toggle) => {
            state.debug = toggle.unwrap_or(!state.debug);
            state.options.narrate = state.debug;
            state.hint = status::modeline(home, false, state.debug);
            status::refresh_indicator(&mut state.indicator, home, state.debug);
            let line = format!("debug view {}", if state.debug { "on" } else { "off" });
            if crate::tui::screen::active() {
                state.body.push(line);
            } else {
                println!("{line}");
            }
            true
        }
    }
}

pub fn absorb(
    state: &mut super::state::LoopState,
    sink: Vec<u8>,
    reset: bool,
    view: Option<View>,
    harnesses: &[Harness],
    root: &Path,
    home: &Path,
) {
    let text = String::from_utf8_lossy(&sink).to_string();
    let replaced = if reset {
        state.view = View::Home;
        state.body = super::viewport::welcome(harnesses, root, home);
        true
    } else if !text.is_empty() {
        state.view = view.unwrap_or_else(|| View::Other("Output".into()));
        state.body = text.lines().map(String::from).collect();
        true
    } else {
        false
    };
    if replaced {
        state.align = state.view.align();
    }
    state.offset = super::viewport::pinned(&state.body);
    if !crate::tui::screen::active() && !text.is_empty() {
        let nl = if text.ends_with('\n') { "" } else { "\n" };
        print!("{text}{nl}");
    }
}
