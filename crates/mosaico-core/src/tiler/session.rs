//! Where each window was, so that the next daemon puts it back (#295).
//!
//! A daemon that stops, cleanly or not, takes with it which workspace
//! each window was on: the next one would find every window on the
//! workspace on screen of its monitor. [`Session`] is the record of the
//! workspaces, which the [`TilingManager`](super::TilingManager) keeps up
//! to date in a [`SessionFile`](super::SessionFile) while it runs, and
//! hands to the next daemon's [`Tiler`] as it starts.
//!
//! Window ids may be reused once a window is gone, and are after the
//! system restarts, so each window is recorded with its
//! [`WindowIdentity`], and the record with the boot it was written in.

use std::collections::BTreeMap;
use std::io;

use serde::{Deserialize, Serialize};

use crate::{Error, LayoutKind, MonitorKey, Result, WindowId};

use super::{Desktop, Tiler, WindowIdentity};

/// Version of the text written by [`Session::to_text`].
const FORMAT_VERSION: u32 = 1;

/// The workspaces of every monitor, and the windows on them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Session {
    /// The boot the record was written in, as
    /// [`Enumerator::boot`](super::Enumerator::boot) says.
    pub(super) boot: Option<u64>,
    /// The monitors, left to right.
    pub(super) monitors: Vec<MonitorRecord>,
    /// Who owned each window recorded.
    pub(super) identities: BTreeMap<WindowId, WindowIdentity>,
    /// Which of `monitors` the system found each window on as the record
    /// was written, which may not be its workspace's: one wider than its
    /// slot reaches into the next, and one on its way to another monitor
    /// is still on the first. A window found on another since then was
    /// moved (#299).
    pub(super) seen_on: BTreeMap<WindowId, usize>,
}

/// One monitor of a [`Session`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct MonitorRecord {
    pub(super) key: MonitorKey,
    /// The workspace on screen, counted from 0.
    pub(super) active: usize,
    /// The workspaces with something to put back.
    pub(super) workspaces: Vec<WorkspaceRecord>,
}

/// One workspace of a [`MonitorRecord`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct WorkspaceRecord {
    /// Which workspace, counted from 0.
    pub(super) index: usize,
    /// The tiles, in order.
    pub(super) windows: Vec<WindowId>,
    /// The layout the user picked, when it is not the configured one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) layout: Option<LayoutKind>,
    /// The configured layout it was picked over. A record from before
    /// this was written has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) configured: Option<LayoutKind>,
    /// Whether it is in monocle.
    #[serde(default)]
    pub(super) monocle: bool,
    /// The window monocle shows, if it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) monocle_window: Option<WindowId>,
}

impl WorkspaceRecord {
    /// Whether there is nothing to put back.
    fn is_plain(&self) -> bool {
        self.windows.is_empty() && self.layout.is_none() && !self.monocle
    }
}

impl Tiler {
    /// The workspaces of every monitor, without who owns the windows.
    /// The [`TilingManager`](super::TilingManager) compares it with the
    /// last one it recorded to tell when to write the record again.
    pub(super) fn session_monitors(&self) -> Vec<MonitorRecord> {
        self.monitors
            .iter()
            .map(|mon| MonitorRecord {
                key: mon.key.clone(),
                active: mon.active_workspace,
                workspaces: mon
                    .workspaces
                    .iter()
                    .enumerate()
                    .map(|(index, ws)| {
                        let configured = self.workspace_layouts.get(index).copied();
                        let layout = Some(ws.layout_kind()).filter(|&k| configured != Some(k));
                        (index, ws, layout.and(configured), layout)
                    })
                    .map(|(index, ws, configured, layout)| WorkspaceRecord {
                        index,
                        windows: ws.windows().to_vec(),
                        layout,
                        configured,
                        monocle: ws.monocle(),
                        monocle_window: ws.monocle_window(),
                    })
                    .filter(|ws| !ws.is_plain())
                    .collect(),
            })
            .collect()
    }
}

