//! Which of the media the system reports the media widget shows.

use super::{MediaPlayback, MediaSession, NowPlaying};

impl NowPlaying {
    /// What the media widget shows of `sessions`, the applications that
    /// report media to the system: the system's current one while it
    /// plays, otherwise the first other one that plays, and nothing while
    /// none plays, so paused media hides the widget. An application that
    /// plays without saying what, with neither title nor artist, does not
    /// count.
    pub fn choose(sessions: &[MediaSession]) -> Option<Self> {
        let shown = |session: &&MediaSession| {
            session.playback == MediaPlayback::Playing
                && !(session.title.is_empty() && session.artist.is_empty())
        };
        let session = (sessions.iter().filter(shown))
            .find(|session| session.current)
            .or_else(|| sessions.iter().find(shown))?;
        Some(Self {
            artist: session.artist.clone(),
            title: session.title.clone(),
            session: session.id,
            playback: session.playback,
            controls: session.controls,
        })
    }
}

#[cfg(test)]
#[path = "tests/now_playing_tests.rs"]
mod tests;
