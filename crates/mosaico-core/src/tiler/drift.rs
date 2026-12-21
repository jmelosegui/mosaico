//! Tiled windows that move themselves out of their slot.
//!
//! An application may put its window somewhere else after the tiler
//! placed it, as a browser restoring the size and place it saved does on
//! a cold start, and then reports where it is. A tiled window found away
//! from its slot that way is put back, at once (#310). One that keeps
//! leaving it is put back [`MAX_PUT_BACK`] times only, until the layout
//! places it again, so a window that insists on its own place is not
//! fought without end.

use std::collections::HashMap;

use crate::motion::MIN_TRAVEL;
use crate::{Rect, WindowId};

use super::bar_states::fills;
use super::{Effect, Plan, Tiler, Timing, Transition};

/// How many times a window that leaves its slot on its own is put back
/// before it is left where it puts itself, until the layout places it.
pub(super) const MAX_PUT_BACK: usize = 3;

/// How far short of its slot, in pixels each way, a window that starts
/// where its slot does may fall and still be in place: a console sizes
/// itself to whole text cells, so it falls short by less than a cell.
const MAX_SHORTFALL: i32 = 64;

/// How many times each tiled window was put back since the layout last
/// placed it.
#[derive(Debug, Default)]
pub(super) struct Drift {
    put_back: HashMap<WindowId, usize>,
}

impl Drift {
    /// Forgets the windows put back: the layout placed `window`, or it is
    /// gone and its id may go to a new window.
    pub(super) fn forget(&mut self, window: WindowId) {
        self.put_back.remove(&window);
    }
}

impl Tiler {
    /// Puts `window` back in its slot when it reported being away from it
    /// on its own: tiled on the workspace on screen, in view, neither
    /// maximized nor filling a monitor, whichever it went to, and with no
    /// placement of the tiler's still on its way to it. Nothing is followed
    /// while the user drags a window, which lays tiles out live, nor while
    /// the tiler is paused, which leaves the desktop to the user.
    ///
    /// A window that starts where its slot starts is in place when it is
    /// larger than its slot, or smaller by less than [`MAX_SHORTFALL`]
    /// pixels each way: a console sizes itself to whole text cells, and
    /// some windows cannot be as small as their slot, so placing them
    /// again would only have them do the same again. One far smaller, as
    /// a browser that goes back to a size it saved, is put back.
    pub(super) fn put_back_drifted(&mut self, plan: &mut Plan, window: WindowId) {
        if self.paused() || self.follows_drag() || plan.placement_on_its_way(window) {
            return;
        }
        let Some((idx, ws)) = self.find_tiled(window) else {
            return;
        };
        let on_screen = ws == self.monitors[idx].active_workspace;
        if !on_screen || !plan.is_visible(window) || plan.is_minimized(window) {
            return;
        }
        let Some(rect) = plan.rect(window) else {
            return;
        };
        let maximized = plan.is_maximized(window);
        if (self.monitors.iter()).any(|mon| fills(mon, maximized, Some(rect))) {
            return;
        }
        let Some(slot) = self.slot_of(idx, window) else {
            return;
        };
        if in_slot(rect, slot) {
            return;
        }
        crate::log_debug!(
            "drift {} at ({},{} {}x{}), its slot on mon {} is ({},{} {}x{})",
            window,
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            idx,
            slot.x,
            slot.y,
            slot.width,
            slot.height
        );
        let count = self.drift.put_back.entry(window).or_default();
        if *count >= MAX_PUT_BACK {
            if *count == MAX_PUT_BACK {
                *count += 1;
                crate::log_warn!(
                    "{} keeps leaving its slot on its own; it is left where it puts itself until the layout places it again",
                    window
                );
            }
            return;
        }
        *count += 1;
        plan.emit(Effect::Place {
            window,
            rect: slot,
            timing: Timing::Now,
            transition: Transition::Snap,
        });
        self.show_border_for(plan, window, slot, idx);
    }
}

/// Whether a window at `rect` is in `slot`: it starts where the slot
/// does, give or take [`MIN_TRAVEL`] pixels each way, and falls short of
/// the slot's size by [`MAX_SHORTFALL`] pixels at most each way. A larger
/// window is left that size: some cannot be as small as their slot.
fn in_slot(rect: Rect, slot: Rect) -> bool {
    (rect.x - slot.x).abs() <= MIN_TRAVEL
        && (rect.y - slot.y).abs() <= MIN_TRAVEL
        && slot.width - rect.width <= MAX_SHORTFALL
        && slot.height - rect.height <= MAX_SHORTFALL
}
