//! The tiler's view of the desktop while changes of show state may be on
//! their way to its windows, as `applier_shows.rs` keeps them, and
//! placements may be on theirs.

use std::collections::HashMap;

use crate::{MonitorId, Rect, WindowControl, WindowId};

use super::super::{Desktop, WindowFacts, WindowIdentity};
use super::Applier;
use super::shows::ShowState;

/// The desktop, where a window with a change of show state on its way is
/// as that change leaves it, whose changes are posted as the window
/// control says, and whose placements on their way are those of the
/// applier it is given, if any. Everything else is the desktop's own
/// answer.
pub(in crate::tiler) struct PostedView<'a> {
    desktop: &'a dyn Desktop,
    control: &'a dyn WindowControl,
    states: &'a HashMap<WindowId, ShowState>,
    applier: Option<&'a Applier>,
}

impl<'a> PostedView<'a> {
    /// `desktop`, changed through `control`, with the show states of
    /// `states`, and no placement on its way.
    pub(super) fn new(
        desktop: &'a dyn Desktop,
        control: &'a dyn WindowControl,
        states: &'a HashMap<WindowId, ShowState>,
    ) -> Self {
        Self {
            desktop,
            control,
            states,
            applier: None,
        }
    }

    /// The view, with the placements `applier` has on their way.
    pub(super) fn placing(self, applier: &'a Applier) -> Self {
        Self {
            applier: Some(applier),
            ..self
        }
    }
}

impl Desktop for PostedView<'_> {
    fn changes_posted(&self, window: WindowId) -> bool {
        self.control.posts_behind(window)
    }

    fn placement_on_its_way(&self, window: WindowId) -> bool {
        (self.applier).is_some_and(|applier| applier.placement_on_its_way(window, self.control))
    }

    fn is_visible(&self, window: WindowId) -> bool {
        match self.states.get(&window) {
            Some(ShowState::Shown) => true,
            Some(ShowState::Hidden) => false,
            _ => self.desktop.is_visible(window),
        }
    }

    fn is_minimized(&self, window: WindowId) -> bool {
        match self.states.get(&window) {
            Some(ShowState::Shown) => false,
            Some(ShowState::Minimized) => true,
            _ => self.desktop.is_minimized(window),
        }
    }

    fn is_maximized(&self, window: WindowId) -> bool {
        self.desktop.is_maximized(window)
    }

    fn rect(&self, window: WindowId) -> Option<Rect> {
        self.desktop.rect(window)
    }

    fn owner(&self, window: WindowId) -> Option<WindowId> {
        self.desktop.owner(window)
    }

    fn identity(&self, window: WindowId) -> Option<WindowIdentity> {
        self.desktop.identity(window)
    }

    fn monitor_of(&self, window: WindowId) -> MonitorId {
        self.desktop.monitor_of(window)
    }

    fn cursor(&self) -> Option<(i32, i32)> {
        self.desktop.cursor()
    }

    fn monitor_at(&self, x: i32, y: i32) -> Option<MonitorId> {
        self.desktop.monitor_at(x, y)
    }

    fn is_desktop(&self, window: WindowId) -> bool {
        self.desktop.is_desktop(window)
    }

    fn focused(&self) -> Option<WindowId> {
        self.desktop.focused()
    }

    /// The desktop's, but for the windows a change on its way hides or
    /// minimizes.
    fn windows_on_screen(&self) -> Vec<WindowId> {
        let mut windows = self.desktop.windows_on_screen();
        windows.retain(|window| {
            !matches!(
                self.states.get(window),
                Some(ShowState::Hidden | ShowState::Minimized)
            )
        });
        windows
    }

    fn candidate(&self, window: WindowId) -> Option<WindowFacts> {
        self.desktop.candidate(window)
    }

    fn facts(&self, window: WindowId) -> Option<WindowFacts> {
        self.desktop.facts(window)
    }

    fn animations_allowed(&self) -> bool {
        self.desktop.animations_allowed()
    }
}

#[cfg(test)]
#[path = "tests/applier_view_tests.rs"]
mod tests;
