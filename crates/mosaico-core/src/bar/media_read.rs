//! A read of the media sessions, put together from answers that arrive
//! in any order.

use super::{MediaControls, MediaPlayback, MediaSession, MediaSessionId};

/// A session the platform lists, with what it could tell without waiting
/// for the application: everything but the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaListing {
    /// Which session it is.
    pub id: MediaSessionId,
    /// Which application it is, as the platform names it.
    pub app: String,
    /// What it is doing with its media.
    pub playback: MediaPlayback,
    /// The commands it takes.
    pub controls: MediaControls,
}

/// Which read an answer belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaReadId(u64);

/// What a request was about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAsked {
    /// The title and artist of a session.
    Session(MediaSessionId),
    /// The title and artist of the session the platform takes as current.
    Current,
}

/// The sessions as the latest read found them so far.
#[derive(Debug, Default)]
pub struct MediaRead;

impl MediaRead {
    /// Starts a read of `listed`, replacing the one before.
    pub fn begin(&mut self, _listed: Vec<MediaListing>, _current: Option<String>) -> MediaReadId {
        unimplemented!()
    }

    /// Takes the answer to `asked` of `read`.
    pub fn answer(
        &mut self,
        _read: MediaReadId,
        _asked: MediaAsked,
        _text: Option<(String, String)>,
    ) -> bool {
        unimplemented!()
    }

    /// The sessions answered so far.
    pub fn sessions(&self) -> Vec<MediaSession> {
        unimplemented!()
    }
}

#[cfg(test)]
#[path = "tests/media_read_tests.rs"]
mod tests;
