//! The record of the windows workspace switches hid, kept up to
//! date and on disk.
//!
//! A window is recorded before it is hidden, so a daemon that dies in
//! between leaves the next one a window to show again rather than one
//! hidden for good (#298). One recorded and never hidden is shown again,
//! which is harmless.
//!
//! A window shown again leaves the record once the platform caught up
//! with it ([`caught_up`](crate::frames::FrameControl::caught_up)), not
//! as soon as the show is made: a show the platform holds back, behind a
//! hide posted to the window, is lost with the daemon, while the hide
//! still lands (#303). One it failed to show stays recorded.

use std::time::Instant;

use crate::WindowId;

use super::super::{Effect, Platform};
use super::Applier;

impl Applier {
    /// Shows again the windows a previous daemon hid and never showed,
    /// because it was killed or crashed, then clears its record.
    ///
    /// Run before the first windows are enumerated, so they are adopted
    /// like any other window.
    pub(crate) fn restore_previous(&mut self, platform: &mut dyn Platform, now: Instant) {
        let Some(file) = &self.hidden_file else {
            return;
        };
        let effects = file.load().restore(|w| platform.desktop().identity(w));
        if !effects.is_empty() {
            crate::log_info!(
                "showing {} window(s) a previous daemon left hidden",
                effects.len()
            );
        }
        for effect in &effects {
            self.run(effect, platform, now);
        }
        self.save_hidden();
    }

    /// Forgets a window that was destroyed.
    pub(crate) fn forget(&mut self, window: WindowId) {
        self.showing.remove(&window);
        if self.hidden.forget(window) {
            self.save_hidden();
        }
    }

    /// Records the window `effect` hides, before it is hidden, and saves
    /// the record when it changed. A record that cannot be saved is only
    /// logged: the window is hidden all the same.
    pub(super) fn record_hidden(&mut self, effect: &Effect, platform: &dyn Platform) {
        let Effect::Hide { window, .. } = *effect else {
            return;
        };
        self.showing.remove(&window);
        if self
            .hidden
            .applied(effect, |w| platform.desktop().identity(w))
        {
            self.save_hidden();
        }
    }

    /// Notes that `window` was shown again, if `made`: it leaves the
    /// record now if the platform caught up with it, and once it does
    /// otherwise.
    pub(super) fn record_shown(&mut self, window: WindowId, made: bool, platform: &dyn Platform) {
        self.showing.remove(&window);
        if !made || !self.hidden.contains(window) {
            return;
        }
        if platform.control().caught_up(window) {
            self.forget(window);
        } else {
            self.showing.insert(window);
        }
    }

    /// Drops `window` from the record if it was shown again and the
    /// platform caught up with it since, as `window` reports what was
    /// posted to it.
    pub(super) fn record_caught_up(&mut self, window: WindowId, platform: &dyn Platform) {
        if self.showing.contains(&window) && platform.control().caught_up(window) {
            self.forget(window);
        }
    }

    /// Drops every window shown again from the record: the platform
    /// posted everything it held back, which no longer goes with the
    /// daemon, as on shutdown.
    pub(crate) fn record_all_posted(&mut self) {
        let mut changed = false;
        for window in std::mem::take(&mut self.showing) {
            changed |= self.hidden.forget(window);
        }
        if changed {
            self.save_hidden();
        }
    }
}
