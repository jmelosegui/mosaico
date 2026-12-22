//! Which of the media the system reports the media widget shows.

use super::{MediaSession, NowPlaying};

impl NowPlaying {
    /// What the media widget shows of `sessions`, the applications that
    /// report media to the system.
    pub fn choose(sessions: &[MediaSession]) -> Option<Self> {
        sessions.first().map(|session| Self {
            artist: session.artist.clone(),
            title: session.title.clone(),
        })
    }
}

#[cfg(test)]
#[path = "tests/now_playing_tests.rs"]
mod tests;
