//! Palettes: curated 256-color terminal themes mapping every [`Role`] to one
//! SGR sequence. Low-contrast rules pair with high-contrast labels and a solid
//! selection bar, keeping the interface calm and std-only.

use super::roles::{Role, COUNT};

#[derive(Clone, Copy)]
pub struct Palette {
    codes: [&'static str; COUNT],
}

impl Palette {
    pub fn code(&self, role: Role) -> &'static str {
        self.codes[role as usize]
    }
}

/// Role order: title, accent, accent2, label, value, dim, ok, warn, err, rule, selected, badge.
#[rustfmt::skip]
const THEMES: [(&str, [&str; COUNT]); 6] = [
    ("default", [
        "1;38;5;81", "1;38;5;81", "1;38;5;141", "1;97", "", "2",
        "38;5;114", "38;5;221", "1;38;5;203", "38;5;239", "48;5;236;1;97", "48;5;236;38;5;252",
    ]),
    ("midnight", [
        "1;38;5;111", "1;38;5;111", "1;38;5;80", "1;97", "", "2",
        "38;5;114", "38;5;221", "1;38;5;203", "38;5;238", "48;5;236;1;97", "48;5;236;38;5;153",
    ]),
    ("ember", [
        "1;38;5;209", "1;38;5;209", "1;38;5;221", "1;97", "", "2",
        "38;5;114", "38;5;221", "1;38;5;196", "38;5;239", "48;5;236;1;97", "48;5;236;38;5;216",
    ]),
    ("moss", [
        "1;38;5;114", "1;38;5;114", "1;38;5;80", "1;97", "", "2",
        "38;5;114", "38;5;221", "1;38;5;203", "38;5;239", "48;5;236;1;97", "48;5;236;38;5;151",
    ]),
    ("solarized", [
        "1;38;5;33", "1;38;5;33", "1;38;5;136", "1;97", "", "2",
        "38;5;64", "38;5;136", "1;38;5;160", "38;5;240", "48;5;236;1;97", "48;5;236;38;5;250",
    ]),
    ("mono", [
        "1", "1", "1", "1", "", "2",
        "1", "1", "1", "2", "7;1", "7",
    ]),
];

pub const DEFAULT_PALETTE: Palette = Palette { codes: THEMES[0].1 };
const DEFAULT_NAME: &str = "default";

pub fn theme_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = THEMES.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    if let Some(pos) = names.iter().position(|name| *name == DEFAULT_NAME) {
        names.swap(0, pos);
    }
    names
}

pub fn lookup_theme(name: &str) -> Option<(&'static str, Palette)> {
    let norm = normalize(name);
    THEMES
        .iter()
        .find(|(theme, _)| normalize(theme) == norm)
        .map(|(theme, codes)| (*theme, Palette { codes: *codes }))
}

fn normalize(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '-' | '_' | ' '))
        .flat_map(|c| c.to_lowercase())
        .collect()
}
