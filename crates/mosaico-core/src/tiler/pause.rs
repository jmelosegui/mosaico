//! Pausing: the desktop is the user's until they resume (#311).
//!
//! While paused the tiler takes in no window and lays nothing out on its
//! own: a window that opens stays where its application put it, a tiled
//! window the user drags stays where they drop it, and one that closes or
//! is minimized leaves the layout without its neighbours moving. Resuming
//! takes in every window that came along meanwhile, as the rules say, and
//! lays every monitor out again.

use crate::WindowId;

use super::{Plan, Tiler};

/// Whether the tiler is paused, and the windows it left alone meanwhile.
#[derive(Debug, Default)]
pub(super) struct Pause {
    on: bool,
    /// Windows the tiler would have taken in, in the order it heard of
    /// them, to look at first on resume.
    left_alone: Vec<WindowId>,
}

impl Tiler {
    /// Whether the tiler is paused, see [`Input::Pause`](super::Input::Pause).
    pub fn paused(&self) -> bool {
        self.pause.on
    }

    /// Pauses or resumes. Resuming takes in the windows that opened
    /// meanwhile and lays every monitor out again.
    pub(super) fn set_paused(&mut self, plan: &mut Plan, paused: bool) {
        if paused == self.pause.on {
            return;
        }
        self.pause.on = paused;
        if paused {
            crate::log_info!("Paused: new windows are left where they open");
            return;
        }
        let left_alone = std::mem::take(&mut self.pause.left_alone);
        // The windows heard of first, then any whose reports were missed.
        let mut taken = 0;
        for window in left_alone.into_iter().chain(plan.windows_on_screen()) {
            if self.take_in_after_pause(plan, window) {
                taken += 1;
            }
        }
        crate::log_info!("Resumed: took in {taken} windows opened while paused");
        self.retile_all(plan);
        if let Some(window) = plan.focused()
            && self.find_managed(window).is_some()
        {
            self.on_focused(plan, window);
        }
    }

    /// Whether the tiler is paused, so `window` must not be taken in now.
    /// A window not managed yet is remembered, to be looked at on resume.
    pub(super) fn held_by_pause(&mut self, window: WindowId) -> bool {
        if !self.pause.on {
            return false;
        }
        if self.find_managed(window).is_none() && !self.pause.left_alone.contains(&window) {
            crate::log_debug!("paused: {} left where it is", window);
            self.pause.left_alone.push(window);
        }
        true
    }

    /// Forgets `window`, which no longer exists, as one left alone.
    pub(super) fn forget_paused(&mut self, window: WindowId) {
        self.pause.left_alone.retain(|&w| w != window);
    }

    /// Takes in `window` on resume, on the monitor it is on, without
    /// focus and without laying the monitor out, as the resume does that
    /// once for all. Returns whether it was taken in.
    fn take_in_after_pause(&mut self, plan: &mut Plan, window: WindowId) -> bool {
        if self.find_managed(window).is_some()
            || self.adopt_rejected.contains(&window)
            || plan.is_minimized(window)
            || !self.is_tileable(plan, window)
        {
            return false;
        }
        let Some(idx) = self.monitor_index_for(plan, window) else {
            return false;
        };
        if self.floats_on_return(plan, window) {
            return self.adopt_floating(plan, window, idx, false);
        }
        if !self.monitors[idx].active_ws_mut().add(window) {
            return false;
        }
        self.log_added("+resume", plan, window, idx);
        plan.take_in(window);
        self.decorate(plan, window);
        true
    }
}
