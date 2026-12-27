//! Which session is the current one.

/// A session the system lists, as far as telling it from the others goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Listing {
    /// Which application it is, as the platform names it.
    pub(super) app: String,
    /// Its title and artist.
    pub(super) text: (String, String),
}

/// The session the system takes as the current one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Current {
    /// Which application it is, as the platform names it.
    pub(super) app: String,
    /// Its title and artist, when they could be read.
    pub(super) text: Option<(String, String)>,
}

/// The index in `listed` of the session that is the current one, if any.
///
/// The system names the current session, but a session is only known by
/// its application, which several sessions can share. Of those, the one
/// with the title and artist of the current session is the one, and when
/// none has, or they could not be read, the first of the application is.
/// So at most one session is current.
pub(super) fn current_of(listed: &[Listing], current: Option<&Current>) -> Option<usize> {
    let current = current?;
    let mut of_app = (listed.iter().enumerate()).filter(|(_, session)| session.app == current.app);
    let first = of_app.clone().next()?;
    let same = of_app.find(|(_, session)| Some(&session.text) == current.text.as_ref());
    Some(same.unwrap_or(first).0)
}

#[cfg(test)]
#[path = "tests/media_current_tests.rs"]
mod tests;
