//! Which of the media the system reports the media widget shows (#314).

use crate::bar::{MediaPlayback, MediaSession, NowPlaying};

/// An application playing `title` by `artist`, not the current one.
fn playing(artist: &str, title: &str) -> MediaSession {
    MediaSession {
        artist: artist.into(),
        title: title.into(),
        playback: MediaPlayback::Playing,
        ..MediaSession::default()
    }
}

/// `session`, paused.
fn paused(session: MediaSession) -> MediaSession {
    MediaSession {
        playback: MediaPlayback::Paused,
        ..session
    }
}

/// `session`, as the system's current one.
fn current(session: MediaSession) -> MediaSession {
    MediaSession {
        current: true,
        ..session
    }
}

/// What the widget shows for `title` by `artist`.
fn shows(artist: &str, title: &str) -> Option<NowPlaying> {
    Some(NowPlaying {
        artist: artist.into(),
        title: title.into(),
        playback: MediaPlayback::Playing,
        ..NowPlaying::default()
    })
}

#[test]
fn the_current_application_is_shown_while_it_plays_whatever_comes_first() {
    // Arrange
    let sessions = [
        playing("Band", "Song"),
        current(playing("Channel", "Video")),
    ];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, shows("Channel", "Video"));
}

#[test]
fn another_application_that_plays_is_shown_while_the_current_one_is_paused() {
    // Arrange
    let sessions = [
        current(paused(playing("Channel", "Video"))),
        playing("Band", "Song"),
    ];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, shows("Band", "Song"));
}

#[test]
fn nothing_is_shown_while_every_application_is_paused() {
    // Arrange
    let sessions = [
        current(paused(playing("Channel", "Video"))),
        paused(playing("Band", "Song")),
    ];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, None);
}

#[test]
fn an_application_that_plays_without_saying_what_is_passed_over() {
    // Arrange
    let sessions = [current(playing("", "")), playing("Band", "Song")];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, shows("Band", "Song"));
}

#[test]
fn an_application_that_plays_with_only_a_title_is_shown() {
    // Arrange
    let sessions = [current(playing("", "Video"))];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, shows("", "Video"));
}

#[test]
fn an_application_that_plays_is_shown_when_none_is_current() {
    // Arrange
    let sessions = [paused(playing("Channel", "Video")), playing("Band", "Song")];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, shows("Band", "Song"));
}

#[test]
fn nothing_is_shown_without_any_application() {
    // Act
    let chosen = NowPlaying::choose(&[]);

    // Assert
    assert_eq!(chosen, None);
}
