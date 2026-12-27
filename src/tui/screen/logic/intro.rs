//! Intro: pure, deterministic frame generator for Terminal Jarvis's ~336ms
//! center-out crystallize + prism bloom + 4-stop wordmark shimmer animation.

#[path = "intro_body.rs"]
mod body;

use super::{
    paint::{frame, Align, Draft},
    roles::Role,
    structs::Size,
    theme::paint,
};

pub const FRAMES: usize = 14;
pub const FRAME_MS: u64 = 24;

pub struct IntroInput<'a> {
    pub header: &'a str,
    pub cwd: &'a str,
    pub tagline: &'a str,
    pub composer_left: &'a str,
    pub helm_pill: &'a str,
    pub helm_detail: &'a str,
    pub ready: usize,
    pub maintained: usize,
    pub gate: Option<&'a str>,
    pub fleet_rows: &'a [String],
    pub action_rows: &'a [String],
    pub hint: &'a str,
}

/// True only in interactive ANSI viewports without automation/reduced-motion flags.
pub fn should_play(size: Size) -> bool {
    size.cols >= 44
        && size.rows >= 14
        && crate::tui::term::ansi_enabled()
        && !crate::cli::style::plain()
        && ["CI", "TJ_DEBUG_SIZE", "TJ_NO_ANIM", "REDUCED_MOTION"]
            .iter()
            .all(|var| std::env::var_os(var).is_none())
}

pub(super) fn ease_out(step: usize, total: usize) -> f32 {
    let t = (step.min(total) as f32) / (total.max(1) as f32);
    1.0 - (1.0 - t).powi(3)
}

pub fn render_frame(step: usize, size: Size, inp: &IntroInput<'_>) -> String {
    let settled = step + 1 >= FRAMES;
    let at = |min, s: &str| if step >= min { s.into() } else { String::new() };
    let prompt = if settled {
        format!("{} {} ", paint(Role::Accent, "▎"), paint(Role::Accent, "❯"))
    } else {
        String::new()
    };
    let draft = Draft {
        header: at(2, inp.header),
        cwd: at(3, inp.cwd),
        tagline: at(3, inp.tagline),
        section: at(6, "Command Center"),
        body: body::compose(step, size, inp),
        composer_left: at(7, inp.composer_left),
        composer_right: if settled {
            paint(Role::Dim, "INSERT")
        } else {
            String::new()
        },
        composer_role: Role::Rule,
        prompt,
        offset: 0,
        hint: at(11, inp.hint),
        footer_right: at(11, super::theme::active_theme()),
        align: Align::Center,
    };
    body::expand_rules(frame(size, &draft), step, size)
}

#[cfg(test)]
#[path = "../../tests/screen_intro.rs"]
mod tests;
