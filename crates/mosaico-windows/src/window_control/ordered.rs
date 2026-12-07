//! Making a window's other changes in order with the frames posted to
//! it, one thing on its way to the window at a time: made at once while
//! the frame table says nothing may still be queued for the window,
//! posted behind what was posted to it once the window reported all of
//! that, and held back in the table otherwise, to be posted on the report
//! that lets the next one go ([`Win32WindowControl::post_held`]).
//!
//! A change posted is noted in the table, so the changes after it wait
//! for its report; a change of show state is noted with whether it leaves
//! the window in view, which a placement posted after it needs to know
//! (see `posted_placement.rs`). A change that fails, or that leaves the
//! window as it is, posts nothing, and is not noted.

use std::time::Instant;

use mosaico_core::frames::{Change, Order};
use mosaico_core::{Rect, Result, WindowId};
use windows::Win32::Graphics::Gdi::REDRAW_WINDOW_FLAGS;

use crate::window::Window;

use super::frames::Probe;
use super::{Win32WindowControl, existing, hiding, stacking};

/// What making a change did.
struct Made {
    /// Whether it changed anything: one that leaves the window as it is
    /// posts nothing.
    changed: bool,
    /// Whether a change of show state leaves the window in view once it
    /// lands, or `None` for a change of something else.
    in_view: Option<bool>,
}

impl Win32WindowControl {
    /// Whether a change made to `window` at `now` is to be posted behind
    /// what may be queued for it. Read before the change is made, so the
    /// lock is not held while it is.
    pub(super) fn posts_behind_at(&self, window: WindowId, now: Instant) -> bool {
        self.frames().posts_behind(window, &Probe, now)
    }

    /// Makes `change` to `window` now, posts it behind what was posted to
    /// it, or holds it back until the window reported that, as the frame
    /// table says, and notes what was posted.
    pub(super) fn make(&self, window: WindowId, change: Change) -> Result<()> {
        let now = Instant::now();
        let order = self.frames().order(window, &Probe, now);
        match order {
            Order::Hold => {
                self.frames().hold(window, &Probe, change);
                Ok(())
            }
            Order::Post => self.make_now(window, change, true, now),
            Order::AtOnce => self.make_now(window, change, false, now),
        }
    }

    /// Posts what was held back for `window`, which reported what was
    /// posted to it, one change at a time: the first that posts something
    /// waits for its own report. A change that fails is logged, and the
    /// next one goes.
    pub(super) fn post_held(&self, window: WindowId) {
        loop {
            let next = self.frames().next_held(window, &Probe);
            let Some(change) = next else {
                return;
            };
            if let Err(err) = self.make_now(window, change, true, Instant::now()) {
                mosaico_core::log_debug!("held {change:?} of {window} failed: {err}");
            }
        }
    }

    /// Posts every change held back, for every window, in order, without
    /// waiting for reports, as when none is to come. A change that fails is
    /// logged, and the next one goes.
    pub(super) fn post_all_held_now(&self) {
        let taken = self.frames().take_all_held();
        for (window, changes) in taken {
            for change in changes {
                if let Err(err) = self.make_now(window, change, true, Instant::now()) {
                    mosaico_core::log_debug!("held {change:?} of {window} failed: {err}");
                }
            }
        }
    }

    /// Makes `change` to `window` at `now`, posted behind what was posted
    /// to it when `posted`, and notes it.
    fn make_now(&self, window: WindowId, change: Change, posted: bool, now: Instant) -> Result<()> {
        let made = self.apply(window, change, posted)?;
        let mut frames = self.frames();
        match made.in_view {
            Some(in_view) if posted => frames.posted_show_state(window, &Probe, now, in_view),
            Some(_) => frames.show_state_made(window, &Probe),
            None if posted && made.changed => frames.posted(window, &Probe, now),
            None => {}
        }
        Ok(())
    }

    /// Makes `change` to `window`, at once, or posted when `posted`.
    fn apply(&self, window: WindowId, change: Change, posted: bool) -> Result<Made> {
        let shown = |in_view| Made {
            changed: true,
            in_view: Some(in_view),
        };
        Ok(match change {
            Change::Place(rect) => {
                self.move_into_place(window, &rect, posted)?;
                Made {
                    changed: true,
                    in_view: None,
                }
            }
            Change::PutBehind(other) => {
                let (win, other) = (existing(window)?, existing(other)?);
                Made {
                    changed: stacking::put_behind(win, other, posted)?,
                    in_view: None,
                }
            }
            Change::Minimize => {
                hiding::minimize(existing(window)?, posted)?;
                shown(false)
            }
            Change::Hide(how) => {
                hiding::hide(existing(window)?, how, posted)?;
                shown(false)
            }
            Change::Show(how) => {
                hiding::show(existing(window)?, how, posted)?;
                shown(true)
            }
            Change::Reveal => {
                let win = existing(window)?;
                let in_view = hiding::revealed_in_view(win.is_minimized());
                hiding::show_revealed(win, posted)?;
                shown(in_view)
            }
        })
    }

    /// Moves `window` so its visible bounds are `rect`: at once, or, when
    /// `posted`, behind what was posted to it (see
    /// `window_control/posted_placement.rs`).
    fn move_into_place(&self, window: WindowId, rect: &Rect, posted: bool) -> Result<()> {
        if posted {
            let placed = self.post_placement(window, rect)?;
            let (first, border) = (placed.first, placed.border);
            mosaico_core::log_debug!("posted placement of {window}: {first:?}, {border:?}");
            Ok(())
        } else {
            Window::from_id(window).set_rect(rect)
        }
    }

    /// How `window` is repainted now: without waiting for its application
    /// to paint when something posted to it may still be queued, so that
    /// the paint comes after it.
    pub(super) fn repaint_flags(&self, window: WindowId) -> REDRAW_WINDOW_FLAGS {
        Window::repaint_flags(self.posts_behind_at(window, Instant::now()))
    }
}

#[cfg(test)]
#[path = "ordered_tests.rs"]
mod tests;
