//! Adding the icon to the notification area, in the steps the shell
//! takes it in.

use mosaico_core::Result;
use windows::Win32::UI::Shell::{NIM_ADD, NIM_DELETE, NIM_SETVERSION, NOTIFY_ICON_MESSAGE};

/// Adds the icon, then sets it to the version of the messages the window
/// decodes, sending each step to the shell through `notify` with what it
/// is for.
///
/// An icon whose version is refused is removed again, so that a failed
/// add leaves no icon behind: the shell refuses to add an icon it already
/// has, and a retry could never complete the setup.
pub(super) fn add_icon(
    mut notify: impl FnMut(NOTIFY_ICON_MESSAGE, &'static str) -> Result<()>,
) -> Result<()> {
    notify(NIM_ADD, "show the tray icon")?;
    let set_up = notify(NIM_SETVERSION, "set up the tray icon");
    if set_up.is_err() {
        let _ = notify(NIM_DELETE, "remove the tray icon that was not set up");
    }
    set_up
}

#[cfg(test)]
#[path = "add_tests.rs"]
mod tests;
