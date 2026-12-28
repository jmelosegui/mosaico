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
        let mut taken = Vec::new();
        for window in left_alone.into_iter().chain(plan.windows_on_screen()) {
            // Looked at here, it is known to be on screen, as one there
            // at the start is: taken in later, it stays where it is.
            self.found.insert(window);
            if self.take_in_after_pause(plan, window) {
                taken.push(window);
            }
        }
        crate::log_info!(
            "Resumed: took in {} windows opened while paused",
            taken.len()
        );
        let focused = plan.focused();
        if let Some(window) = focused.filter(|w| taken.contains(w)) {
            self.fill_monocle_with(window);
        }
        self.retile_all(plan);
        if let Some(window) = focused
            && self.find_managed(window).is_some()
        {
            self.on_focused(plan, window);
        }
    }

    /// Makes `window`, taken in on resume with focus, the window that
    /// fills its workspace when that is in monocle, as it would be had it
    /// opened while running. Returns whether it did.
    pub(super) fn fill_monocle_with(&mut self, window: WindowId) -> bool {
        let Some((mi, wi)) = self.find_tiled(window) else {
            return false;
        };
        let ws = &mut self.monitors[mi].workspaces[wi];
        if ws.monocle() {
            ws.set_monocle_window(Some(window));
        }
        ws.monocle()
    }

    /// Whether the tiler is paused, so `window` must not be taken in now.
    /// A window not managed yet that the rules would manage is
    /// remembered, to be looked at on resume. Windows the platform rules
    /// out, such as the hidden helpers applications create, are not, so
    /// a long pause does not pile them up.
    pub(super) fn held_by_pause(&mut self, plan: &Plan, window: WindowId) -> bool {
        if !self.pause.on {
            return false;
        }
        if self.find_managed(window).is_none()
            && self.passes_tiling_rules(plan, window)
            && !self.pause.left_alone.contains(&window)
        {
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
