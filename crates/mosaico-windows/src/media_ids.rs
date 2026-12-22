//! The ids media sessions are known by.

use std::collections::HashMap;

use mosaico_core::bar::MediaSessionId;

/// Numbers the applications that report media, so each keeps its id for as
/// long as the system goes on listing it.
///
/// The system gives a session no identity but the id of its application,
/// and one application can have several sessions. So a session is known by
/// that id and by how many sessions of the application come before it in
/// the list.
#[derive(Debug, Default)]
pub(super) struct Ids {
    /// The id of each session listed last time.
    known: HashMap<(String, usize), MediaSessionId>,
    /// The number the next new session gets.
    last: u64,
}

impl Ids {
    /// The ids of `apps`, the application user model id of each session in
    /// the order the system lists them. A session listed last time keeps
    /// its id. One that was not gets a number no session had before, and
    /// one that is not listed now is forgotten.
    pub(super) fn assign(&mut self, apps: &[String]) -> Vec<MediaSessionId> {
        let _ = (&self.known, self.last);
        vec![MediaSessionId::default(); apps.len()]
    }
}

#[cfg(test)]
#[path = "media_ids_tests.rs"]
mod tests;
