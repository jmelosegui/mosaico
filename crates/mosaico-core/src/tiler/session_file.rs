//! Keeps the record of the workspaces on disk (#295).
//!
//! A daemon that stops, cleanly or not, leaves it for the next one, which
//! puts each window back on its workspace. It lives in the instance's
//! data directory, beside the record of hidden windows
//! ([`HiddenFile::session`](super::HiddenFile)).

use std::fs;
use std::path::PathBuf;

use super::Session;
use super::hidden_file::write_record;

/// Where the record of the workspaces is kept.
pub struct SessionFile {
    path: PathBuf,
}

impl SessionFile {
    /// The record at `path`.
    pub(crate) fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Reads the record a previous daemon left, or `None` when there is
    /// none. An unreadable one is logged and left unused.
    pub(crate) fn load(&self) -> Option<Session> {
        let text = fs::read_to_string(&self.path).ok()?;
        Session::from_text(&text)
            .map_err(|e| crate::log_warn!("ignoring {}: {e}", self.path.display()))
            .ok()
    }

    /// Writes the record over the previous one, and says whether it did.
    pub(crate) fn save(&self, record: &Session) -> bool {
        write_record(&self.path, &record.to_text())
    }
}
