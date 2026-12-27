//! Handle: executes a resolved line, routing overlays, streaming, and cards.

use super::{picker, view::View, Next, Resolved};
use crate::cli::{args, style};
use crate::contracts::Harness;
use std::io::Write;
use std::path::Path;

pub fn handle(
    out: &mut dyn Write,
    harnesses: &[Harness],
    root: &Path,
    home: &Path,
    options: &args::Options,
    input: &str,
) -> Next {
    match super::resolve(input, harnesses) {
        Resolved::Empty => again(false, false, None),
        Resolved::Exit => Next::Exit,
        Resolved::Help => {
            let w = crate::tui::screen::size().inner_cols();
            let _ = write!(out, "{}", super::help::text(w));
            again(false, false, Some(View::Help))
        }
        Resolved::List(f) => match picker::choose(harnesses, root, home, f.as_deref()) {
            picker::Picked::Action(a) => route(out, a, options, harnesses, root, home),
            picker::Picked::Closed => again(false, false, None),
            picker::Picked::Unavailable => {
                let s = picker::listing(out, options, harnesses, root, home, f.as_deref());
                again(s, false, Some(View::Other("Fleet".into())))
            }
        },
        Resolved::Home => {
            let _ = write!(out, "{}", crate::tui::term::clear_screen());
            crate::tui::home::render(out, harnesses, root, home);
            again(false, true, Some(View::Home))
        }
        Resolved::Run(action, typed) => {
            let merged = super::state::overlay(options, &typed);
            route(out, action, &merged, harnesses, root, home)
        }
        Resolved::Theme(choice) => {
            let msg = super::reply::theme(choice.as_deref());
            if crate::tui::screen::active() {
                let w = crate::tui::screen::size().inner_cols();
                let _ = write!(out, "{}", super::cards_extra::theme_card(&msg, w));
                again(false, false, Some(View::Theme))
            } else {
                let _ = write!(out, "{msg}");
                again(false, false, Some(View::Other("Theme".into())))
            }
        }
        Resolved::Converse(seed) => Next::Converse(seed),
        Resolved::Debug(toggle) => Next::Debug(toggle),
        Resolved::Error(msg) => {
            let _ = writeln!(out, "{}", style::error(&msg));
            again(false, false, Some(View::Other("Error".into())))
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
        return again(false, false, Some(View::Other("Error".into())));
    };
    if crate::tui::screen::active() && stream_gate::eligible(&action, harnesses, state_home) {
        return Next::Stream {
            action,
            options: options.clone(),
        };
    }
    let view = View::from_action(&action);
    let s = super::run_action::run(out, action, options, harnesses, catalog_root, state_home);
    again(s, false, view)
}

fn again(picker_shown: bool, reset: bool, view: Option<View>) -> Next {
    Next::Again {
        picker_shown,
        reset,
        view,
    }
}
#[path = "stream_gate.rs"]
mod stream_gate;
#[cfg(test)]
#[path = "../tests/handle.rs"]
mod tests;
