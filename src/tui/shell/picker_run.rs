//! PickerRun: raw-mode event loop for the Fleet Picker overlay with tactile
//! accent rail, live `^T` theme cycling, and direct switch/run/show/install.

use super::super::viewport_chrome::ViewportState;
use super::{Picker, Step, HINT};
use crate::cli::args;
use crate::contracts::Harness;
use crate::tui::input::{read_key, window_slice, Indicator, Key};
use crate::tui::screen::{emit, frame, paint, parked, size, Align, Role};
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
    root: &Path,
    home: &Path,
    filter: Option<&str>,
) -> bool {
    match choose(harnesses, root, home, filter) {
        Picked::Action(a) => super::super::run_action::run(out, a, options, harnesses, root, home),
        Picked::Closed => false,
        Picked::Unavailable => {
            super::text::show(out, harnesses, root, home, filter);
            true
        }
    }
}

pub enum Picked {
    Action(args::Action),
    Closed,
    Unavailable,
}

pub fn choose(hs: &[Harness], root: &Path, home: &Path, filter: Option<&str>) -> Picked {
    if !crate::tui::screen::active() {
        return Picked::Unavailable;
    }
    let Some(_raw) = crate::tui::term::enable_raw() else {
        return Picked::Unavailable;
    };
    let active = super::super::fleet::active(home);
    let (ready, count) = super::super::fleet::readiness(hs, root, home);
    let ind = Indicator {
        active: active.clone().unwrap_or_else(|| "none".into()),
        debug: false,
    };
    let mut state = ViewportState::from_ready(&ind, hs, active.as_deref(), count, home);
    let mut picker = Picker::new(hs, active.clone(), ready, filter);
    loop {
        let sz = size();
        let body = picker.window(sz.inner_cols(), sz.body_rows());
        let ratio = format!("{}/{}", picker.shown().len(), hs.len());
        let mut draft = state.base_draft("Fleet Picker", HINT, &body, Align::Center);
        draft.composer_left = format!(
            "{} {}",
            paint(Role::Accent, "FLEET PICKER"),
            paint(Role::Dim, &ratio)
        );
        draft.composer_right = paint(Role::Accent, "FILTER");
        draft.composer_role = Role::Accent;
        let (view, cur) = window_slice(
            &picker.filter,
            picker.filter.chars().count(),
            sz.inner_cols().saturating_sub(10),
        );
        draft.prompt = format!(
            "{} {} {view}",
            paint(Role::Accent, "▎"),
            paint(Role::Accent, "filter>")
        );
        emit(&parked(frame(sz, &draft), sz, 11 + cur));
        let action = match picker.step(read_key().unwrap_or(Key::Dead)) {
            Step::Select(i) => hs.get(i).map(|h| args::Action::Use(h.name.clone())),
            Step::Run(i) => hs.get(i).map(|h| args::Action::Run(vec![h.name.clone()])),
            Step::Show(i) => hs.get(i).map(|h| args::Action::Show(Some(h.name.clone()))),
            Step::Install(i) => hs
                .get(i)
                .map(|h| args::Action::Install(Some(h.name.clone()))),
            Step::CycleTheme => {
                crate::tui::screen::cycle_theme();
                state = ViewportState::from_ready(&ind, hs, active.as_deref(), count, home);
                continue;
            }
            Step::Close => return Picked::Closed,
            Step::Continue => continue,
        };
        return action.map(Picked::Action).unwrap_or(Picked::Closed);
    }
}
