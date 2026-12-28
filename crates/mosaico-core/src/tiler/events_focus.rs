//! The focus event, the one the OS sends most often on its own.

use crate::WindowId;

use super::{Plan, Tiler};

impl Tiler {
    /// Follows a focus change the OS reported.
    ///
    /// Echoes of our own focus changes have already been filtered out
    /// by [`Expectations`](super::Expectations), so this is either the
    /// user picking a window or the OS handing focus on by itself.
    pub(super) fn on_focused(&mut self, plan: &mut Plan, window: WindowId) {
        if let Some((mon_idx, ws_idx)) = self.find_managed(window) {
            if ws_idx != self.monitors[mon_idx].active_workspace {
                // The window is on a workspace that is not on screen,
                // which happens when the user picks it from the taskbar.
                // Switch there so it becomes visible.
                self.bring_into_view(plan, window, (mon_idx, ws_idx));
                return;
            }
            // Followed wherever it is: the OS decides which window has the
            // keys, and the border must say the same.
            crate::log_debug!("focus {} on mon {}", window, mon_idx);
            self.focused_window = Some(window);
            self.focused_monitor = mon_idx;
            self.focused_maximized = plan.is_maximized(window);
            let ws = self.monitors[mon_idx].active_ws();
            if ws.monocle() && ws.monocle_window() != Some(window) {
                self.exit_monocle(plan, mon_idx);
            } else {
                self.update_border(plan);
            }
            // The system brought the window to the front: a tile goes back
            // behind the floating windows of its workspace.
            self.keep_floats_in_front(plan, window);
        } else if let Some(owner) = plan.owner(window)
            && let Some((idx, _)) = self.find_managed(owner)
        {
            // A dialog or property sheet of a managed window got focus.
            // Put the border on its owner so the user can see which
            // application it belongs to.
            self.focused_window = Some(owner);
            self.focused_monitor = idx;
            self.focused_maximized = plan.is_maximized(owner);
            self.update_border(plan);
        } else {
            // Not managed and not owned by anything managed. It may be
            // an application whose creation we never heard about; if it
            // is not tileable (the task switcher, the shell, system
            // dialogs) the border stays where it was.
            self.try_adopt(plan, window);
            // Taken in where it is, it has the focus the system reported.
            // It fills a workspace in monocle, as one taken in with focus
            // does, rather than end the monocle of the window there.
            if self.focused_window != Some(window)
                && let Some((mon_idx, _)) = self.find_managed(window)
            {
                if self.fill_monocle_with(window) {
                    self.apply_layout_on(plan, mon_idx);
                }
                self.on_focused(plan, window);
            }
        }
    }

    /// Switches to the workspace `at` holds `window` on, a monitor and a
    /// workspace out of view, and focuses the window there, leaving
    /// monocle if another window fills that workspace.
    pub(super) fn bring_into_view(
        &mut self,
        plan: &mut Plan,
        window: WindowId,
        (mon_idx, ws_idx): (usize, usize),
    ) {
        self.focused_monitor = mon_idx;
        self.goto_workspace(plan, (ws_idx + 1) as u8);
        self.focus_window(plan, window, true);
        let ws = self.monitors[mon_idx].active_ws();
        if ws.monocle() && ws.monocle_window() != Some(window) {
            self.exit_monocle(plan, mon_idx);
        }
    }
}
