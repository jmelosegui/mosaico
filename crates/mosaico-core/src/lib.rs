#![deny(missing_docs)]

//! Platform-agnostic core types and traits for Mosaico.

/// User-triggerable actions (focus, move, workspace switch).
pub mod action;
/// What the status bar shows, and the contracts that put it on screen.
pub mod bar;
/// Downloading the community window rules.
pub mod community_rules;
/// Configuration loading and types.
pub mod config;
/// What the daemon loop runs, and when.
pub mod daemon;
/// The contract for drawing borders and corners on windows.
pub mod decoration;
/// What changed on the desktop, as clients that subscribe see it.
pub mod desktop_events;
/// The error type shared by core and the platform contracts.
pub mod error;
/// Window events, and the sources that report them.
pub mod event;
/// Moving windows through the frames of their transitions.
pub mod frames;
/// The ways a platform can hide windows, and what each one reports.
pub mod hiding;
/// Hotkeys: key names, and the contract for claiming them.
pub mod hotkey;
/// Fetching files from web servers.
pub mod http;
/// Opaque window and monitor ids.
pub mod id;
/// Which daemon instance a process belongs to.
pub mod instance;
/// Inter-process communication protocol types.
pub mod ipc;
/// Tiling layout trait and implementations.
pub mod layout;
/// Starting and stopping a daemon around its loop.
pub mod lifecycle;
/// Logging configuration and helpers.
pub mod log;
/// Platform-agnostic monitor identity and matching.
pub mod monitor;
/// Window transitions: how windows move to their new place over time.
pub mod motion;
/// PID file management for the daemon.
pub mod pid;
/// Axis-aligned rectangle type.
pub mod rect;
/// What the daemon reports about its state, for `debug state`.
pub mod snapshot;
/// Spatial direction helpers.
pub mod spatial;
/// OS services mosaico uses: process setup, processes, the single instance
/// locks, Ctrl+C, opening files and start at login.
pub mod system;
/// The tiling state machine.
pub mod tiler;
/// The icon in the notification area, and the contract for showing it.
pub mod tray;
/// Finding newer releases of mosaico and installing them.
pub mod update;
/// Where the platform keeps the user's config and data.
pub mod user_dirs;
/// Build-time version information.
pub mod version;
/// Waiting for the files in a directory to change.
pub mod watch;
/// The contract for changing windows through the platform.
pub mod window;
/// Workspace state and operations.
pub mod workspace;

pub use action::{Action, Direction};
pub use config::{BarConfig, Config};
pub use decoration::Decorations;
pub use error::{Error, Result};
pub use event::WindowEvent;
pub use hiding::{HidingEvents, HidingSupport};
pub use id::{MonitorId, WindowId};
pub use instance::Instance;
pub use ipc::{Command, Response};
pub use layout::{
    BspLayout, ColumnsLayout, Layout, LayoutKind, MinSize, RowsLayout, ThreeColumnLayout,
    VerticalStackLayout,
};
pub use monitor::{EdidIdentity, Monitor, MonitorKey, match_monitors, pnp_manufacturer};
pub use rect::Rect;
pub use window::WindowControl;
pub use workspace::Workspace;
