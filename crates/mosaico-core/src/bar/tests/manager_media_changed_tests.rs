//! Telling whether a change in the applications that report media changes
//! what the media widget shows.

use super::super::tests::{bar, left, start};
use crate::bar::fakes::{FakeRenderer, FakeSystem};
use crate::bar::{BarManager, MediaPlayback, MediaSession};
use crate::config::BarConfig;

/// An application with `title`, playing or not, current or not.
fn app(title: &str, playback: MediaPlayback, current: bool) -> MediaSession {
    MediaSession {
        title: title.into(),
        playback,
        current,
        ..MediaSession::default()
    }
}

/// A manager on `config` that has drawn once while `sessions` were
/// reported, and the system it reads.
fn drawn(config: BarConfig, sessions: Vec<MediaSession>) -> (BarManager, FakeSystem) {
    let system = FakeSystem::default();
    system.set(|m| m.sessions = sessions);
    let mut manager = start(config, &[left()], &FakeRenderer::default(), &system);
    manager.update(&[]);
    (manager, system)
}

fn with_widget() -> BarConfig {
    bar("left = []\nright = [{ type = \"media\" }]")
}

#[test]
fn a_change_is_reported_when_the_application_shown_plays_something_else() {
    // Arrange
    let playing = MediaPlayback::Playing;
    let (manager, system) = drawn(with_widget(), vec![app("Song", playing, true)]);
    system.set(|m| m.sessions = vec![app("Next song", playing, true)]);

    // Act
    let changed = manager.media_changed();

    // Assert
    assert!(changed);
}

#[test]
fn a_change_is_reported_when_the_application_shown_pauses() {
    // Arrange
    let (manager, system) = drawn(
        with_widget(),
        vec![app("Song", MediaPlayback::Playing, true)],
    );
    system.set(|m| m.sessions = vec![app("Song", MediaPlayback::Paused, true)]);

    // Act
    let changed = manager.media_changed();

    // Assert
    assert!(changed);
}

#[test]
fn no_change_is_reported_when_an_application_the_widget_does_not_show_changes() {
    // Arrange
    let (manager, system) = drawn(
        with_widget(),
        vec![
            app("Song", MediaPlayback::Playing, true),
            app("Video", MediaPlayback::Paused, false),
        ],
    );
    system.set(|m| {
        m.sessions = vec![
            app("Song", MediaPlayback::Playing, true),
            app("Next video", MediaPlayback::Paused, false),
        ]
    });

    // Act
    let changed = manager.media_changed();

    // Assert
    assert!(!changed);
}

#[test]
fn no_change_is_reported_when_nothing_changed() {
    // Arrange
    let (manager, _system) = drawn(
        with_widget(),
        vec![app("Song", MediaPlayback::Playing, true)],
    );

    // Act
    let changed = manager.media_changed();

    // Assert
    assert!(!changed);
}

#[test]
fn no_change_is_reported_and_nothing_is_read_without_a_media_widget() {
    // Arrange
    let config = bar("left = []\nright = [{ type = \"clock\" }]");
    let (manager, system) = drawn(config, vec![app("Song", MediaPlayback::Playing, true)]);
    system.set(|m| m.sessions = vec![app("Next song", MediaPlayback::Playing, true)]);
    let before = system.reads().media;

    // Act
    let changed = manager.media_changed();

    // Assert
    assert!(!changed);
    assert_eq!(system.reads().media, before);
}
