//! The hidden window that owns the icon and hears what the user does on
//! it.

use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender};

use mosaico_core::tray::{AddNext, IconPresence, TrayCommand, TrayNotice, TrayState};
use mosaico_core::{Error, Result};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_INFO, NIM_DELETE, NIM_MODIFY,
    NIM_SETVERSION, NOTIFY_ICON_MESSAGE, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DestroyWindow, KillTimer, MSGFLT_ALLOW,
    PostMessageW, SetTimer, WM_APP, WS_EX_TOOLWINDOW,
};
use windows::core::w;

use super::add::add_icon;
use super::class::{CLASS_NAME, TASKBAR_CREATED, register_class};
use super::decode::copy_wide;
use super::icon::Icons;
use crate::error::OrPlatform;

/// The id of the one icon the window owns.
const ICON_ID: u32 = 1;

/// What the shell sends the window about the icon.
pub(super) const WM_TRAY_ICON: u32 = WM_APP + 1;

/// What the watch sends the window when it queued a request.
pub(super) const WM_TRAY_REQUEST: u32 = WM_APP + 2;

/// The timer that asks the shell again for an icon it refused.
pub(super) const RETRY_TIMER: usize = 1;

thread_local! {
    /// The icon of the tray thread, for its window procedure.
    static WINDOW: RefCell<Option<TrayWindow>> = const { RefCell::new(None) };
}

/// What the watch asks of the tray thread.
pub(super) enum Request {
    /// Show this state.
    Update(TrayState),
    /// Show this notice beside the icon.
    Notify(TrayNotice),
}

/// Wakes the tray thread to read its requests, from any thread.
pub(super) struct Waker(usize);

impl Waker {
    pub(super) fn wake(&self) -> Result<()> {
        let hwnd = HWND(self.0 as *mut _);
        // SAFETY: PostMessageW only queues a message for the window; a
        // window that is gone makes it fail, which is reported.
        unsafe { PostMessageW(Some(hwnd), WM_TRAY_REQUEST, WPARAM(0), LPARAM(0)) }
            .or_platform("wake the tray icon")
    }
}

/// The icon and the hidden window it reports to.
pub(super) struct TrayWindow {
    hwnd: HWND,
    pub(super) state: TrayState,
    commands: Sender<TrayCommand>,
    inbox: Receiver<Request>,
    icons: Icons,
    pub(super) presence: IconPresence,
}

