//! Where the mouse pointer is.

use mosaico_core::{Error, Result};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

/// Where the pointer is, in desktop coordinates, with `GetCursorPos`.
///
/// `GetCursorPos` fails while another desktop takes the input, such as
/// the lock screen or an elevation prompt.
pub(crate) fn position() -> Result<(i32, i32)> {
    let mut point = POINT::default();
    // SAFETY: GetCursorPos writes the cursor position into a stack
    // allocated POINT and changes nothing.
    unsafe { GetCursorPos(&mut point) }
        .map_err(|e| Error::platform("read the pointer position", e))?;
    Ok((point.x, point.y))
}
