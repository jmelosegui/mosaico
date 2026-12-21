//! The CLI to daemon protocol: messages, framing and transport.
//!
//! Every request is one JSON object holding the protocol version and the
//! command, for example `{"version":3,"command":"Stop"}`. Every reply is
//! a [`Response`]. Both travel as one line each, see [`framing`].

mod error;
pub mod framing;
mod request;
mod response;
mod subscribers;
mod subscription;
mod transport;

use serde::{Deserialize, Serialize};

use crate::Action;
use crate::desktop_events::EventKind;
use crate::tiler::Order;

pub use crate::snapshot::{DesktopSnapshot, MonitorSnapshot, WindowSnapshot, WorkspaceSnapshot};
pub use error::IpcError;
pub use framing::{MAX_MESSAGE_BYTES, read_message, write_message};
pub use request::{Request, decode_request};
pub use response::{DaemonStatus, ErrorCode, Response, ResponseStatus};
pub use subscribers::{QUEUE_LENGTH, SUBSCRIBER_WRITE_TIMEOUT, Subscribers};
pub use subscription::{EventStream, Subscribed, Subscription, subscribe};
pub use transport::{
    IpcClient, IpcConnection, IpcServer, IpcStream, REPLY_TIMEOUT, REQUEST_TIMEOUT, Served, serve,
    serve_with_subscriptions, serve_with_timeout,
};

/// Version of the request and reply format.
///
/// Bump it whenever a change would make one side misread the other: a
/// new command, a renamed field, a different payload. The daemon refuses
/// requests from another version, except [`Command::Stop`], so a mismatched
/// daemon can always be stopped and restarted. Version 2 added the
/// `goto-workspace-next` and `goto-workspace-prev` actions. Version 3
/// added [`Command::State`], [`Command::Subscribe`] and [`Command::Order`].
pub const PROTOCOL_VERSION: u32 = 3;

/// The mosaico release this build belongs to, reported by the daemon so
/// the CLI can name the version that needs restarting.
pub const DAEMON_VERSION: &str = env!("CARGO_PKG_VERSION");

/// A command sent from the CLI to the daemon.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "command")]
pub enum Command {
    /// Request the daemon to stop.
    Stop,
    /// Request the daemon's current status.
    Status,
    /// Execute a tiling action (focus, swap, retile, etc.).
    Action {
        /// The action to execute.
        action: Action,
    },
    /// Dump the daemon's internal workspace state for debugging. The
    /// reply carries it as text in `message`, which `debug state` prints,
    /// and as a [`DesktopSnapshot`] in `data`, for programs.
    Inspect,
    /// Pause mosaico, as [`Action::TogglePause`](crate::Action::TogglePause)
    /// does when it is running. The name is kept for older clients.
    PauseHotkeys,
    /// Resume mosaico, as [`Action::TogglePause`](crate::Action::TogglePause)
    /// does when it is paused. The name is kept for older clients.
    UnpauseHotkeys,
    /// The desktop as data: a [`DesktopSnapshot`] in `data`.
    State,
    /// Keep the connection open and send desktop events on it. The reply
    /// carries the desktop as a [`DesktopSnapshot`] in `data`; each line
    /// after it is one [`DesktopEvent`](crate::desktop_events::DesktopEvent)
    /// that changed it, until either side closes the connection.
    Subscribe {
        /// The kinds to send; every kind when empty.
        #[serde(default)]
        events: Vec<EventKind>,
    },
    /// Do something to the window, monitor or workspace the order names.
    /// Answered with [`ErrorCode::NotFound`] when it names one the daemon
    /// does not have.
    Order {
        /// What to do.
        order: Order,
    },
}

/// The name of every [`Command`], as it travels in a request's `command`
/// field.
///
/// When a request does not decode, the daemon looks its name up here to
/// tell a command it does not know from one it knows but cannot read.
/// Keep it in step with `Command`; a test compares it with the names
/// serde reports and fails when they disagree.
const COMMAND_NAMES: &[&str] = &[
    "Stop",
    "Status",
    "Action",
    "Inspect",
    "PauseHotkeys",
    "UnpauseHotkeys",
    "State",
    "Subscribe",
    "Order",
];
