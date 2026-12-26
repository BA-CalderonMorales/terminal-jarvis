//! ConverseLive: the conversation's live surface. One streaming turn:
//! stderr arrives as classified rows in the frame, stdout accumulates as
//! the reply, and navigation keys keep scrolling while the child works --
//! silence included, on the same ticker the rows repaint with.

use crate::contracts::Harness;
use crate::tui::input::Indicator;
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
    /// Collect chrome once for the turn instead of re-scanning PATH per tick.
    pub fn chrome(&self) -> super::viewport_chrome::ViewportState {
        super::viewport_chrome::ViewportState::collect(
            self.indicator,
            self.harnesses,
            self.catalog_root,
            self.state_home,
        )
    }

    /// One full frame at the current scroll offset using cached chrome.
    pub fn flush(&mut self, chrome: &super::viewport_chrome::ViewportState) {
        super::viewport::paint_with_state(chrome, self.hint, self.body, *self.offset, true);
    }

    /// One full frame at the current scroll offset.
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

    /// Applies every parked navigation key, repainting on movement.
    pub fn drain_keys(
        &mut self,
        chrome: &super::viewport_chrome::ViewportState,
        since_paint: &mut Instant,
    ) -> bool {
        let rows = crate::tui::screen::size().body_rows();
        let mut moved = false;
        let mut cancelled = false;
        for key in crate::tui::input::poll::drained() {
            cancelled |= matches!(
                key,
                crate::tui::input::Key::Interrupt
                    | crate::tui::input::Key::Escape
                    | crate::tui::input::Key::Dead
            );
            moved |= super::live_nav::navigate(&key, self.offset, self.body, rows);
        }
        if moved {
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
