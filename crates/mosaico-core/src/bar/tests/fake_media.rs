//! A fake of the contract that controls media.

use std::cell::{Cell, RefCell};

use crate::Result;

use super::super::{MediaCommand, MediaControl, MediaSessionId};
use super::failed;

/// Records the commands sent and the times asked to reach media again,
/// and fails when set to.
#[derive(Debug, Default)]
pub(crate) struct FakeControl {
    sent: RefCell<Vec<(MediaSessionId, MediaCommand)>>,
    fails: Cell<bool>,
    recovers: Cell<usize>,
}

impl FakeControl {
    /// Makes passing a command on fail, or succeed again.
    pub(crate) fn set_failing(&self, fails: bool) {
        self.fails.set(fails);
    }

    /// How many times the platform was asked to reach media again.
    pub(crate) fn recovers(&self) -> usize {
        self.recovers.get()
    }

    /// Every command sent so far, in order, with the application it went to.
    pub(crate) fn sent(&self) -> Vec<(MediaSessionId, MediaCommand)> {
        self.sent.borrow().clone()
    }
}

impl MediaControl for FakeControl {
    fn send(&self, session: MediaSessionId, command: MediaCommand) -> Result<()> {
        self.sent.borrow_mut().push((session, command));
        if self.fails.get() {
            return Err(failed("send the media command"));
        }
        Ok(())
    }

    fn recover(&self) {
        self.recovers.set(self.recovers.get() + 1);
    }
}
