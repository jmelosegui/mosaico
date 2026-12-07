//! How the fake desktop moves its windows to the frames of transitions,
//! and keeps their other changes in order with them.
//!
//! The fake decides about frames with the [`FrameTable`] every platform
//! uses, through a probe over its windows, on the platform's clock. A
//! frame lands at once, unless the window's `frame_delay` says its
//! application is slow: then it is queued, and lands that many calls of
//! `place_frames` later, after everything queued before it. A placement,
//! a change of show state or of the stacking order that the table says
//! goes behind what may be queued is queued too, as a platform posts it,
//! and lands as late, after what was queued before it: for a window whose
//! `frame_delay` is 0, and whose frames land at once, on the next call of
//! `place_frames`, or on `catch_up`. One the table holds back, as the
//! window has not reported what was posted to it, is queued once it does.
//! Everything queued that the application gets to is reported, unless the
//! window is `silent`. A window with `absorbs_frames` takes its frames
//! without moving, and a `hung` one gets to nothing queued.
//!
//! [`FrameTable`]: crate::frames::FrameTable

use std::time::Instant;

use crate::WindowId;
use crate::frames::{Frame, FrameOutcome, Order};

#[path = "fake_desktop_probe.rs"]
mod probe;
#[path = "fake_desktop_queued.rs"]
mod queued;

use probe::Probe;
pub(crate) use queued::Queued;
use queued::land;

use super::{FakeDesktop, FakeWindow};

impl FakeDesktop {
    /// Moves each window to its frame at `now`, the way `place_frames`
    /// does, once what was due has landed, and the reports of what the
    /// windows got to were passed on.
    pub(crate) fn take_frames(
        &mut self,
        frames: &[Frame],
        now: Instant,
        outcomes: &mut Vec<FrameOutcome>,
    ) {
        self.land_due();
        // The daemon passes on the reports of what the windows got to
        // before it takes the next frame step.
        let due: Vec<WindowId> = (self.windows.iter_mut())
            .filter_map(|(&window, w)| std::mem::take(&mut w.report_due).then_some(window))
            .collect();
        for window in due {
            self.reported(window, now);
        }
        let mut probe = Probe {
            windows: &mut self.windows,
        };
        self.frames.place(frames, &mut probe, now, outcomes);
    }

    /// Whether a change made to `window` at `now` goes behind what may be
    /// queued for it, as `FrameControl::posts_behind` says.
    pub(crate) fn posts_behind(&mut self, window: WindowId, now: Instant) -> bool {
        let probe = Probe {
            windows: &mut self.windows,
        };
        self.frames.posts_behind(window, &probe, now)
    }

    /// Whether `window` reported everything posted to it, and nothing is
    /// held back for it, as `FrameControl::caught_up` says.
    pub(crate) fn caught_up(&mut self, window: WindowId) -> bool {
        let probe = Probe {
            windows: &mut self.windows,
        };
        self.frames.caught_up(window, &probe)
    }

    /// Makes `change` to `window` at `now`: at once, unless the table
    /// says it goes behind what may be queued for the window, as a
    /// platform posts it, or holds it back until the window reports what
    /// was posted to it, and notes it as a platform does.
    pub(super) fn change(&mut self, window: WindowId, change: Queued, now: Instant) {
        let probe = Probe {
            windows: &mut self.windows,
        };
        match (self.frames.order(window, &probe, now), change.held()) {
            (Order::AtOnce, _) => {
                if change.in_view().is_some() {
                    self.frames.show_state_made(window, &probe);
                }
                self.land_on(window, change);
            }
            (Order::Hold, Some(held)) => self.frames.hold(window, &probe, held),
            (Order::Hold | Order::Post, _) => self.post(window, change, now),
        }
    }

    /// Posts `change` to `window` at `now`, behind what was posted to it,
    /// and notes it as a platform does.
    fn post(&mut self, window: WindowId, change: Queued, now: Instant) {
        let probe = Probe {
            windows: &mut self.windows,
        };
        match change.in_view() {
            Some(in_view) => self.frames.posted_show_state(window, &probe, now, in_view),
            None => self.frames.posted(window, &probe, now),
        }
        let change = match change {
            Queued::Place(rect) if self.stays_maximized(window) => Queued::PlaceMaximized(rect),
            _ => change,
        };
        if let Some(w) = self.windows.get_mut(&window) {
            w.queued.push((change, w.frame_delay));
        }
    }

