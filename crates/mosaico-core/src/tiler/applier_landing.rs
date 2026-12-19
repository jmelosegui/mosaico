//! The windows a posted placement is taking somewhere, until they land.
//!
//! A placement posted behind what is on its way to a window lands once the
//! window gets to it, and the repaint posted with it only repairs what was
//! wrong before the changes queued ahead of it. So the window is repainted
//! again once it lands, and the border its motion kept, or that the tiler
//! decided for it meanwhile, is drawn then, around where it was placed:
//! drawn before, it would run ahead of a window that fell behind, or be
//! left where the window was.
//!
//! A window lands once it reports being there, no edge of it more than
//! [`MIN_TRAVEL`](crate::motion::MIN_TRAVEL) pixels from where it was
//! placed, as a window that rounds its own size may be; or once it reports
//! being anywhere when it has reported everything posted to it and nothing
//! is held back for it
//! ([`caught_up`](crate::frames::FrameControl::caught_up)): the platform
//! keeps one thing on its way to a window at a time, so that report is the
//! placement's, or of what came after it. Until then its border stays
//! where the window was last found, however long its application takes.
//! A placement that finds the window where the last thing sent to it took
//! it, and there, is not waited for at all (`applier_posted.rs`).

use std::time::Instant;

use crate::motion::{Landed, hardly_apart};
use crate::{Rect, WindowControl, WindowId};

use super::super::window_effects::report;
use super::super::{BorderStyle, Desktop, Platform};
use super::Applier;
use super::borders::draw_border;

/// A posted placement on its way to its window.
#[derive(Debug)]
pub(super) struct Landing {
    /// Where it takes the window.
    pub(super) rect: Rect,
    /// The border to draw there once the window lands.
    pub(super) border: Option<BorderStyle>,
    /// When it was posted, if it ended a transition: the log hears it land.
    pub(super) logged: Option<Instant>,
}

impl Applier {
    /// Lands `window`, which reports at `now` where it is, if a posted
    /// placement is taking it somewhere and it is there, or it has caught
    /// up with everything posted to it.
    pub(super) fn landed(&mut self, window: WindowId, platform: &mut dyn Platform, now: Instant) {
        let Some(landing) = self.posted.placed.get(&window) else {
            return;
        };
        let there = is_there(platform.desktop(), window, landing.rect);
        if there || platform.control().caught_up(window) {
            self.land(window, platform, Landed::reported(there), now);
        }
    }

    /// Whether `window` is still to land where a posted placement takes it.
    pub(super) fn is_landing(&self, window: WindowId) -> bool {
        self.posted.placed.contains_key(&window)
    }

    /// Whether a placement of `window` is still on its way to it: held
    /// back, moving it through frames, stopped by a display change and
    /// still to be placed at its target, posted and still to land, or
    /// behind something posted to it that `control` has not seen it get to.
    pub(super) fn placement_on_its_way(
        &self,
        window: WindowId,
        control: &dyn WindowControl,
    ) -> bool {
        self.held.holds_placement(window)
            || self.transitions.motions.is_moving(window)
            || self.is_stopped(window)
            || self.is_landing(window)
            || !control.caught_up(window)
    }

    /// Keeps `border` to draw once `window` lands, if it is still to.
    pub(super) fn defer_border(&mut self, window: WindowId, border: Option<BorderStyle>) {
        if let Some(landing) = self.posted.placed.get_mut(&window) {
            landing.border = border;
        }
    }

    /// Forgets the border kept to draw once `window` lands: the tiler
    /// dropped it, or the window leaves the view.
    pub(super) fn forget_deferred_border(&mut self, window: WindowId) {
        self.defer_border(window, None);
    }

    /// Stops waiting for `window` to land, and forgets what was kept for
    /// it: it moves on, and what comes next is waited for instead.
    pub(super) fn forget_landing(&mut self, window: WindowId) {
        self.posted.placed.remove(&window);
    }

    /// Ends the wait for `window` at `now`, as it landed `how`: repaints it
    /// again, and draws the border kept for it around where it was placed.
    fn land(&mut self, window: WindowId, platform: &mut dyn Platform, how: Landed, now: Instant) {
        if let Some(landing) = self.posted.placed.remove(&window) {
            report("repaint", window, platform.control().repaint(window));
            draw_border(window, landing.border, landing.rect, platform.decorations());
            self.log_landed(window, landing.logged, how, now);
        }
    }
}

/// Whether `desktop` has `window` at `rect`, no edge of it more than
/// [`MIN_TRAVEL`](crate::motion::MIN_TRAVEL) pixels away.
pub(super) fn is_there(desktop: &dyn Desktop, window: WindowId, rect: Rect) -> bool {
    desktop
        .rect(window)
        .is_some_and(|at| hardly_apart(at, rect))
}
