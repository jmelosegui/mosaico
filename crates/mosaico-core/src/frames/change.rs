//! The changes of a window other than its frames that a platform posts
//! behind what was posted to it, and how each is made.

use crate::config::HidingBehaviour;
use crate::{Rect, WindowId};

/// A change of a window, as [`WindowControl`](crate::WindowControl) makes
/// it, that goes through the window's own queue: one a
/// [`FrameTable`](super::FrameTable) may hold back while a post to the
/// window is not reported yet. Hiding the platform's way that does not go
/// through the window's queue is never one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    /// A placement, to these visible bounds.
    Place(Rect),
    /// A move right behind this window in the stacking order.
    PutBehind(WindowId),
    /// A minimize.
    Minimize,
    /// A hide, the way given.
    Hide(HidingBehaviour),
    /// A show, of a window hidden the way given.
    Show(HidingBehaviour),
    /// The show of a reveal.
    Reveal,
}

/// What a change sets of a window: a later change held back that sets the
/// same leaves the earlier one nothing to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sets {
    /// Where it is.
    Bounds,
    /// Where it is in the stacking order.
    Stacking,
    /// Whether it is shown, hidden or minimized.
    ShowState,
}

impl Change {
    /// What this change sets of its window.
    fn sets(self) -> Sets {
        match self {
            Self::Place(_) => Sets::Bounds,
            Self::PutBehind(_) => Sets::Stacking,
            Self::Minimize | Self::Hide(_) | Self::Show(_) | Self::Reveal => Sets::ShowState,
        }
    }

    /// Whether this change leaves a minimized window minimized: a reveal,
    /// and a hide that is not a minimize.
    fn keeps_minimized(self) -> bool {
        matches!(
            self,
            Self::Reveal | Self::Hide(HidingBehaviour::Hide | HidingBehaviour::Cloak)
        )
    }

    /// Whether this change, made after `earlier`, leaves `earlier` nothing
    /// to do: it sets the same. A reveal never does, and a hide does only
    /// for one that leaves a minimized window minimized too: either leaves
    /// a minimized window minimized, so a show, which restores it, or a
    /// minimize before it still matters.
    pub(super) fn supersedes(self, earlier: Self) -> bool {
        let keeps = !self.keeps_minimized() || earlier.keeps_minimized();
        self != Self::Reveal && self.sets() == earlier.sets() && keeps
    }
}

/// How a change of a window is to be made now, as
/// [`FrameTable::order`](super::FrameTable::order) says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// At once: nothing may be queued for the window.
    AtOnce,
    /// Posted behind what was posted to the window, all of which it
    /// reported.
    Post,
    /// Held back, with [`FrameTable::hold`](super::FrameTable::hold), until
    /// the window reports what was posted to it.
    Hold,
}
