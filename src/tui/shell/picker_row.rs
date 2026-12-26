//! PickerRow: one painted row -- stable number, name, readiness chip,
//! description, and the active marker. Column math only; the window and its
//! cursor live in `picker_view`.

use super::super::Picker;
use crate::contracts::Harness;
use crate::tui::screen::{paint, Role};

pub(super) use crate::tui::switcher::CHIP;
pub(super) const CURRENT: &str = "  (current)";

impl<'a> Picker<'a> {
    pub(crate) fn row(
        &self,
        index: usize,
        name_width: usize,
        harness: &Harness,
        chip: Option<&str>,
        room: Option<usize>,
        focused: bool,
    ) -> String {
        let is_active = self.active.as_deref() == Some(harness.name.as_str());
        let marker = if is_active {
            paint(Role::Accent, CURRENT)
        } else {
            String::new()
        };
        let description = match room {
            Some(room) => {
                let text = crate::tui::switcher::clip(&harness.description, room);
                let role = if focused { Role::Value } else { Role::Dim };
                format!("  {}", paint(role, &text))
            }
            None => String::new(),
        };
        let raw_name = crate::tui::switcher::clip(&harness.name, name_width);
        let padding =
            " ".repeat(name_width.saturating_sub(crate::tui::screen::visible_width(&raw_name)));
        let name = if focused {
            paint(Role::Title, &raw_name)
        } else {
            raw_name
        };
        let chip = chip
            .map(|label| {
                let role = match label {
                    "[ready]" => Role::Ok,
                    "[sunset]" => Role::Warn,
                    _ => Role::Dim,
                };
                format!("  {}", paint(role, &format!("{label:<CHIP$}")))
            })
            .unwrap_or_default();
        format!("{index:>2}  {name}{padding}{chip}{description}{marker}")
    }
}
