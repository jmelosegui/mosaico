//! The requests for the text of media sessions, and where they are.

use super::MediaSessionId;

/// What made the platform list the sessions again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaChange {
    /// Sessions came or went, so every session is numbered anew. The
    /// current session may have changed too.
    Sessions,
    /// The platform takes another session as the current one.
    Current,
    /// What a session plays, or how, changed.
    Session,
}

/// What a request is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAsked {
    /// The title and artist of a session.
    Session(MediaSessionId),
    /// The title and artist of the session the platform takes as current.
    Current,
}

/// A request to start, which its answer is given back with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaTicket {
    /// How many times the sessions were numbered anew before it.
    pub(super) generation: u64,
    pub(super) asked: MediaAsked,
}

impl MediaTicket {
    /// What the request is about.
    pub fn asked(self) -> MediaAsked {
        self.asked
    }
}

/// Where the request for something is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Request {
    /// None is outstanding.
    Idle,
    /// One is outstanding.
    Asked,
    /// One is outstanding, and what it asks about changed since.
    AskedAgain,
}

impl Request {
    /// What a change does to the request, and whether a new one starts.
    pub(super) fn changed(&mut self) -> bool {
        match self {
            Self::Idle => {
                *self = Self::Asked;
                true
            }
            Self::Asked => {
                *self = Self::AskedAgain;
                false
            }
            Self::AskedAgain => false,
        }
    }
}
