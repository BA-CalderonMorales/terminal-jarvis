//! PickerRun: the overlay's paint/read loop, the printed fallback for chat
//! mode, and the one entry point both `list` routes share.

use super::super::viewport_chrome::ViewportState;
use super::{Picker, Step, HINT};
use crate::cli::args;
use crate::contracts::Harness;
use crate::tui::input::{read_key, Indicator, Key};
use crate::tui::screen::{frame, parked, size, visible_width};
use std::io::Write;
use std::path::Path;

pub fn filter(rest: &str) -> Option<String> {
    let text = rest.trim_start_matches("list").trim();
    (!text.is_empty()).then(|| text.to_string())
}

pub fn listing(
    out: &mut dyn Write,
    options: &args::Options,
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    filter: Option<&str>,
) -> bool {
    match choose(harnesses, catalog_root, state_home, filter) {
        Picked::Action(action) => {
            super::super::dispatch::run(out, action, options, harnesses, catalog_root, state_home);
            false
        }
        Picked::Closed => false,
        Picked::Unavailable => {
            super::text::show(out, harnesses, catalog_root, state_home, filter);
            true
        }
    }
}

pub enum Picked {
    Action(args::Action),
    Closed,
    Unavailable,
}

pub fn choose(
    harnesses: &[Harness],
    catalog_root: &Path,
    state_home: &Path,
    filter: Option<&str>,
) -> Picked {
    if !crate::tui::screen::active() {
        return Picked::Unavailable;
    }
    let Some(_raw) = crate::tui::term::enable_raw() else {
        return Picked::Unavailable;
    };
    let active = super::super::fleet::active(state_home);
    let (ready, ready_count) = super::super::fleet::readiness(harnesses, catalog_root, state_home);
    let indicator = Indicator {
        active: active.clone().unwrap_or_else(|| "none".to_string()),
        debug: false,
    };
    let state = ViewportState::from_ready(
        &indicator,
        harnesses,
        active.as_deref(),
        ready_count,
        state_home,
    );
    let mut picker = Picker::new(harnesses, active, ready, filter);
    loop {
        let size = size();
        let rows = super::empty::painted(&picker, size.inner_cols());
        let hint = if picker.filter.is_empty() {
            HINT.to_string()
        } else {
            format!("{}/{} · {HINT}", picker.shown().len(), harnesses.len())
        };
        let mut draft = state.base_draft(&hint, &rows, false);
        draft.offset = picker.offset(size.body_rows());
        draft.prompt = format!("filter> {}", picker.filter);
        let cells = visible_width(&draft.prompt) + 1;
        print!("{}", parked(frame(size, &draft), size, cells));
        std::io::stdout().flush().ok();
        match picker.step(read_key().unwrap_or(Key::Dead)) {
            Step::Select(index) => {
                return harnesses
                    .get(index)
                    .map(|h| Picked::Action(args::Action::Use(h.name.clone())))
                    .unwrap_or(Picked::Closed);
            }
            Step::Close => return Picked::Closed,
            Step::Continue => {}
        }
    }
}
