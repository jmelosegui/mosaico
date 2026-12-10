//! What can be queued for a window of the fake desktop, and what it does
//! to the window when its application gets to it.

use crate::config::HidingBehaviour;
use crate::frames::Change;
use crate::{Rect, WindowId};

use super::super::{FakeDesktop, FakeWindow};

/// Something queued for a window, which its application gets to late.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Queued {
    /// A frame, to these bounds.
    Frame(Rect),
    /// A placement, to these bounds.
    Place(Rect),
    /// A placement, to these bounds, that leaves the window maximized:
    /// posted while it was maximized and to be out of view, and its
    /// application was not responding or it was still in view.
    PlaceMaximized(Rect),
    /// A minimize, or a hide by minimizing.
    Minimize,
    /// A hide that is not a minimize nor cloaking.
    Hide,
    /// A show of a window hidden by hiding or minimizing it.
    Show,
    /// A reveal.
    Reveal,
    /// A move right behind this window in the stacking order.
    PutBehind(WindowId),
}

impl Queued {
    /// Whether this change of the window's show state leaves it in view,
    /// or `None` for a change of something else.
    pub(super) fn in_view(self) -> Option<bool> {
        match self {
            Self::Minimize | Self::Hide => Some(false),
            Self::Show | Self::Reveal => Some(true),
            Self::Frame(_) | Self::Place(_) | Self::PlaceMaximized(_) | Self::PutBehind(_) => None,
        }
    }

    /// The change a platform holds back for this, or `None` for one that is
    /// never held back: a frame, or a placement decided as it was posted.
    pub(super) fn held(self) -> Option<Change> {
        match self {
            Self::Place(rect) => Some(Change::Place(rect)),
            Self::PutBehind(other) => Some(Change::PutBehind(other)),
            Self::Minimize => Some(Change::Minimize),
            Self::Hide => Some(Change::Hide(HidingBehaviour::Hide)),
            Self::Show => Some(Change::Show(HidingBehaviour::Hide)),
            Self::Reveal => Some(Change::Reveal),
            Self::Frame(_) | Self::PlaceMaximized(_) => None,
        }
    }
}

impl From<Change> for Queued {
    /// What a change held back is queued as once it is posted.
    fn from(change: Change) -> Self {
        match change {
            Change::Place(rect) => Self::Place(rect),
            Change::PutBehind(other) => Self::PutBehind(other),
            Change::Minimize | Change::Hide(HidingBehaviour::Minimize) => Self::Minimize,
            Change::Hide(_) => Self::Hide,
            Change::Show(_) => Self::Show,
            Change::Reveal => Self::Reveal,
        }
    }
}

impl FakeDesktop {
    /// The application of `window` gets to what is queued for it, in order,
    /// up to and including the first `until`, which must be queued.
    pub(crate) fn catch_up_through(&mut self, window: WindowId, until: Queued) {
        let w = self.windows.get_mut(&window).expect("window exists");
        let at = w.queued.iter().position(|&(queued, _)| queued == until);
        let landing: Vec<_> = w.queued.drain(..=at.expect("queued")).collect();
        for (queued, _) in landing {
            self.land_queued(window, queued);
        }
    }
}

/// Notes that the window's application got to a frame, which the platform
/// reports, wherever it leaves the window.
fn took_frame(w: &mut FakeWindow) {
    w.frames_taken += 1;
    w.report_due = !w.silent;
}

/// What `queued` does to the window when its application gets to it.
pub(super) fn land(w: &mut FakeWindow, queued: Queued) {
    match queued {
        Queued::Frame(_) if w.absorbs_frames => took_frame(w),
        Queued::Frame(rect) => {
            took_frame(w);
            w.rect = rect;
            if !w.maximized {
                w.normal = rect;
            }
        }
        // As `WindowControl::place` promises, posted or not: no longer
        // maximized, but a minimized window stays minimized, and comes
        // back where it was before, as the contract allows.
        Queued::Place(rect) => {
            if !w.minimized {
                (w.rect, w.normal) = (rect, rect);
            }
            w.maximized = false;
        }
        Queued::PlaceMaximized(rect) => {
            if !w.minimized {
                w.rect = rect;
            }
        }
        Queued::Minimize => w.minimized = true,
        Queued::Hide => w.visible = false,
        // A minimized window comes back as it was, maximized or not, and a
        // maximized one goes back to its normal bounds.
        Queued::Show if !w.minimized && w.maximized => {
            (w.visible, w.maximized, w.rect) = (true, false, w.normal);
        }
        Queued::Show => {
            w.visible = true;
            w.minimized = false;
        }
        // As `SW_SHOW`: a minimized window stays minimized.
        Queued::Reveal => w.visible = true,
        // The stacking order is the desktop's, which lands it.
        Queued::PutBehind(_) => {}
    }
}
