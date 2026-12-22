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
    pub fn media(
        &self,
        control: &dyn MediaControl,
        command: MediaCommand,
        _origin: Origin,
    ) -> Result<()> {
        let sessions = self.system.media_sessions()?;
        match NowPlaying::choose(&sessions) {
            Some(shown) if shown.controls.takes(command) => control.send(shown.session, command),
            _ => Ok(()),
        }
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
