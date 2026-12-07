//! The reports of where the test's windows are, heard as the daemon hears
//! them and passed on to a window control as the daemon passes them on, so
//! that frames posted in a test go as they would in the daemon.
//!
//! The first call on a thread starts listening, for every window of the
//! test's process: reports come to the thread as it handles its messages.

use std::cell::{Cell, RefCell};

use mosaico_core::WindowId;
use mosaico_core::frames::FrameControl;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_LOCATIONCHANGE, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
};

use crate::window::test_threads::{pump, within_two_seconds};

thread_local! {
    /// Whether this thread listens for reports.
    static LISTENING: Cell<bool> = const { Cell::new(false) };
    /// The windows reported since the reports were last taken, in order.
    static REPORTED: RefCell<Vec<WindowId>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "system" fn note(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if object == OBJID_WINDOW.0 {
        let window = WindowId::from_raw(hwnd.0 as u64);
        REPORTED.with(|reported| reported.borrow_mut().push(window));
    }
}

/// Starts listening on this thread, once. The hook lasts as long as the
/// thread.
fn listen() {
    if LISTENING.with(|listening| listening.replace(true)) {
        return;
    }
    let event = EVENT_OBJECT_LOCATIONCHANGE;
    // SAFETY: GetCurrentProcessId reads this process's id; SetWinEventHook
    // installs an out-of-context hook on this process's windows, whose
    // events come to this thread as it handles its messages.
    unsafe {
        let process = GetCurrentProcessId();
        SetWinEventHook(
            event,
            event,
            None,
            Some(note),
            process,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
    }
}

/// Handles this thread's messages, the reports that came included, and
/// takes what was reported since the last call.
fn take() -> Vec<WindowId> {
    listen();
    // Twice: a window of this thread handles a frame posted to it on the
    // first, and its report comes on the second.
    pump();
    pump();
    REPORTED.with(|reported| std::mem::take(&mut *reported.borrow_mut()))
}

/// Passes on to `control` every report that came since the last call, as
/// the daemon does before it takes a frame step.
pub(crate) fn pass_on(control: &impl FrameControl) {
    for window in take() {
        control.reported(window);
    }
}

/// How many reports of `window` came since the last call. Reports of other
/// windows are dropped.
pub(crate) fn count(window: WindowId) -> usize {
    take().into_iter().filter(|&w| w == window).count()
}

/// Waits up to two seconds for a report of `window`, and passes on to
/// `control` every report that came meanwhile. Says whether one came.
pub(crate) fn pass_on_within(control: &impl FrameControl, window: WindowId) -> bool {
    within_two_seconds(|| {
        let reported = take();
        for &w in &reported {
            control.reported(w);
        }
        reported.contains(&window)
    })
}

/// Passes on to `control` every report that comes, for up to two seconds,
/// until `window` reported everything posted to it and nothing is held
/// back for it, as the daemon does. Says whether it did.
pub(crate) fn catch_up(control: &impl FrameControl, window: WindowId) -> bool {
    within_two_seconds(|| {
        pass_on(control);
        control.caught_up(window)
    })
}
