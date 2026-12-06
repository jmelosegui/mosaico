//! Recognizes the focus reports that no longer say who has focus.
//!
//! The OS reports a focus change late, often after the next one was
//! made, and it makes changes of its own while one of ours is still
//! held back. A report is followed when the window it names has focus at
//! the time it is handled, as the platform says, and dropped when it no
//! longer has: the report of the change that took focus from it follows.

use crate::WindowId;

/// The focus change the applier is holding back.
#[derive(Debug, Default)]
pub(super) struct FocusEchoes {
    /// Focus change held back by the applier, not applied yet: the
    /// window it focuses, or `None` for the desktop.
    held: Option<Option<WindowId>>,
}

impl FocusEchoes {
    /// Records a focus change the applier has just made, to `target`,
    /// or to the desktop when it is `None`.
    pub(super) fn applied(&mut self, target: Option<WindowId>) {
        if self.held == Some(target) {
            self.held = None;
        }
    }

    /// Records a focus change the applier is holding back, to `target`,
    /// or to the desktop when it is `None`.
    pub(super) fn held(&mut self, target: Option<WindowId>) {
        self.held = Some(target);
    }

    /// Whether a focus change is being held back.
    pub(super) fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Forgets the focus change held back, which will not be applied.
    pub(super) fn release_held(&mut self) {
        self.held = None;
    }

    /// Why a report that `window` got focus is not to be followed, or
    /// `None` when it is. `focused` is the window that has focus now, as
    /// the platform says.
    pub(super) fn echo(&self, window: WindowId, focused: Option<WindowId>) -> Option<&'static str> {
        if focused != Some(window) {
            return Some("it no longer has focus");
        }
        // The OS can make its own focus change while ours is held back,
        // typically handing focus to whatever sits behind a window that
        // closed, often on another monitor. Following it would flash the
        // border there before ours lands. The held change always lands
        // on the next flush, so this cannot get stuck.
        if self.held.is_some_and(|held| held != Some(window)) {
            return Some("another window is about to take focus");
        }
        None
    }
}
