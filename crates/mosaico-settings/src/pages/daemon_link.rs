//! What a page knows of the daemon, and what it asks of it.

use std::cell::Cell;

use mosaico_core::Action;

/// The daemon as the pages see it: whether it answers, an action a page
/// asks it to run, which the window sends once the page is drawn, and why
/// the last one asked could not be run.
#[derive(Default)]
pub struct DaemonLink {
    /// Whether the daemon answers.
    pub running: bool,
    asked: Cell<Option<Action>>,
    /// Why the last action asked was not run, if it was not.
    pub problem: Option<String>,
}

impl DaemonLink {
    /// Asks the daemon to run `action`.
    pub fn ask(&self, action: Action) {
        self.asked.set(Some(action));
    }

    /// The action asked since the last call, if any.
    pub fn take_asked(&self) -> Option<Action> {
        self.asked.take()
    }
}
