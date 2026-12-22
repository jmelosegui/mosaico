//! What the media watch keeps for the bar (#314).

use std::sync::Mutex;

use mosaico_core::bar::{MediaPlayback, MediaSession};

use super::{Found, store};

/// An application playing `title`.
fn playing(title: &str) -> MediaSession {
    MediaSession {
        title: title.into(),
        playback: MediaPlayback::Playing,
        ..MediaSession::default()
    }
}

#[test]
fn sessions_that_differ_from_what_was_kept_are_kept_and_reported() {
    // Arrange
    let found = Mutex::new(Found::Sessions(vec![playing("Song")]));

    // Act
    let changed = store(&found, vec![playing("Next song")]);

    // Assert
    assert!(changed);
    assert!(matches!(&*found.lock().unwrap(), Found::Sessions(s) if *s == [playing("Next song")]));
}

#[test]
fn the_same_sessions_again_are_not_reported_and_leave_the_lock_free() {
    // Arrange
    let found = Mutex::new(Found::Sessions(vec![playing("Song")]));

    // Act
    let changed = store(&found, vec![playing("Song")]);

    // Assert
    assert!(!changed);
    assert!(found.try_lock().is_ok());
}

#[test]
fn sessions_found_after_giving_up_are_kept() {
    // Arrange
    let found = Mutex::new(Found::Unsupported);

    // Act
    let changed = store(&found, Vec::new());

    // Assert
    assert!(changed);
    assert!(matches!(&*found.lock().unwrap(), Found::Sessions(s) if s.is_empty()));
}

#[test]
fn a_change_to_an_application_the_widget_does_not_show_is_kept_but_not_reported() {
    // Arrange -- review of #315: a player in the background that changes
    // its title redrew the bars for nothing.
    let paused = |title: &str| MediaSession {
        playback: MediaPlayback::Paused,
        ..playing(title)
    };
    let found = Mutex::new(Found::Sessions(vec![playing("Song"), paused("Video")]));

    // Act
    let changed = store(&found, vec![playing("Song"), paused("Next video")]);

    // Assert
    assert!(!changed);
    assert!(
        matches!(&*found.lock().unwrap(), Found::Sessions(s) if *s == [playing("Song"), paused("Next video")])
    );
}
