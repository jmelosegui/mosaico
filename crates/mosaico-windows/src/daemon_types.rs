use std::sync::mpsc;

use mosaico_core::Action;
use mosaico_core::bar::{BarId, PointerEvent};
use mosaico_core::config::ConfigReload;
use mosaico_core::daemon::FrameToken;
use mosaico_core::ipc::{Command, Response};
use mosaico_core::tray::TrayCommand;

/// Internal message type for the main daemon thread.
pub(super) enum DaemonMsg {
    /// A window event from the event loop.
    Event(mosaico_core::WindowEvent),
    /// A display frame from the frame pacer, while windows move. No other
    /// is sent until the token is dropped, which the loop does as it takes
    /// the frame out of the queue.
    Frame(FrameToken),
    /// A user action from hotkeys or IPC.
    Action(Action),
    /// A press of the launch binding at this position, from hotkeys.
    Launch(usize),
    /// What the pointer did on a bar, from the bar's window procedure.
    BarPointer(BarId, PointerEvent),
    /// A CLI command with a callback to send the response.
    Command(Command, ResponseSender),
    /// What the user picked on the tray icon.
    Tray(TrayCommand),
    /// A validated config reload from the file watcher.
    Reload(Box<ConfigReload>),
    /// 1-second tick for refreshing bar system widgets.
    Tick,
    /// What the media applications report changed, so the bars redraw if
    /// that changes what the media widget shows.
    MediaChanged,
    /// The IPC listener died, so the daemon can no longer be controlled.
    IpcFailed,
}

/// Sends a response back to the IPC thread for the connected client.
pub(super) type ResponseSender = mpsc::Sender<Response>;
