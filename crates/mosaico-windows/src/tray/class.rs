//! The class of the hidden window, and its window procedure: what the
//! shell and the watch send the icon.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

use mosaico_core::tray::TrayCommand;
use mosaico_core::{Error, Result};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, RegisterClassW, RegisterWindowMessageW, WM_TIMER, WNDCLASSW,
};
use windows::core::{PCWSTR, w};

use super::decode::{Click, click};
use super::menu;
use super::window::{RETRY_TIMER, TrayWindow, WM_TRAY_ICON, WM_TRAY_REQUEST, with_window};

/// The name of the hidden window's class.
pub(super) const CLASS_NAME: PCWSTR = w!("MosaicoTray");

/// Whether this process registered the class, so that an icon shown
/// again reuses it.
static REGISTERED: Mutex<bool> = Mutex::new(false);

/// The message the shell broadcasts when it starts, after which every
/// icon has to be added again. Zero until the class is registered.
pub(super) static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// Registers the hidden window's class, once per process.
pub(super) fn register_class() -> Result<()> {
    let mut registered = REGISTERED.lock().unwrap_or_else(PoisonError::into_inner);
    if *registered {
        return Ok(());
    }
    // SAFETY: RegisterWindowMessageW takes a static string and returns
    // the same id to every caller in the session.
    let taskbar_created = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
    TASKBAR_CREATED.store(taskbar_created, Ordering::Relaxed);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(tray_proc),
        lpszClassName: CLASS_NAME,
        ..Default::default()
    };
    // SAFETY: RegisterClassW copies the class description, whose name is
    // a static string and whose window procedure is a static function.
    if unsafe { RegisterClassW(&wc) } == 0 {
        return Err(Error::platform(
            "register the tray window class",
            windows::core::Error::from_win32(),
        ));
    }
    *registered = true;
    Ok(())
}

/// WNDPROC for the hidden window.
unsafe extern "system" fn tray_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_ICON => {
            match click(wparam.0, lparam.0) {
                Some(Click::Default) => {
                    with_window(|window| window.send(TrayCommand::DEFAULT));
                }
                Some(Click::Menu(x, y)) => {
                    // The menu runs a loop of its own, so the icon is not
                    // held while it is open.
                    let items = with_window(|window| window.state.menu());
                    let picked = items.and_then(|items| menu::pick(hwnd, &items, x, y));
                    if let Some(command) = picked {
                        with_window(|window| window.send(command));
                    }
                }
                None => {}
            }
            return LRESULT(0);
        }
        WM_TRAY_REQUEST => {
            with_window(TrayWindow::handle_requests);
            return LRESULT(0);
        }
        WM_TIMER if wparam.0 == RETRY_TIMER => {
            if let Some(Err(e)) = with_window(TrayWindow::show) {
                mosaico_core::log_debug!("{e}; asking again");
            }
            return LRESULT(0);
        }
        _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            let shown = with_window(|window| {
                window.presence.shell_restarted();
                window.show()
            });
            if let Some(Err(e)) = shown {
                mosaico_core::log_warn!("The shell restarted, but {e}; asking again");
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY: DefWindowProcW is the default message handler for
    // messages not handled above. Required by the WNDPROC contract.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
