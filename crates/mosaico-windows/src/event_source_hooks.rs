//! The WinEvent hooks and the callback they share.

use mosaico_core::{Error, Result};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS};

use crate::event;

/// The ranges of event codes hooked, one hook each, first to last.
///
/// - System events, FOREGROUND (0x0003) through MINIMIZEEND (0x0017):
///   EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MOVESIZESTART,
///   EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MINIMIZESTART,
///   EVENT_SYSTEM_MINIMIZEEND.
/// - Object events, CREATE (0x8000) through NAMECHANGE (0x800C):
///   EVENT_OBJECT_CREATE, EVENT_OBJECT_DESTROY, EVENT_OBJECT_SHOW,
///   EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE,
///   EVENT_OBJECT_NAMECHANGE.
/// - EVENT_OBJECT_UNCLOAKED (0x8018) alone, past the object events above
///   and the noisy ones between (value, selection and state changes).
///
/// Targeted ranges instead of one broad one (0x0003 to 0x800C) avoid
/// receiving thousands of irrelevant events in the gap (0x0018 to
/// 0x7FFF) that `translate` would just discard. Under heavy system load
/// this noise can starve the message pump.
pub(crate) const HOOKED: [(u32, u32); 3] = [(0x0003, 0x0017), (0x8000, 0x800C), (0x8018, 0x8018)];

/// The hooks of the event thread. Dropping them unhooks.
pub(super) struct Hooks {
    hooks: Vec<HWINEVENTHOOK>,
}

impl Hooks {
    /// Installs a hook for each range of [`HOOKED`] on the calling
    /// thread, whose message pump then runs the callback.
    pub(super) fn install() -> Result<Self> {
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let hooks = HOOKED
            .iter()
            .map(|&(min, max)| {
                // SAFETY: SetWinEventHook installs an out-of-process event
                // hook. The callback function pointer is valid for the
                // lifetime of the thread. Hooks are unhooked on drop.
                unsafe { SetWinEventHook(min, max, None, Some(win_event_proc), 0, 0, flags) }
            })
            .collect();

        // Dropping removes the hooks that worked when another did not.
        let hooks = Self { hooks };
        if hooks.hooks.iter().any(HWINEVENTHOOK::is_invalid) {
            let reason = "SetWinEventHook failed";
            return Err(Error::platform("set the window event hooks", reason));
        }
        Ok(hooks)
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for &hook in &self.hooks {
            if !hook.is_invalid() {
                // SAFETY: UnhookWinEvent removes a hook that install set
                // on this thread; Hooks cannot leave it.
                unsafe {
                    let _ = UnhookWinEvent(hook);
                }
            }
        }
    }
}

/// The WinEvent callback.
unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if let Some(window_event) = event::translate(event, hwnd, id_object) {
        super::send(crate::drag_facts::read(window_event, hwnd));
    }
}
