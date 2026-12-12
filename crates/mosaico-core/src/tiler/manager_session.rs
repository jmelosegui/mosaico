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
        };
        (keeper, previous)
    }

    /// Writes the workspaces of `tiler` when they changed since the last
    /// time, with each window's owner as `platform` finds it.
    pub(super) fn record(&mut self, tiler: &Tiler, platform: &dyn Platform) {
        let monitors = tiler.session_monitors();
        if self.last.as_ref() == Some(&monitors) {
            return;
        }
        let desktop = platform.desktop();
        let record = Session::new(self.boot, monitors.clone(), |w| desktop.identity(w));
        self.file.save(&record);
        self.last = Some(monitors);
    }
}
