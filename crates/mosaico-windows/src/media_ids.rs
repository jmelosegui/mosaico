//! The ids media sessions are known by.

use std::collections::HashMap;

use mosaico_core::bar::MediaSessionId;

/// Numbers the sessions of the applications that report media, so each
/// keeps its id for as long as the system goes on listing it.
///
/// The system gives a session no identity but the id of its application,
/// and one application can have several sessions. So the sessions of an
/// application are told apart by their order in the list, which says
/// nothing once one of them leaves or another comes: the one that stays
/// would take the place of the one that went, and a command still on its
/// way for that one would reach it. So the sessions of an application keep
/// their ids only while there are as many as last time, and all get new
/// ones when the count changes.
///
/// The count says nothing either when one session leaves and another comes
/// in its place between two reads, so the watch forgets every session each
/// time the system says sessions came or went. Ids are stable between such
/// changes, whatever else the sessions do.
#[derive(Debug, Default)]
pub(super) struct Ids {
    /// The ids of the sessions of each application listed last time, in
    /// the order of the list.
    known: HashMap<String, Vec<MediaSessionId>>,
    /// The number the last new session got. Numbers are never reused.
    last: u64,
}

impl Ids {
    /// Forgets every session, as when the system said sessions came or
    /// went. The numbers go on, so none is given twice.
    pub(super) fn forget(&mut self) {
        self.known.clear();
    }

    /// The ids of `apps`, the application user model id of each session in
    /// the order the system lists them. The sessions of an application
    /// listed last time, as many as last time, keep their ids. Any other
    /// gets a number no session had before, and an application that is not
    /// listed now is forgotten.
    pub(super) fn assign(&mut self, apps: &[String]) -> Vec<MediaSessionId> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for app in apps {
            *counts.entry(app).or_default() += 1;
        }
        let mut listed: HashMap<String, Vec<MediaSessionId>> = HashMap::new();
        let mut assigned = Vec::with_capacity(apps.len());
        for app in apps {
            let ids = listed.entry(app.clone()).or_default();
            let kept = (self.known.get(app))
                .filter(|before| before.len() == counts[app.as_str()])
                .map(|before| before[ids.len()]);
            let id = kept.unwrap_or_else(|| {
                self.last += 1;
                MediaSessionId::new(self.last)
            });
            ids.push(id);
            assigned.push(id);
        }
        self.known = listed;
        assigned
    }
}

#[cfg(test)]
#[path = "media_ids_tests.rs"]
mod tests;
