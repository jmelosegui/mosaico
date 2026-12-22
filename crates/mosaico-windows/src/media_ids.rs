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
    /// The number the last new session got. Numbers are never reused.
    last: u64,
}

impl Ids {
    /// The ids of `apps`, the application user model id of each session in
    /// the order the system lists them. A session listed last time keeps
    /// its id. One that was not gets a number no session had before, and
    /// one that is not listed now is forgotten.
    pub(super) fn assign(&mut self, apps: &[String]) -> Vec<MediaSessionId> {
        let mut before: HashMap<&str, usize> = HashMap::new();
        let mut listed = HashMap::with_capacity(apps.len());
        let assigned = apps
            .iter()
            .map(|app| {
                let count = before.entry(app.as_str()).or_default();
                let key = (app.clone(), *count);
                *count += 1;
                let id = self.known.get(&key).copied().unwrap_or_else(|| {
                    self.last += 1;
                    MediaSessionId::new(self.last)
                });
                listed.insert(key, id);
                id
            })
            .collect();
        self.known = listed;
        assigned
    }
}

#[cfg(test)]
#[path = "media_ids_tests.rs"]
mod tests;
