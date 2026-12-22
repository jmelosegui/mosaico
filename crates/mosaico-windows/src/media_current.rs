//! Which session is the current one.

/// A session the system lists, as far as telling it from the others goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Listing {
    /// The user model id of its application.
    pub(super) app: String,
    /// Its title and artist.
    pub(super) text: (String, String),
}

/// The session the system takes as the current one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Current {
    /// The user model id of its application.
    pub(super) app: String,
    /// Its title and artist, when they could be read.
    pub(super) text: Option<(String, String)>,
}

/// The index in `listed` of the session that is the current one, if any.
pub(super) fn current_of(listed: &[Listing], current: Option<&Current>) -> Option<usize> {
    let _ = (listed, current);
    None
}

#[cfg(test)]
#[path = "media_current_tests.rs"]
mod tests;
