//! PickerRow: one painted fleet row -- focused rows render inside a solid
//! edge-to-edge `Role::Selected` highlight band; unfocused rows use semantic
//! dots (`●`/`○`/`◐`), aligned chips, and dimmed descriptions.

use super::super::Picker;
use crate::contracts::Harness;
use crate::tui::screen::{paint, selected_row, visible_width, Role};

pub(super) use crate::tui::switcher::CHIP;
pub(super) const CURRENT: &str = " ★ active";

#[derive(Clone, Copy)]
pub(super) struct RowLayout {
    pub name_w: usize,
    pub room: Option<usize>,
    pub row_w: usize,
}

impl<'a> Picker<'a> {
    pub(super) fn row(
        &self,
        index: usize,
        harness: &Harness,
        chip: Option<&str>,
        focused: bool,
        layout: RowLayout,
    ) -> String {
        let is_active = self.active.as_deref() == Some(harness.name.as_str());
        let raw_name = crate::tui::switcher::clip(&harness.name, layout.name_w);
        let pad = " ".repeat(layout.name_w.saturating_sub(visible_width(&raw_name)));
        let dot = match chip {
            Some("[ready]") => "●",
            Some("[sunset]") => "◐",
            _ => "○",
        };
        if focused {
            let chip_txt = chip
                .map(|c| format!("  {dot} {c:<CHIP$}"))
                .unwrap_or_default();
            let desc = layout
                .room
                .map(|r| format!("  {}", crate::tui::switcher::clip(&harness.description, r)))
                .unwrap_or_default();
            let mark = if is_active { CURRENT } else { "" };
            let plain = format!("▸ {index:>2}  {raw_name}{pad}{chip_txt}{desc}{mark}");
            return selected_row(&plain, layout.row_w);
        }
        let marker = if is_active {
            paint(Role::Accent, CURRENT)
        } else {
            String::new()
        };
        let description = layout
            .room
            .map(|r| {
                format!(
                    "  {}",
                    paint(
                        Role::Dim,
                        &crate::tui::switcher::clip(&harness.description, r)
                    )
                )
            })
            .unwrap_or_default();
        let chip_styled = chip
            .map(|label| {
                let role = match label {
                    "[ready]" => Role::Ok,
                    "[sunset]" => Role::Warn,
                    _ => Role::Dim,
                };
                format!(
                    "  {} {}",
                    paint(role, dot),
                    paint(role, &format!("{label:<CHIP$}"))
                )
            })
            .unwrap_or_default();
        format!(
            "  {}  {}{pad}{chip_styled}{description}{marker}",
            paint(Role::Dim, &format!("{index:>2}")),
            paint(Role::Value, &raw_name)
        )
    }
}
