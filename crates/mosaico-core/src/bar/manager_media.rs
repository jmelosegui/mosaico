//! Controlling the media the bar shows.

use crate::Result;
use crate::action::Origin;

use super::super::{MediaCommand, MediaControl, NowPlaying, readings};
use super::BarManager;

impl BarManager {
    /// Asks the application the media widget would show to carry out
    /// `command`, through `control`. Does nothing, and succeeds, when
    /// there is none or the application does not take the command. It
    /// works whether or not the bar has a media widget. Fails when the
    /// applications cannot be read or `control` fails.
    ///
    /// When the applications cannot be read, the action asks `control` to
    /// reach media again (`MediaControl::recover`) and does nothing else:
    /// the next one works if that did.
    ///
    /// A click on the bar (`origin` from the pointer) controls what the
    /// widget drew at the last [`update`](Self::update), so it does nothing
    /// when the application chosen now is another one: the widget is about
    /// to be redrawn, and the click was for what it showed. A bar without
    /// an enabled media widget draws nothing to hold the click to, so there
    /// a click goes to the application chosen now, like a hotkey. A hotkey or the
    /// command line goes to the application chosen now.
    pub fn media(
        &self,
        control: &dyn MediaControl,
        command: MediaCommand,
        origin: Origin,
    ) -> Result<()> {
        let sessions = match self.system.media_sessions() {
            Ok(sessions) => sessions,
            Err(e) => {
                control.recover();
                return Err(e);
            }
        };
        match NowPlaying::choose(&sessions) {
            Some(shown) if shown.controls.takes(command) && self.drew(&shown, origin) => {
                control.send(shown.session, command)
            }
            _ => Ok(()),
        }
    }

    /// Whether a command from `origin` may go to `chosen`: always, unless
    /// it comes from the pointer, the bar has a media widget and the widget
    /// drew another application.
    fn drew(&self, chosen: &NowPlaying, origin: Origin) -> bool {
        !origin.from_pointer()
            || !readings::shows_media(&self.config)
            || self
                .shown_media
                .as_ref()
                .is_some_and(|drawn| drawn.session == chosen.session)
    }

    /// Says whether the applications reporting media now differ in what
    /// the media widget shows from what it showed at the last
    /// [`update`](Self::update), so the daemon only redraws the bars when
    /// they do. False, without reading anything, while no bar is on screen
    /// or no enabled media widget is configured. A failed read counts as
    /// nothing shown.
    pub fn media_changed(&self) -> bool {
        if self.bars.is_empty() || !readings::shows_media(&self.config) {
            return false;
        }
        let sessions = self.system.media_sessions().unwrap_or_default();
        NowPlaying::choose(&sessions) != self.shown_media
    }
}

#[cfg(test)]
#[path = "tests/manager_media_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/manager_media_changed_tests.rs"]
mod changed_tests;
