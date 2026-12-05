//! Adding the icon to the notification area, in the steps the shell
//! takes it in.

use mosaico_core::Result;
use windows::Win32::UI::Shell::{NIM_ADD, NIM_SETVERSION, NOTIFY_ICON_MESSAGE};

/// Adds the icon, then sets it to the version of the messages the window
/// decodes, sending each step to the shell through `notify` with what it
/// is for.
pub(super) fn add_icon(
    mut notify: impl FnMut(NOTIFY_ICON_MESSAGE, &'static str) -> Result<()>,
) -> Result<()> {
    notify(NIM_ADD, "show the tray icon")?;
    notify(NIM_SETVERSION, "set up the tray icon")
}

#[cfg(test)]
#[path = "add_tests.rs"]
mod tests;