    /// Whether a placement posted to `window` now leaves it maximized, as
    /// `FrameControl` allows for one maximized, out of view or to be once
    /// what was posted lands, whose application does not respond or that
    /// is still in view.
    fn stays_maximized(&mut self, window: WindowId) -> bool {
        let probe = Probe {
            windows: &mut self.windows,
        };
        let in_view = self.frames.in_view_once_landed(window, &probe);
        let out_of_view = |w: &FakeWindow| !in_view.unwrap_or(w.visible);
        let w = self.windows.get(&window);
        w.is_some_and(|w| w.maximized && !w.minimized && (w.hung || w.visible) && out_of_view(w))
    }

    /// Notes that `window` reported where it is at `now`, as
    /// `FrameControl::reported` does, and posts the first change held back
    /// for it, once it reported everything posted to it.
    pub(crate) fn reported(&mut self, window: WindowId, now: Instant) {
        // A report passed on is the one due, if any.
        if let Some(w) = self.windows.get_mut(&window) {
            w.report_due = false;
        }
        let probe = Probe {
            windows: &mut self.windows,
        };
        self.frames.reported(window, &probe);
        if let Some(change) = self.frames.next_held(window, &probe) {
            self.post(window, Queued::from(change), now);
        }
    }

    /// Drops the placement held back for `window`, as
    /// `FrameControl::drop_held_placement` does.
    pub(crate) fn drop_held_placement(&mut self, window: WindowId) {
        let probe = Probe {
            windows: &mut self.windows,
        };
        self.frames.drop_held_placement(window, &probe);
    }

    /// Posts everything held back, as `FrameControl::post_all_held` does.
    pub(crate) fn post_all_held(&mut self, now: Instant) {
        for (window, changes) in self.frames.take_all_held() {
            for change in changes {
                self.post(window, Queued::from(change), now);
            }
        }
    }

    /// Forgets the windows past the grace whose application responds, as
    /// `FrameControl::settle_responding` says.
    pub(crate) fn settle_responding(&mut self, now: Instant) {
        let probe = Probe {
            windows: &mut self.windows,
        };
        self.frames.settle_responding(&probe, now);
    }

    /// The application of `window` gets to everything posted to it at
    /// `now`, what the platform held back for it included: each report it
    /// makes is passed on to the platform, which posts what it held back,
    /// and the application gets to that too. The last report is left for
    /// the tiler. A silent window reports nothing, so what was held back
    /// for it stays held.
    pub(crate) fn catch_up(&mut self, window: WindowId, now: Instant) {
        loop {
            self.catch_up_queued(window);
            if !self.windows.get(&window).is_some_and(|w| w.report_due) {
                return;
            }
            self.reported(window, now);
            let Some(w) = self.windows.get_mut(&window) else {
                return;
            };
            if w.queued.is_empty() {
                w.report_due = true;
                return;
            }
        }
    }

    /// The application of `window` gets to everything queued for it, and
    /// nothing held back for it. Says whether there was anything.
    pub(crate) fn catch_up_queued(&mut self, window: WindowId) -> bool {
        let queued = self
            .windows
            .get_mut(&window)
            .map(|w| std::mem::take(&mut w.queued))
            .unwrap_or_default();
        let any = !queued.is_empty();
        for (queued, _) in queued {
            self.land_queued(window, queued);
        }
        any
    }

    /// Lands what has been queued long enough, in order, and counts down
    /// the rest, for every window whose application responds.
    fn land_due(&mut self) {
        let mut landing = Vec::new();
        for (&window, w) in self.windows.iter_mut().filter(|(_, w)| !w.hung) {
            let due = w.queued.iter().take_while(|(_, left)| *left == 0).count();
            landing.extend(w.queued.drain(..due).map(|(queued, _)| (window, queued)));
            for (_, left) in &mut w.queued {
                *left = left.saturating_sub(1);
            }
        }
        for (window, queued) in landing {
            self.land_queued(window, queued);
        }
    }

    /// What `queued` does to `window` when its application gets to it,
    /// which the platform reports, unless the window is silent.
    pub(super) fn land_queued(&mut self, window: WindowId, queued: Queued) {
        self.land_on(window, queued);
        if let Some(w) = self.windows.get_mut(&window) {
            w.report_due |= !w.silent;
        }
    }

    /// What `queued` does to `window` and the stacking order when its
    /// application gets to it.
    fn land_on(&mut self, window: WindowId, queued: Queued) {
        match queued {
            Queued::PutBehind(other) => self.put_behind(window, other),
            _ => {
                if let Some(w) = self.windows.get_mut(&window) {
                    land(w, queued);
                }
            }
        }
    }
}
