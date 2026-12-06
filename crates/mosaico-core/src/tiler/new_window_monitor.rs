//! The monitor a window being opened goes to.

use super::{Plan, Tiler};

impl Tiler {
    /// Where the user is when a window is opened.
    ///
    /// When the pointer follows focus, every move the user makes takes
    /// the pointer along, and focus the system hands on by itself does
    /// not, so the monitor under the pointer is where the user is. That
    /// is also where a launcher opens, which the window it starts may
    /// follow after the system has handed focus to a window elsewhere.
    /// Otherwise the pointer says nothing, and it is the focused monitor.
    pub(super) fn new_window_monitor(&self, plan: &Plan) -> usize {
        if !self.mouse.follows_focus {
            return self.focused_monitor;
        }
        plan.cursor()
            .and_then(|(x, y)| plan.monitor_at(x, y))
            .and_then(|id| self.monitors.iter().position(|mon| mon.id == id))
            .unwrap_or(self.focused_monitor)
    }
}
