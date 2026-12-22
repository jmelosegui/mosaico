//! Which of the media the system reports the media widget shows (#314).

use crate::bar::{MediaControls, MediaPlayback, MediaSession, MediaSessionId, NowPlaying};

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
fn the_current_application_is_shown_while_it_is_paused_and_nothing_else_plays() {
    // Arrange
    let sessions = [
        current(paused(playing("Channel", "Video"))),
        paused(playing("Band", "Song")),
    ];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    let expected = NowPlaying {
        playback: MediaPlayback::Paused,
        ..shows("Channel", "Video").unwrap()
    };
    assert_eq!(chosen, Some(expected));
}

#[test]
fn a_paused_application_that_is_not_the_current_one_is_not_shown() {
    // Arrange
    let sessions = [
        paused(playing("Channel", "Video")),
        paused(playing("Band", "Song")),
    ];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, None);
}

#[test]
fn the_current_application_is_not_shown_once_it_stopped() {
    // Arrange
    let stopped = MediaSession {
        playback: MediaPlayback::Stopped,
        ..current(playing("Channel", "Video"))
    };

    // Act
    let chosen = NowPlaying::choose(&[stopped]);

    // Assert
    assert_eq!(chosen, None);
}

#[test]
fn a_stopped_application_is_not_shown_when_it_is_not_the_current_one() {
    // Arrange
    let stopped = MediaSession {
        playback: MediaPlayback::Stopped,
        ..playing("Channel", "Video")
    };

    // Act
    let chosen = NowPlaying::choose(&[stopped]);

    // Assert
    assert_eq!(chosen, None);
}

#[test]
fn a_paused_current_application_without_title_or_artist_is_not_shown() {
    // Arrange
    let sessions = [current(paused(playing("", "")))];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    assert_eq!(chosen, None);
}

#[test]
fn what_is_shown_carries_the_id_playback_and_controls_of_its_application() {
    // Arrange
    let controls = MediaControls {
        play_pause: true,
        next: true,
        previous: false,
    };
    let sessions = [
        MediaSession {
            id: MediaSessionId::new(3),
            ..current(paused(playing("Band", "Song")))
        },
        MediaSession {
            id: MediaSessionId::new(7),
            controls,
            ..playing("Channel", "Video")
        },
    ];

    // Act
    let chosen = NowPlaying::choose(&sessions);

    // Assert
    let expected = NowPlaying {
        artist: "Channel".into(),
        title: "Video".into(),
        session: MediaSessionId::new(7),
        playback: MediaPlayback::Playing,
        controls,
    };
    assert_eq!(chosen, Some(expected));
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