impl Session {
    /// The record of the workspaces of `tiler`, written in `boot`, with
    /// each window's owner as `desktop` finds it, and the monitor it finds
    /// it on. A window whose owner it does not find is left out.
    pub(super) fn of(tiler: &Tiler, boot: Option<u64>, desktop: &dyn Desktop) -> Self {
        let mut record = Self::new(boot, tiler.session_monitors(), |w| desktop.identity(w));
        let monitor_index = |w| {
            let id = desktop.monitor_of(w);
            tiler.monitors.iter().position(|m| m.id == id)
        };
        record.seen_on = (record.identities.keys())
            .filter_map(|&w| monitor_index(w).map(|index| (w, index)))
            .collect();
        record
    }

    /// The record of `monitors`, written in `boot`, with each window's
    /// owner as `identity` finds it. A window it does not find is left
    /// out.
    fn new(
        boot: Option<u64>,
        mut monitors: Vec<MonitorRecord>,
        identity: impl Fn(WindowId) -> Option<WindowIdentity>,
    ) -> Self {
        let mut identities = BTreeMap::new();
        for ws in monitors.iter_mut().flat_map(|m| m.workspaces.iter_mut()) {
            ws.windows.retain(|&w| match identity(w) {
                Some(who) => {
                    identities.insert(w, who);
                    true
                }
                None => false,
            });
        }
        Self {
            boot,
            monitors,
            identities,
            seen_on: BTreeMap::new(),
        }
    }

    /// Whether the record was written in an earlier boot than `boot`,
    /// when both are known. Ids are handed out again after a restart, so
    /// such a record could put new windows on old workspaces.
    pub(super) fn is_from_another_boot(&self, boot: Option<u64>) -> bool {
        matches!((self.boot, boot), (Some(then), Some(now)) if then != now)
    }

    /// The record as text, to keep it across daemon runs.
    pub fn to_text(&self) -> String {
        let file = FileFormat {
            version: FORMAT_VERSION,
            boot: self.boot,
            monitors: self.monitors.clone(),
            windows: self
                .identities
                .iter()
                .map(|(&window, who)| WindowEntry {
                    window,
                    process: who.process,
                    class: who.class.clone(),
                    monitor: self.seen_on.get(&window).copied(),
                })
                .collect(),
        };
        serde_json::to_string_pretty(&file).unwrap_or_default()
    }

    /// Reads a record written by [`Session::to_text`]. Text that is not
    /// such a record is an [`io::ErrorKind::InvalidData`] error.
    pub fn from_text(text: &str) -> Result<Self> {
        let file: FileFormat = serde_json::from_str(text)
            .map_err(|e| invalid_record(format!("unreadable record: {e}")))?;
        if file.version != FORMAT_VERSION {
            return Err(invalid_record(format!(
                "unknown record version {}",
                file.version
            )));
        }
        let seen_on = (file.windows.iter())
            .filter_map(|e| e.monitor.map(|index| (e.window, index)))
            .collect();
        let identities = file
            .windows
            .into_iter()
            .map(|e| {
                let who = WindowIdentity {
                    process: e.process,
                    class: e.class,
                };
                (e.window, who)
            })
            .collect();
        Ok(Self {
            boot: file.boot,
            monitors: file.monitors,
            identities,
            seen_on,
        })
    }
}

/// A record that cannot be used, saying why.
fn invalid_record(message: String) -> Error {
    io::Error::new(io::ErrorKind::InvalidData, message).into()
}

/// The record as written to disk.
#[derive(Serialize, Deserialize)]
struct FileFormat {
    version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    boot: Option<u64>,
    monitors: Vec<MonitorRecord>,
    windows: Vec<WindowEntry>,
}

#[derive(Serialize, Deserialize)]
struct WindowEntry {
    window: WindowId,
    process: u32,
    class: String,
    /// Which of `monitors` the system found the window on, by index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    monitor: Option<usize>,
}
