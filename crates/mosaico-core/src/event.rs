//! What happens to windows and displays, as the tiler hears of it.
//!
//! An [`EventSource`](crate::event::EventSource) reports what the
//! platform observes, and
//! [`FocusFollowsMouse`](crate::event::FocusFollowsMouse) has the
//! platform give focus to the window the pointer rests on.

mod drag;
mod focus_follows_mouse;
mod naming;
mod pointer_focus;
mod source;
mod window_event;

pub use drag::{DragStart, Edges, Grab};
pub use focus_follows_mouse::{FOCUS_DELAY, FocusFollowsMouse};
pub use pointer_focus::{PointerFocus, PointerFocusFile, SavedFocus};

#[cfg(test)]
#[path = "event/tests/focus_follows_mouse_tests.rs"]
mod focus_follows_mouse_tests;

#[cfg(test)]
#[path = "event/tests/focus_follows_mouse_failure_tests.rs"]
mod focus_follows_mouse_failure_tests;
pub use source::{EventSource, EventWatch};
pub use window_event::WindowEvent;
