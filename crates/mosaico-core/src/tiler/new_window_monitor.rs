//! The monitor a window being opened goes to.

use crate::Rect;

use super::{MonitorState, Plan, Tiler};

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
            .and_then(|(x, y)| nearest_monitor(&self.monitors, x, y))
            .unwrap_or(self.focused_monitor)
    }
}

/// The monitor whose work area is nearest the point, so that a point on
/// a taskbar, outside every work area, counts for the monitor it is on.
fn nearest_monitor(monitors: &[MonitorState], x: i32, y: i32) -> Option<usize> {
    monitors
        .iter()
        .enumerate()
        .min_by_key(|(_, mon)| distance(&mon.os_work_area, x, y))
        .map(|(idx, _)| idx)
}

/// How far the point is from `area`, squared; zero inside it.
fn distance(area: &Rect, x: i32, y: i32) -> i64 {
    let gap = |p: i32, start: i32, len: i32| {
        let end = start + len - 1;
        i64::from((start - p).max(p - end).max(0))
    };
    let (dx, dy) = (gap(x, area.x, area.width), gap(y, area.y, area.height));
    dx * dx + dy * dy
}
