//! Keeping one thing posted to a window on its way at a time: the changes
//! made while the window has not reported the last one are held back, and
//! posted one by one as it reports each.
//!
//! A report does not say what it is for. With one thing on its way, it is
//! for that one, so a placement lands on its own report, not on that of a
//! frame still queued ahead of it, and a change made at once never
//! overtakes one still queued.
//!
//! Nor does a report say when it was made. One the application makes on
//! its own, as when it moves itself, or one made before a post but passed
//! on after it, is taken for the post: a placement then lands, and its
//! border is drawn, before the window gets there, and the next change
//! held back goes a little early, with two on their way at once, as every
//! change did before one was kept in flight. Nothing a platform reports
//! ties a report to the post it is for.

use std::time::Instant;

use crate::WindowId;

use super::super::FrameProbe;
use super::super::change::{Change, Order};
use super::FrameTable;

impl<K: Copy> FrameTable<K> {
    /// How a change of `window` is to be made at `now`: at once while
    /// nothing may be queued for it ([`posts_behind`](Self::posts_behind)),
    /// posted behind what was posted to it once the window reported all of
    /// that, and held back otherwise, until it does.
    pub fn order<P>(&mut self, window: WindowId, probe: &P, now: Instant) -> Order
    where
        P: FrameProbe<Kept = K>,
    {
        if !self.posts_behind(window, probe, now) {
            return Order::AtOnce;
        }
        match probe
            .owner(window)
            .and_then(|owner| self.known(window, owner))
        {
            Some(kept) if kept.unreported() => Order::Hold,
            _ => Order::Post,
        }
    }

    /// Holds `change` of `window` back until the window reports what was
    /// posted to it, after the changes held before it. A change held before
    /// that sets what this one sets is dropped: this one leaves it nothing
    /// to do. Nothing is held for a window that is gone.
    pub fn hold<P>(&mut self, window: WindowId, probe: &P, change: Change)
    where
        P: FrameProbe<Kept = K>,
    {
        if let Some(owner) = probe.owner(window) {
            let held = &mut self.owned(window, owner).held;
            held.retain(|&earlier| !change.supersedes(earlier));
            held.push(change);
        }
    }

    /// The first change held back for `window`, taken out of the table, once
    /// the window reported everything posted to it: the platform posts it
    /// now and notes it, as any change posted, and asks again if it posted
    /// nothing, as when it failed. `None` while something posted is not
    /// reported, or nothing is held.
    pub fn next_held<P>(&mut self, window: WindowId, probe: &P) -> Option<Change>
    where
        P: FrameProbe<Kept = K>,
    {
        let owner = probe.owner(window)?;
        let kept = self.known(window, owner)?;
        let posted = kept.post.is_some_and(|post| post.holds_back());
        if posted || kept.held.is_empty() {
            return None;
        }
        Some(kept.held.remove(0))
    }

    /// Drops the placement held back for `window`, if any: the user took the
    /// window, and it was decided before. What else is held stays.
    pub fn drop_held_placement<P>(&mut self, window: WindowId, probe: &P)
    where
        P: FrameProbe<Kept = K>,
    {
        if let Some(owner) = probe.owner(window)
            && let Some(kept) = self.known(window, owner)
        {
            kept.held
                .retain(|change| !matches!(change, Change::Place(_)));
        }
    }

    /// Forgets `window`, which is gone: what was posted to it, and what
    /// was held back for it, which a new window given its handle must never
    /// get.
    pub fn forget(&mut self, window: WindowId) {
        self.windows.remove(&window);
    }

    /// Takes every change held back out of the table, for every window, in
    /// the order each was held: the platform posts them all now, as when
    /// no more reports are to come to let them go one at a time. Windows
    /// come in the order of their ids.
    pub fn take_all_held(&mut self) -> Vec<(WindowId, Vec<Change>)> {
        let mut taken: Vec<_> = (self.windows.iter_mut())
            .filter(|(_, kept)| !kept.held.is_empty())
            .map(|(&window, kept)| (window, std::mem::take(&mut kept.held)))
            .collect();
        taken.sort_by_key(|(window, _)| window.raw());
        taken
    }

    /// Whether `window` reported everything posted to it, and nothing is
    /// held back for it: what was made of it has got there, wherever that
    /// left it.
    pub fn caught_up<P>(&mut self, window: WindowId, probe: &P) -> bool
    where
        P: FrameProbe<Kept = K>,
    {
        let Some(owner) = probe.owner(window) else {
            return true;
        };
        self.known(window, owner)
            .is_none_or(|kept| !kept.unreported())
    }
}