impl TrayWindow {
    /// Creates the window, shows the icon for `state` and keeps both for
    /// the calling thread's window procedure, until [`close`].
    pub(super) fn open(
        state: TrayState,
        commands: Sender<TrayCommand>,
        inbox: Receiver<Request>,
    ) -> Result<Waker> {
        register_class()?;
        // SAFETY: Creates a hidden window of the class registered above.
        // WS_EX_TOOLWINDOW: no taskbar entry. No WS_VISIBLE: it stays
        // hidden. Not message-only, so it hears the shell's broadcast.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CLASS_NAME,
                w!("mosaico"),
                Default::default(),
                0,
                0,
                0,
                0,
                None,
                None,
                None,
                None,
            )
        }
        .or_platform("create the tray window")?;
        let mut window = Self {
            hwnd,
            state,
            commands,
            inbox,
            icons: Icons::load(),
            presence: IconPresence::default(),
        };
        // SAFETY: Lets the shell's broadcast through when mosaico runs
        // elevated; the window is the one just created.
        unsafe {
            let taskbar_created = TASKBAR_CREATED.load(Ordering::Relaxed);
            let _ = ChangeWindowMessageFilterEx(hwnd, taskbar_created, MSGFLT_ALLOW, None);
        }
        // A shell that is not ready yet, as at logon, is asked again on a
        // timer until it takes the icon (#272).
        if let Err(e) = window.show() {
            mosaico_core::log_warn!("{e}; asking again until the shell is ready");
        }
        WINDOW.with(|cell| *cell.borrow_mut() = Some(window));
        Ok(Waker(hwnd.0 as usize))
    }

    /// Asks the shell to add the icon, and asks again later while it
    /// refuses.
    pub(super) fn show(&mut self) -> Result<()> {
        let added = self.add();
        let next = self.presence.added(added.is_ok());
        // SAFETY: Both act on this thread's own window. Setting a timer
        // that exists restarts it, and killing one that does not is a
        // harmless failure.
        unsafe {
            match next {
                AddNext::Wait => {
                    let _ = KillTimer(Some(self.hwnd), RETRY_TIMER);
                }
                AddNext::RetryIn(after) => {
                    let ms = u32::try_from(after.as_millis()).unwrap_or(u32::MAX);
                    // Only the shell's next restart adds the icon then.
                    if SetTimer(Some(self.hwnd), RETRY_TIMER, ms, None) == 0 {
                        mosaico_core::log_warn!(
                            "Could not start the timer that asks the shell again for the tray icon"
                        );
                    }
                }
            }
        }
        added
    }

    /// Adds the icon to the notification area.
    fn add(&self) -> Result<()> {
        add_icon(|message, operation| {
            let mut data = self.data();
            if message == NIM_SETVERSION {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            }
            notify_icon(message, &data, operation)
        })
    }

    /// The icon, its tooltip and where it reports, for the current state.
    fn data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: ICON_ID,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_TRAY_ICON,
            hIcon: self.icons.get(self.state.paused),
            ..Default::default()
        };
        copy_wide(&mut data.szTip, &self.state.tooltip());
        data
    }

    /// Carries out what the watch queued, in order.
    pub(super) fn handle_requests(&mut self) {
        while let Ok(request) = self.inbox.try_recv() {
            let done = match request {
                // An icon the shell does not have yet shows the latest
                // state once it is added, and misses the notices before.
                Request::Update(state) if !self.presence.is_shown() => {
                    self.state = state;
                    Ok(())
                }
                Request::Notify(_) if !self.presence.is_shown() => Ok(()),
                Request::Update(state) => {
                    self.state = state;
                    notify_icon(NIM_MODIFY, &self.data(), "update the tray icon")
                }
                Request::Notify(notice) => {
                    let mut data = self.data();
                    data.uFlags |= NIF_INFO;
                    data.dwInfoFlags = NIIF_INFO;
                    copy_wide(&mut data.szInfoTitle, &notice.title);
                    copy_wide(&mut data.szInfo, &notice.body);
                    notify_icon(NIM_MODIFY, &data, "show a tray notification")
                }
            };
            if let Err(e) = done {
                mosaico_core::log_warn!("{e}");
            }
        }
    }

    pub(super) fn send(&self, command: TrayCommand) {
        // A daemon that stopped listening is going away; nothing to do.
        let _ = self.commands.send(command);
    }
}

impl Drop for TrayWindow {
    fn drop(&mut self) {
        let _ = notify_icon(NIM_DELETE, &self.data(), "remove the tray icon");
        // SAFETY: Called on the tray thread, which created the window; a
        // TrayWindow never leaves it.
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// Removes the calling thread's icon and destroys its window.
pub(super) fn close() {
    let window = WINDOW.with(|cell| cell.borrow_mut().take());
    drop(window);
}

/// Runs `f` on the calling thread's icon, unless there is none or it is
/// in use further up the stack.
pub(super) fn with_window<R>(f: impl FnOnce(&mut TrayWindow) -> R) -> Option<R> {
    WINDOW.with(|cell| {
        let mut window = cell.try_borrow_mut().ok()?;
        window.as_mut().map(f)
    })
}

fn notify_icon(
    message: NOTIFY_ICON_MESSAGE,
    data: &NOTIFYICONDATAW,
    operation: &'static str,
) -> Result<()> {
    // SAFETY: The data is a complete NOTIFYICONDATAW whose size field is
    // set and whose window belongs to this thread.
    if unsafe { Shell_NotifyIconW(message, data) }.as_bool() {
        Ok(())
    } else {
        Err(Error::platform(operation, "the shell refused the request"))
    }
}
