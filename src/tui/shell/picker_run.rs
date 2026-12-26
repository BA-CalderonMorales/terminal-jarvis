//! PickerRun: raw-mode event loop for the Fleet Picker overlay, wiring direct
//! switch/run/show/install actions and falling back cleanly in chat mode.

use super::super::viewport_chrome::ViewportState;
use super::{Picker, Step, HINT};
use crate::cli::args;
use crate::contracts::Harness;
use crate::tui::input::{read_key, window_slice, Indicator, Key};
use crate::tui::screen::{frame, paint, parked, size, Role};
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
            super::super::run_action::run(out, action, options, harnesses, catalog_root, state_home)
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
    let (ready, count) = super::super::fleet::readiness(harnesses, catalog_root, state_home);
    let indicator = Indicator {
        active: active.clone().unwrap_or_else(|| "none".into()),
        debug: false,
    };
    let state =
        ViewportState::from_ready(&indicator, harnesses, active.as_deref(), count, state_home);
    let mut picker = Picker::new(harnesses, active, ready, filter);
    loop {
        let size = size();
        let body = picker.window(size.inner_cols(), size.body_rows());
        let ratio = format!("{}/{}", picker.shown().len(), harnesses.len());
        let mut draft = state.base_draft("Fleet Picker", HINT, &body, false);
        let left = format!(
            "{} {}",
            paint(Role::Accent, "FLEET PICKER"),
            paint(Role::Dim, &ratio)
        );
        draft.composer_left = left;
        draft.composer_right = paint(Role::Accent, "FILTER");
        draft.composer_role = Role::Accent;
        let budget = size.inner_cols().saturating_sub(8);
        let (view, cur) = window_slice(&picker.filter, picker.filter.chars().count(), budget);
        draft.prompt = format!("{} {view}", paint(Role::Accent, "filter>"));
        let cells = 9 + cur;
        print!("{}", parked(frame(size, &draft), size, cells));
        std::io::stdout().flush().ok();
        let action = match picker.step(read_key().unwrap_or(Key::Dead)) {
            Step::Select(i) => harnesses.get(i).map(|h| args::Action::Use(h.name.clone())),
            Step::Run(i) => harnesses
                .get(i)
                .map(|h| args::Action::Run(vec![h.name.clone()])),
            Step::Show(i) => harnesses
                .get(i)
                .map(|h| args::Action::Show(Some(h.name.clone()))),
            Step::Install(i) => harnesses
                .get(i)
                .map(|h| args::Action::Install(Some(h.name.clone()))),
            Step::Close => return Picked::Closed,
            Step::Continue => continue,
        };
        return action.map(Picked::Action).unwrap_or(Picked::Closed);
    }
}
