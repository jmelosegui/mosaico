use mosaico_core::WindowEvent;
use mosaico_core::event::DragStart;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_CREATE, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND,
    EVENT_SYSTEM_MOVESIZESTART, SPI_SETWORKAREA, WM_DISPLAYCHANGE, WM_SETTINGCHANGE,
};

/// Object ID indicating the event applies to the window itself,
/// not a child element like a scrollbar or menu item.
const OBJID_WINDOW: i32 = 0;

/// Translates a raw Win32 event into a platform-agnostic `WindowEvent`.
///
/// Returns `None` for events we don't care about (e.g. child object
/// events, or event types not relevant to tiling).
///
/// Most events are filtered to `id_object == OBJID_WINDOW` so we only
/// process top-level window events. However, some applications (notably
/// WPF-based apps like Visual Studio) fire creation and name-change
/// events with non-zero `id_object` for their main window. For those
/// event types we skip the filter and let downstream handlers
/// (`is_tileable`) decide whether the window is real.
///
/// Reports that name no window are dropped first. The mouse pointer
/// reports being shown and changing shape with a null handle, and the
/// relaxed filter would pass those on as window `0x0`.
///
/// The start and the end of a drag come out without what was read with
/// them, which the hook reads as it reports them
/// ([`drag_facts::read`](crate::drag_facts::read)).
pub(crate) fn translate(event: u32, hwnd: HWND, id_object: i32) -> Option<WindowEvent> {
    if hwnd.is_invalid() {
        return None;
    }
    let is_window = id_object == OBJID_WINDOW;
    let window = crate::window::Window::new(hwnd).id();

    match event {
        // Creation / show — relaxed filter for WPF compatibility.
        e if e == EVENT_OBJECT_SHOW || e == EVENT_OBJECT_CREATE => {
            Some(WindowEvent::Created { window })
        }
        // Name change — relaxed filter so WPF windows are discovered
        // when they set their title for the first time.
        e if e == EVENT_OBJECT_NAMECHANGE => Some(WindowEvent::TitleChanged { window }),
        // The remaining events are strict: only top-level windows.
        _ if !is_window => None,
        // A window shown while DWM cloaks it, as Telegram is when opened
        // from the tray, only comes into view when it is uncloaked (#278).
        e if e == EVENT_OBJECT_UNCLOAKED => Some(WindowEvent::Revealed { window }),
        e if e == EVENT_OBJECT_DESTROY => Some(WindowEvent::Destroyed { window }),
        e if e == EVENT_OBJECT_HIDE => Some(WindowEvent::Hidden { window }),
        e if e == EVENT_SYSTEM_FOREGROUND => Some(WindowEvent::Focused { window }),
        e if e == EVENT_SYSTEM_MOVESIZESTART => Some(WindowEvent::MoveStarted {
            window,
            start: DragStart::default(),
        }),
        e if e == EVENT_SYSTEM_MOVESIZEEND => Some(WindowEvent::Moved {
            window,
            pointer: None,
        }),
        e if e == EVENT_SYSTEM_MINIMIZESTART => Some(WindowEvent::Minimized { window }),
        e if e == EVENT_SYSTEM_MINIMIZEEND => Some(WindowEvent::Restored { window }),
        e if e == EVENT_OBJECT_LOCATIONCHANGE => Some(WindowEvent::LocationChanged { window }),
        _ => None,
    }
}

/// Translates a message broadcast to every top-level window into a
/// platform-agnostic `WindowEvent`.
///
/// `WM_DISPLAYCHANGE` reports a monitor change. `WM_SETTINGCHANGE` is
/// sent for every system setting, and only `SPI_SETWORKAREA` (a taskbar
/// shown, hidden, moved or resized) concerns tiling. Everything else
/// returns `None`.
pub(crate) fn translate_broadcast(msg: u32, wparam: usize) -> Option<WindowEvent> {
    if msg == WM_DISPLAYCHANGE {
        Some(WindowEvent::DisplayChanged)
    } else if msg == WM_SETTINGCHANGE && wparam == SPI_SETWORKAREA.0 as usize {
        Some(WindowEvent::WorkAreaChanged)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "event_drag_tests.rs"]
mod drag_tests;
