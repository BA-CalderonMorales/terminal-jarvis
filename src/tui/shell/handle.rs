//! Handle: executes a resolved line, routing overlays, streaming, and cards.

use super::{picker, Next, Resolved};
use crate::cli::{args, style};
use crate::contracts::Harness;
use std::io::Write;
use std::path::Path;

pub fn handle(
    out: &mut dyn Write,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    options: &args::Options,
    input: &str,
) -> Next {
    match super::resolve(input, harnesses) {
        Resolved::Empty => again(false, false),
        Resolved::Exit => Next::Exit,
        Resolved::Help => {
            let w = crate::tui::screen::size().inner_cols();
            let _ = write!(out, "{}", super::help::text(w));
            again(false, false)
        }
        Resolved::List(f) => {
            match picker::choose(harnesses, catalog_root, state_home, f.as_deref()) {
                picker::Picked::Action(a) => {
                    route(out, a, options, harnesses, catalog_root, state_home)
                }
                picker::Picked::Closed => again(false, false),
                picker::Picked::Unavailable => {
                    let s = picker::listing(
                        out,
                        options,
                        harnesses,
                        catalog_root,
                        state_home,
                        f.as_deref(),
                    );
                    again(s, false)
                }
            }
        }
        Resolved::Home => {
            let _ = write!(out, "{}", crate::tui::term::clear_screen());
            crate::tui::home::render(out, harnesses, catalog_root, state_home);
            again(false, true)
        }
        Resolved::Run(action, typed) => {
            let merged = super::state::overlay(options, &typed);
            route(out, action, &merged, harnesses, catalog_root, state_home)
        }
        Resolved::Theme(choice) => {
            let _ = write!(out, "{}", super::reply::theme(choice.as_deref()));
            again(false, false)
        }
        Resolved::Converse(seed) => Next::Converse(seed),
        Resolved::Debug(toggle) => Next::Debug(toggle),
        Resolved::Error(msg) => {
            let _ = writeln!(out, "{}", style::error(&msg));
            again(false, false)
        }
    }
}

fn route(
    out: &mut dyn Write,
    action: args::Action,
    options: &args::Options,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
) -> Next {
    let Some(action) = stream_gate::normalized(action, state_home) else {
        let msg = "no active harness is selected; use list, then pick one";
        let _ = writeln!(out, "{}", style::error(msg));
        return again(false, false);
    };
    if crate::tui::screen::active() && stream_gate::eligible(&action, harnesses, state_home) {
        let options = options.clone();
        return Next::Stream { action, options };
    }
    let s = super::run_action::run(out, action, options, harnesses, catalog_root, state_home);
    again(s, false)
}

fn again(picker_shown: bool, reset: bool) -> Next {
    Next::Again {
        picker_shown,
        reset,
    }
}

#[path = "stream_gate.rs"]
mod stream_gate;

#[cfg(test)]
#[path = "../tests/handle.rs"]
mod tests;
