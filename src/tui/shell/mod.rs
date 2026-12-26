//! Shell: the read-prompt loop -- frame repaints per command, chat fallback.
use crate::{cli::args, contracts::Harness};
use std::path::Path;
mod canonical;
mod cards;
mod cards_extra;
mod cmd_palette;
mod cmd_palette_items;
mod cmd_palette_run;
mod cmd_palette_view;
mod command;
mod complete;
mod converse;
mod converse_live;
mod converse_turn;
mod dispatch;
mod fleet;
mod handle;
pub(crate) mod help;
mod help_table;
mod home_grid;
mod home_hero;
mod home_view;
mod intro_run;
mod live_nav;
mod outcome;
mod parse;
pub(crate) mod picker;
mod reply;
mod run_action;
mod session;
mod state;
mod status;
mod stream;
mod stream_finish;
mod stream_plan;
mod stream_rows;
mod verdict;
mod view;
mod viewport;
mod viewport_chrome;
mod viewport_nav;
mod viewport_page;
mod viewport_paint;
mod viewport_raw;
pub use handle::handle;
pub use parse::{resolve, Next, Resolved};

pub fn run(harnesses: &[Harness], root: &Path, home: &Path, options: args::Options) {
    let viewport = super::screen::boot();
    let in_viewport = viewport.is_some();
    if !in_viewport {
        viewport::chat_banner(harnesses, root, home);
    }
    super::sigint::guarded(move || {
        let _raw = in_viewport.then(crate::tui::term::enable_raw).flatten();
        let mut state = state::LoopState::boot(harnesses, root, home, options);
        if in_viewport {
            intro_run::play(&state.indicator, &state.hint, harnesses, root, home);
        }
        loop {
            let framed = crate::tui::screen::active();
            crate::tui::screen::ensure_usable();
            status::announce(framed);
            if let Some(lines) = converse::tick(&mut state, harnesses, root, home) {
                state.body.extend(lines);
                state.offset = viewport::pinned(&state.body);
                continue;
            }
            let input = if in_viewport && crate::tui::screen::active() {
                viewport::prompt(&mut state, harnesses, root, home)
            } else {
                super::input::read_line(&state.indicator, &state.hint)
            };
            let Some(input) = input else { break };
            if state.history.last() != Some(&input) {
                state.history.push(input.clone());
            }
            if !command::run(&input, &mut state, harnesses, root, home) {
                break;
            }
        }
    });
    drop(viewport);
    if !in_viewport {
        println!();
    }
}
