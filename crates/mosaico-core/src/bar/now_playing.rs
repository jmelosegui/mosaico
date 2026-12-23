//! Which of the media the system reports the media widget shows.

use super::{MediaPlayback, MediaSession, NowPlaying};

impl NowPlaying {
    /// What the media widget shows of `sessions`, the applications that
    /// report media to the system: the system's current one while it
    /// plays, otherwise the first other one that plays, and when none
    /// plays, the current one if it is paused, so it can be played again
    /// from the widget. Otherwise nothing. Stopped applications, and
    /// paused ones that are not the current one, are never shown. An
    /// application with neither title nor artist does not count.
    pub fn choose(sessions: &[MediaSession]) -> Option<Self> {
        let says_what =
            |session: &&MediaSession| !(session.title.is_empty() && session.artist.is_empty());
        let plays = |session: &&MediaSession| session.playback == MediaPlayback::Playing;
        let session = (sessions.iter().filter(says_what))
            .find(|s| s.current && plays(s))
            .or_else(|| sessions.iter().filter(says_what).find(plays))
            .or_else(|| {
                (sessions.iter().filter(says_what))
                    .find(|s| s.current && s.playback == MediaPlayback::Paused)
            })?;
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
