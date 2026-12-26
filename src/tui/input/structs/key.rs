//! Key: the decoded input event shape shared by the editor, navigation,
//! overlays, and the consent gate.

/// One decoded input event from the raw terminal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Char(char),
    Ctrl(char),
    Escape,
    Enter,
    Backspace,
    Delete,
    ClearLine,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    /// Ctrl+C in raw mode: a request to stop the running child, not a signal.
    Interrupt,
    /// A terminal resize: no state change, just repaint the frame.
    Resized,
    Ignored,
    Dead,
}
