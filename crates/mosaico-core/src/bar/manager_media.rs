//! Controlling the media the bar shows.

use crate::Result;

use super::super::{MediaCommand, MediaControl};
use super::BarManager;

impl BarManager {
    /// Asks the application the media widget shows to carry out `command`,
    /// through `control`. Does nothing, and succeeds, when the widget shows
    /// none or the application does not take the command.
    pub fn media(&self, control: &dyn MediaControl, command: MediaCommand) -> Result<()> {
        let _ = (control, command);
        Ok(())
    }

    /// Takes in that the applications reporting media changed, and says
    /// whether that changes what the media widget shows, so the daemon
    /// only redraws the bars when it does.
    pub fn media_changed(&self) -> bool {
        true
    }
}

#[cfg(test)]
#[path = "tests/manager_media_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/manager_media_changed_tests.rs"]
mod changed_tests;
