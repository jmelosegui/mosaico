//! The record of the workspaces, read as the manager starts and written
//! whenever they change (#295).

use super::super::session::{MonitorRecord, Session};
use super::super::{Platform, SessionFile, Tiler};

/// Keeps the record of the workspaces up to date on disk.
pub(super) struct SessionKeeper {
    file: SessionFile,
    /// The boot the record is written in.
    boot: Option<u64>,
    /// The workspaces last written, to write them only when they change.
    last: Option<Vec<MonitorRecord>>,
    /// How many of their windows the last write held: fewer than they
    /// have when the owner of some could not be read.
    written: usize,
}

impl SessionKeeper {
    /// Reads the record a previous daemon left in `file`, unless it was
    /// written before the system restarted, and keeps the next one there.
    pub(super) fn open(file: SessionFile, platform: &dyn Platform) -> (Self, Option<Session>) {
        let boot = platform.enumerator().boot();
        let previous = file.load().filter(|record| {
            let stale = record.is_from_another_boot(boot);
            if stale {
                crate::log_info!("ignoring the workspaces recorded before the system restarted");
            }
            !stale
        });
        let keeper = Self {
            file,
            boot,
            last: None,
            written: 0,
        };
        (keeper, previous)
    }

    /// Writes the workspaces of `tiler` when they changed since the last
    /// write, with each window's owner as `platform` finds it. A write that
    /// failed is tried again at the next call, and one that left out a
    /// window whose owner could not be read once more owners can be.
    pub(super) fn record(&mut self, tiler: &Tiler, platform: &dyn Platform) {
        let monitors = tiler.session_monitors();
        let unchanged = self.last.as_ref() == Some(&monitors);
        if unchanged && self.written == window_count(&monitors) {
            return;
        }
        let desktop = platform.desktop();
        let record = Session::new(self.boot, monitors.clone(), |w| desktop.identity(w));
        let found = window_count(&record.monitors);
        if unchanged && found <= self.written {
            return;
        }
        if self.file.save(&record) {
            self.last = Some(monitors);
            self.written = found;
        }
    }
}

/// How many windows the workspaces of `monitors` hold.
fn window_count(monitors: &[MonitorRecord]) -> usize {
    let workspaces = monitors.iter().flat_map(|m| &m.workspaces);
    workspaces.map(|ws| ws.windows.len()).sum()
}
