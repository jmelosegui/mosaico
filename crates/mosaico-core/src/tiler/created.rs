//! Windows that were just created: moved toward their slot before they
//! are shown, or taken in at once when they already are.

use crate::WindowId;

use super::{Effect, Plan, Tiler};

/// Whether a window that exists but has not been shown yet should be
/// moved into the slot it is going to occupy.
///
/// Monocle workspaces are included: `pre_place` asks `monocle_rect` for
/// them, so the destination is right either way.
pub(super) fn should_pre_place(tracked: bool, passes_rules: bool) -> bool {
    !tracked && passes_rules
}

impl Tiler {
    pub(super) fn on_created(&mut self, plan: &mut Plan, window: WindowId) {
        // Paused, a new window stays where it opens, until the resume.
        if self.held_by_pause(plan, window) {
            return;
        }
        if self.find_managed(window).is_none() {
            self.opening.insert(window);
        }
        if !plan.is_visible(window) {
            // Created but not shown yet. Moving it now usually gets it
            // into place before it is shown, instead of wherever the
            // system put it. It is not adopted: applications create many
            // hidden helper windows that are never shown, and those must
            // not reflow the layout. Adoption happens on the show event.
            // A window the rules float is centered once it is shown, where
            // its size is known, and is not moved toward a slot.
            if should_pre_place(
                self.find_managed(window).is_some(),
                self.passes_tiling_rules(plan, window) && !self.rules_float(plan, window),
            ) {
                self.pre_place(plan, window);
            }
            return;
        }
        // Visible by the time its creation is handled: created visible,
        // or shown since. It may be on screen where the system put it,
        // so it is adopted straight away and moved before anything else
        // on the monitor, without waiting for its application. No way of
        // hiding another application's window was found to take effect
        // before that move lands, and where one did, activating the
        // window undid it. See #28.
        if !self.is_tileable(plan, window) {
            return;
        }
        // Applications built on some UI frameworks report a show for
        // child elements under the parent window. Without this the
        // window would be added to every workspace active at the time.
        if self.find_managed(window).is_some() {
            return;
        }
        self.add_and_focus(plan, window);
    }

    /// Takes in a window that came into view without being shown again.
    ///
    /// One whose show was reported while it was out of view is a window
    /// being opened, and `adopt_revealed` opens it on the focused monitor, as
    /// Telegram is when opened from the tray (#278). Any other was open
    /// already: it is taken in where it is, without focus. A minimized
    /// window, such as one the tiler dropped and showed again, is left
    /// alone.
    ///
    /// A managed window on a workspace out of view that is in view now,
    /// shown, not minimized and not kept out of view by the system,
    /// brought itself there, as a browser does when a link is opened from
    /// another application, and the system kept focus from it: its
    /// workspace is brought into view, as when it gets focus. Any other
    /// managed window is left alone, such as one a workspace switch showed
    /// and hid again, whatever the hiding strategy, before its reveal was
    /// reported.
    pub(super) fn on_revealed(&mut self, plan: &mut Plan, window: WindowId) {
        if let Some((mon_idx, ws_idx)) = self.find_managed(window) {
            let out_of_view = ws_idx != self.monitors[mon_idx].active_workspace;
            if out_of_view && in_view_now(plan, window) {
                crate::log_info!(
                    "{} revealed on workspace {} out of view",
                    window,
                    ws_idx + 1
                );
                self.bring_into_view(plan, window, (mon_idx, ws_idx));
            }
            return;
        }
        if plan.is_minimized(window) {
            return;
        }
        self.adopt_revealed(plan, window);
    }

    /// Moves a window that has been created but not shown yet into the
    /// slot it would get, so it is usually in place once it is shown.
    ///
    /// Nothing is adopted and the workspace is left exactly as it was:
    /// the destination comes from asking the layout where the window
    /// would go, and only that window is moved. It is taken over for
    /// real when it is shown.
    pub(super) fn pre_place(&mut self, plan: &mut Plan, window: WindowId) {
        let idx = self.new_window_monitor(plan);
        self.learn_min_size(plan, window);
        let Some(state) = self.monitors.get(idx) else {
            return;
        };

        let rect = if state.active_ws().monocle() {
            // A window adopted onto a monocle workspace becomes the
            // monocle target, which always fills the work area.
            self.monocle_rect(idx)
        } else {
            if !self.monitors[idx].active_ws_mut().add(window) {
                return;
            }
            let positions = self.compute_positions(idx);
            self.monitors[idx].active_ws_mut().remove(window);
            let Some((_, rect)) = positions.into_iter().find(|(w, _)| *w == window) else {
                return;
            };
            rect
        };
        crate::log_debug!(
            "~pre {} to mon {} ({},{} {}x{}) before it is shown",
            window,
            idx,
            rect.x,
            rect.y,
            rect.width,
            rect.height
        );
        plan.emit(Effect::PrePlace { window, rect });
    }
}

/// Whether `window` is in view now: shown, not minimized, and not kept
/// out of view by the system.
fn in_view_now(plan: &Plan, window: WindowId) -> bool {
    plan.is_visible(window) && !plan.is_minimized(window) && plan.candidate(window).is_some()
}
