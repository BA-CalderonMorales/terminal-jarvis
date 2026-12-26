//! ConverseLive: live conversation turn surface (stderr rows, stdout reply, scroll keys).

use crate::contracts::Harness;
use crate::tui::input::Indicator;
use crate::tui::screen::Align;
use std::path::Path;
use std::time::{Duration, Instant};

/// The frame pieces one turn paints and scrolls.
pub struct Turn<'a> {
    pub body: &'a mut Vec<String>,
    pub offset: &'a mut usize,
    pub indicator: &'a Indicator,
    pub hint: &'a str,
    pub harnesses: &'a [Harness],
    pub catalog_root: &'a Path,
    pub state_home: &'a Path,
}

impl Turn<'_> {
    pub fn chrome(&self) -> super::viewport_chrome::ViewportState {
        super::viewport_chrome::ViewportState::collect(
            self.indicator,
            self.harnesses,
            self.catalog_root,
            self.state_home,
        )
    }

    pub fn flush(&mut self, chrome: &super::viewport_chrome::ViewportState) {
        let (h, b, o) = (self.hint, &*self.body, *self.offset);
        super::viewport::paint_with_state(chrome, "Converse", h, b, o, Align::Bottom, true);
    }

    pub fn push_flush(&mut self) {
        let chrome = self.chrome();
        self.flush(&chrome);
    }

    /// Pushes one child line as a body row, following the bottom unless
    /// the user scrolled away, then repaints on the row cadence.
    pub fn push_row(
        &mut self,
        chrome: &super::viewport_chrome::ViewportState,
        row: &str,
        since_paint: &mut Instant,
    ) {
        let rows = crate::tui::screen::size().body_rows();
        let pin = *self.offset == crate::tui::screen::max_offset(self.body.len(), rows);
        self.body.push(row.to_string());
        super::stream_rows::cap(self.body);
        if pin {
            *self.offset = crate::tui::screen::max_offset(self.body.len(), rows);
        }
        *self.offset = (*self.offset).min(crate::tui::screen::max_offset(self.body.len(), rows));
        self.repaint(chrome, since_paint);
    }

    /// Applies parked navigation and resize keys, repainting on movement or resize.
    pub fn drain_keys(
        &mut self,
        chrome: &super::viewport_chrome::ViewportState,
        since_paint: &mut Instant,
    ) -> bool {
        let mut rows = crate::tui::screen::size().body_rows();
        let (mut dirty, mut cancelled) = (false, false);
        for key in crate::tui::input::poll::drained() {
            if key == crate::tui::input::Key::Resized {
                rows = crate::tui::screen::size().body_rows();
                *self.offset = crate::tui::screen::clamp(*self.offset, self.body.len(), rows);
                dirty = true;
                continue;
            }
            cancelled |= matches!(
                key,
                crate::tui::input::Key::Interrupt
                    | crate::tui::input::Key::Escape
                    | crate::tui::input::Key::Dead
            );
            dirty |= super::live_nav::navigate(&key, self.offset, self.body, rows);
        }
        if dirty {
            self.flush(chrome);
            *since_paint = Instant::now();
        }
        cancelled
    }

    /// Repaints the frame at the current offset, throttled by the caller.
    pub fn repaint(
        &mut self,
        chrome: &super::viewport_chrome::ViewportState,
        since_paint: &mut Instant,
    ) {
        if since_paint.elapsed() > Duration::from_millis(120) {
            self.flush(chrome);
            *since_paint = Instant::now();
        }
    }
}
