//! What a [`FakePlatform`] answers about the desktop: the queries the
//! tiler asks while it decides, and the lists of windows and monitors.

use crate::{Error, MinSize, MonitorId, Rect, Result, WindowId};

use super::super::super::{
    Desktop, Display, Enumerator, WindowDetails, WindowFacts, WindowIdentity,
};
use super::FakePlatform;

impl Desktop for FakePlatform {
    fn is_visible(&self, window: WindowId) -> bool {
        self.shared.desktop.borrow().is_visible(window)
    }

    fn is_minimized(&self, window: WindowId) -> bool {
        self.shared.desktop.borrow().is_minimized(window)
    }

    fn is_maximized(&self, window: WindowId) -> bool {
        self.shared.desktop.borrow().is_maximized(window)
    }

    fn rect(&self, window: WindowId) -> Option<Rect> {
        self.shared.desktop.borrow().rect(window)
    }

    fn owner(&self, window: WindowId) -> Option<WindowId> {
        self.shared.desktop.borrow().owner(window)
    }

    fn identity(&self, window: WindowId) -> Option<WindowIdentity> {
        self.shared.desktop.borrow().identity(window)
    }

    fn monitor_of(&self, window: WindowId) -> MonitorId {
        self.shared.desktop.borrow().monitor_of(window)
    }

    fn cursor(&self) -> Option<(i32, i32)> {
        self.shared.desktop.borrow().cursor()
    }

    /// The one of the displays, side by side as [`displays`](super::super::displays)
    /// lays them out, the point is on or nearest.
    fn monitor_at(&self, x: i32, _y: i32) -> Option<MonitorId> {
        let displays = self.shared.displays.borrow();
        let last = displays.len().checked_sub(1)?;
        let index = usize::try_from(x / super::super::MON_W)
            .unwrap_or(0)
            .min(last);
        Some(displays[index].id)
    }

    fn is_desktop(&self, window: WindowId) -> bool {
        window == crate::id::wid(super::DESKTOP)
    }

    fn focused(&self) -> Option<WindowId> {
        self.shared.desktop.borrow().focused
    }

    fn windows_on_screen(&self) -> Vec<WindowId> {
        self.shared.desktop.borrow().windows_on_screen()
    }

    fn candidate(&self, window: WindowId) -> Option<WindowFacts> {
        self.shared.desktop.borrow().candidate(window)
    }

    fn facts(&self, window: WindowId) -> Option<WindowFacts> {
        self.shared.desktop.borrow().facts(window)
    }

    fn animations_allowed(&self) -> bool {
        self.shared.desktop.borrow().animations_allowed()
    }

    fn min_size(&self, window: WindowId) -> Option<MinSize> {
        self.shared.desktop.borrow().min_size(window)
    }
}

impl Enumerator for FakePlatform {
    /// The windows that are shown and not minimized, in id order.
    fn windows(&self) -> Result<Vec<WindowId>> {
        let desktop = self.shared.desktop.borrow();
        let mut windows: Vec<WindowId> = desktop
            .windows
            .iter()
            .filter(|(_, w)| w.visible && !w.minimized)
            .map(|(&id, _)| id)
            .collect();
        windows.sort();
        Ok(windows)
    }

    fn connected_monitors(&self) -> Result<Vec<Display>> {
        if self.shared.monitors_fail.get() {
            return Err(Error::platform(
                "list monitors",
                "the fake was told to fail",
            ));
        }
        Ok(self.shared.displays.borrow().clone())
    }

    fn details(&self, window: WindowId) -> WindowDetails {
        let desktop = self.shared.desktop.borrow();
        let found = desktop.windows.get(&window);
        WindowDetails {
            facts: found.and_then(|w| w.facts.clone()).unwrap_or_default(),
            rect: found.map(|w| w.rect),
            minimized: found.is_some_and(|w| w.minimized),
            maximized: found.is_some_and(|w| w.maximized),
            monitor: desktop.monitor_of(window),
            frame: None,
        }
    }

    fn boot(&self) -> Option<u64> {
        self.shared.boot.get()
    }
}

#[path = "fake_platform_desktop_tests.rs"]
mod tests;
