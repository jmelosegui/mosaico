//! Getting the icon into the notification area, which the shell that
//! hosts it may refuse.

use std::time::Duration;

/// How long a source waits before asking a shell that refused the icon
/// again.
pub const ADD_RETRY: Duration = Duration::from_secs(2);

/// What a source does after asking the shell to add the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddNext {
    /// Nothing more: the icon is shown, and the shell says when to add it
    /// again.
    Wait,
    /// Asks the shell again after this long.
    RetryIn(Duration),
}

/// What a source does with an update or a notice for its icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// Sends it to the shell now.
    Now,
    /// Keeps it, to show once the shell has the icon.
    Keep,
    /// Drops it.
    Drop,
}

/// Whether the icon is in the notification area, for a source whose
/// shell can refuse to add it.
///
/// A shell refuses icons while it is not ready, as when the daemon starts
/// at logon before the notification area does, and after it restarted
/// until it is up again. A refusal is never final: the source asks again
/// until the icon is shown (#272).
#[derive(Debug, Default)]
pub struct IconPresence {
    shown: bool,
}

impl IconPresence {
    /// Whether the shell has the icon.
    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// Records whether the shell added the icon when asked, and says what
    /// to do next.
    ///
    /// A refusal while the icon is shown, from a retry that was already on
    /// its way when the icon was added, means the shell has it: the icon
    /// stays shown. Only [`shell_restarted`](Self::shell_restarted) says
    /// it is gone.
    pub fn added(&mut self, ok: bool) -> AddNext {
        self.shown |= ok;
        if self.shown {
            AddNext::Wait
        } else {
            AddNext::RetryIn(ADD_RETRY)
        }
    }

    /// What to do with an update of the icon's state. One made while the
    /// shell does not have the icon is kept, so the icon shows the latest
    /// state once it is added.
    pub fn update(&self) -> Delivery {
        if self.shown {
            Delivery::Now
        } else {
            Delivery::Keep
        }
    }

    /// What to do with a notice beside the icon. One made while the shell
    /// does not have the icon is dropped: it would tell about something
    /// already past by the time the icon shows.
    pub fn notice(&self) -> Delivery {
        if self.shown {
            Delivery::Now
        } else {
            Delivery::Drop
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
