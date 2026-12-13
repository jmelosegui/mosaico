//! Window events.

use crate::WindowEvent;

use crate::WindowId;

use super::{Effect, Plan, Tiler};

impl Tiler {
    /// Handles a window event that is not an echo of our own effects.
    pub(super) fn handle_event(&mut self, plan: &mut Plan, event: &WindowEvent) {
        match *event {
            WindowEvent::Created { window } => self.on_created(plan, window),
            WindowEvent::Revealed { window } => self.on_revealed(plan, window),
            WindowEvent::Restored { window } => {
                if self.adopt_rejected.contains(&window) {
                    return;
                }
                if !self.is_tileable(plan, window) {
                    self.adopt_rejected.insert(window);
                    return;
                }
                // The window may already be back, for example when a
                // focus event beat this one during Alt+Tab.
                if self.find_managed(window).is_some() {
                    self.focus_window(plan, window, false);
                    return;
                }
                self.add_and_focus(plan, window);
            }
            WindowEvent::Destroyed { window } => {
                self.adopt_rejected.remove(&window);
                self.opening.remove(&window);
                self.filling.forget(window);
                self.reconnect.forget(window);
                self.hidden_how.forget(window);
                self.undecorate(plan, window);
                self.remove_from_tiling(plan, window, "del", false);
                // After the removal, which notes a floating window as gone
                // away, so a new window given its id does not float.
                self.floats.forget(window);
            }
            WindowEvent::Hidden { window } => {
                // Some applications report a hide while repainting a
                // surface. A real hide, such as closing to the tray,
                // leaves the window invisible.
                if plan.is_visible(window) {
                    crate::log_debug!("hide-ignored {} (still visible)", window);
                    return;
                }
                self.undecorate(plan, window);
                self.remove_from_tiling(plan, window, "hide", false);
            }
            WindowEvent::Minimized { window } => {
                // A minimize reported once the window was restored again
                // leaves it where it is.
                if !plan.is_minimized(window) {
                    crate::log_debug!("min-ignored {} (not minimized)", window);
                    return;
                }
                self.remove_from_tiling(plan, window, "min", true);
            }
            // Nothing in the layout changes until the drag ends, with
            // `Moved`, but the drag of a tiled window is followed, and its
            // window has focus (`drag_border.rs`).
            WindowEvent::MoveStarted { window, start } => {
                self.start_drag(plan, window, &start);
                self.focus_dragged(plan);
            }
            WindowEvent::Moved { window, pointer } => {
                let owed = self.owes_focus(window);
                self.on_moved(plan, window, pointer);
                self.give_owed_focus(plan, window, owed);
            }
            WindowEvent::Focused { window } => {
                self.end_drag_for_focus(plan, window);
                self.restack_preview(plan);
                self.on_focused(plan, window);
            }
            WindowEvent::TitleChanged { window } => {
                // Some applications only become recognizable once their
                // title is set, and never report being created or shown.
                if self.find_managed(window).is_none() {
                    self.try_adopt(plan, window);
                }
            }
            // The pointer rests on a window on screen, on any monitor
            // (#306). Focus is only asked of the system: the report of the
            // window taking it moves the focus, monitor and border with it
            // (`events_focus.rs`), and a system that refuses, as it may
            // while the user works in another window, leaves them with the
            // window that still has the keys.
            WindowEvent::MouseHover { window } => {
                if self.monitor_showing(window).is_some() && self.focused_window != Some(window) {
                    let move_cursor = false;
                    plan.emit(Effect::Focus {
                        window,
                        move_cursor,
                    });
                }
            }
            WindowEvent::LocationChanged { window } => self.on_location_changed(plan, window),
            WindowEvent::DisplayChanged | WindowEvent::WorkAreaChanged => {}
        }
    }

    fn on_location_changed(&mut self, plan: &mut Plan, window: WindowId) {
        self.note_filling(plan, window);
        // A window the user drags is theirs until they drop it: where it
        // is only hides its border, once it has left where it started, and
        // moves the tiles a drop then would move, and the preview of where
        // it would land.
        if self.is_dragged(window) {
            self.drag_reported(plan);
            self.aim_drag(plan);
            self.follow_live(plan);
            self.preview_drop(plan);
            return;
        }
        // Fires on every animation frame, so only react when the focused
        // window enters or leaves maximized state. That catches the
        // title bar buttons, which do not report a move.
        if self.focused_window != Some(window) {
            return;
        }
        let maximized = plan.is_maximized(window);
        // A floating window is the user's to move, so its border follows
        // it on every frame.
        if self.find_floating(window).is_some() {
            self.focused_maximized = maximized;
            self.update_border(plan);
            return;
        }
        if maximized == self.focused_maximized {
            return;
        }
        self.focused_maximized = maximized;
        if !maximized {
            // Back from maximized: retile so the window snaps into its
            // slot before the border reappears around it.
            self.reassign_monitor(plan, window);
        }
        self.update_border(plan);
    }
}
