//! The record of the windows workspace switches hid, kept up to
//! date and on disk.
//!
//! A window is recorded before it is hidden, so a daemon that dies in
//! between leaves the next one a window to show again rather than one
//! hidden for good (#298). One recorded and never hidden is shown again,
//! which is harmless.
//!
//! A window shown again leaves the record once the platform caught up
//! with it ([`caught_up`](crate::frames::FrameControl::caught_up)) and the
//! desktop has it shown, not as soon as the show is made: a show the
//! platform holds back, behind a hide posted to the window, is lost with
//! the daemon while the hide still lands, and one it posts later may fail
//! (#303). One that is not shown stays recorded, so the next daemon shows
//! it, as does one still on its way when the daemon stops: showing a
//! window that is already shown is harmless.

use std::time::Instant;

use crate::WindowId;
use crate::config::HidingBehaviour;

use super::super::{Effect, Platform};
use super::Applier;

impl Applier {
    /// Shows again the windows a previous daemon hid and never showed,
    /// because it was killed or crashed, and keeps in the record those
    /// it fails to show.
    ///
    /// Run before the first windows are enumerated, so they are adopted
    /// like any other window.
    pub(crate) fn restore_previous(&mut self, platform: &mut dyn Platform, now: Instant) {
        let Some(file) = &self.hidden_file else {
            return;
        };
        let mut previous = file.load();
        let effects = previous.restore(|w| platform.desktop().identity(w));
        if !effects.is_empty() {
            crate::log_info!(
                "showing {} window(s) a previous daemon left hidden",
                effects.len()
            );
        }
        // A window that is no longer the one recorded is dropped.
        previous.retain(|w| {
            (effects.iter()).any(|e| matches!(*e, Effect::Show { window, .. } if window == w))
        });
        self.hidden = previous;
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
    /// record now if the platform caught up with it and it is shown, and
    /// is looked at again as it reports what was posted to it otherwise.
    pub(super) fn record_shown(&mut self, window: WindowId, made: bool, platform: &dyn Platform) {
        self.showing.remove(&window);
        if made && self.hidden.contains(window) {
            self.showing.insert(window);
            self.record_caught_up(window, platform);
        }
    }

    /// Drops `window` from the record if it was shown again, the platform
    /// caught up with it, and the desktop has it shown. One caught up and
    /// not shown, as when a show posted late failed, stays recorded.
    pub(super) fn record_caught_up(&mut self, window: WindowId, platform: &dyn Platform) {
        if !self.showing.contains(&window) || !platform.control().caught_up(window) {
            return;
        }
        self.showing.remove(&window);
        if self.is_shown(window, platform) {
            self.forget(window);
        } else {
            crate::log_debug!("{window} is still hidden after its show, kept in the record");
        }
    }

    /// Whether the desktop has recorded `window` shown again, the way it
    /// was hidden: in view, and not minimized if that is how it was.
    fn is_shown(&self, window: WindowId, platform: &dyn Platform) -> bool {
        let desktop = platform.desktop();
        let minimized = self.hidden.how(window) == Some(HidingBehaviour::Minimize)
            && desktop.is_minimized(window);
        desktop.is_visible(window) && !minimized
    }
}
