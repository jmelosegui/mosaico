//! Getting the icon into the notification area, which the shell that
//! hosts it may refuse.

use std::time::Duration;

/// What a source does after asking the shell to add the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddNext {
    /// Nothing more: the icon is shown, or the shell says when to add it
    /// again.
    Wait,
    /// Asks the shell again after this long.
    RetryIn(Duration),
    /// Gives up: the icon cannot be shown, and starting the source fails.
    Fail,
}

/// Whether the icon is in the notification area, for a source whose
/// shell can refuse to add it.
#[derive(Debug, Default)]
pub struct IconPresence {
    shown: bool,
    asked: bool,
}

impl IconPresence {
    /// Whether the shell has the icon.
    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// Records whether the shell added the icon when asked, and says what
    /// to do next.
    pub fn added(&mut self, ok: bool) -> AddNext {
        let first = !self.asked;
        self.asked = true;
        self.shown = ok;
        if ok || !first {
            AddNext::Wait
        } else {
            AddNext::Fail
        }
    }

    /// The shell restarted, so the icon it showed is gone and has to be
    /// added again.
    pub fn shell_restarted(&mut self) {
        self.shown = false;
    }
}

#[cfg(test)]
#[path = "tests/presence_tests.rs"]
mod tests;
