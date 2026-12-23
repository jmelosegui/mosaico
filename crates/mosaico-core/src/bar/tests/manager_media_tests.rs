//! Sending a media command to the application the media widget shows.

use super::super::tests::{bar, left, start};
use crate::action::Origin;
use crate::bar::fakes::{FakeControl, FakeRenderer, FakeSystem};
use crate::bar::{
    BarManager, MediaCommand, MediaControls, MediaPlayback, MediaSession, MediaSessionId,
};

/// A manager with a media widget, and the system it reads.
fn with_widget() -> (BarManager, FakeSystem) {
    let system = FakeSystem::default();
    let config = bar("left = []\nright = [{ type = \"media\" }]");
    let manager = start(config, &[left()], &FakeRenderer::default(), &system);
    (manager, system)
}

/// The application numbered `id`, playing "Song" by "Band".
fn app(id: u64, playback: MediaPlayback, current: bool) -> MediaSession {
    MediaSession {
        id: MediaSessionId::new(id),
        artist: "Band".into(),
        title: "Song".into(),
        playback,
        current,
        controls: MediaControls::ALL,
    }
}

#[test]
fn a_command_goes_to_the_application_the_widget_shows() {
    // Arrange
    let (manager, system) = with_widget();
    system.set(|m| {
        m.sessions = vec![
            app(1, MediaPlayback::Playing, false),
            app(2, MediaPlayback::Playing, true),
        ]
    });
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(
        control.sent(),
        [(MediaSessionId::new(2), MediaCommand::Next)]
    );
}

#[test]
fn a_paused_current_application_can_be_played_again() {
    // Arrange
    let (manager, system) = with_widget();
    system.set(|m| m.sessions = vec![app(4, MediaPlayback::Paused, true)]);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::PlayPause, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(
        control.sent(),
        [(MediaSessionId::new(4), MediaCommand::PlayPause)]
    );
}

#[test]
fn no_command_is_sent_while_no_application_is_shown() {
    // Arrange
    let (manager, _system) = with_widget();
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::PlayPause, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(control.sent(), []);
}

#[test]
fn no_command_is_sent_that_the_application_does_not_take() {
    // Arrange
    let (manager, system) = with_widget();
    let session = MediaSession {
        controls: MediaControls {
            next: false,
            ..MediaControls::ALL
        },
        ..app(3, MediaPlayback::Playing, true)
    };
    system.set(|m| m.sessions = vec![session]);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(control.sent(), []);
}

#[test]
fn a_command_is_sent_without_a_media_widget_on_the_bar() {
    // Arrange
    let system = FakeSystem::default();
    system.set(|m| m.sessions = vec![app(5, MediaPlayback::Playing, true)]);
    let config =
        bar("left = []\nright = [{ type = \"clock\" }, { type = \"media\", enabled = false }]");
    let manager = start(config, &[left()], &FakeRenderer::default(), &system);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Previous, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(
        control.sent(),
        [(MediaSessionId::new(5), MediaCommand::Previous)]
    );
}

#[test]
fn an_error_of_the_platform_passing_the_command_on_is_returned() {
    // Arrange
    let (manager, system) = with_widget();
    system.set(|m| m.sessions = vec![app(1, MediaPlayback::Playing, true)]);
    let control = FakeControl::default();
    control.set_failing(true);

    // Act
    let sent = manager.media(&control, MediaCommand::PlayPause, Origin::Focused);

    // Assert
    assert!(sent.is_err());
}

#[test]
fn an_error_reading_the_applications_is_returned() {
    // Arrange
    let (manager, system) = with_widget();
    system.set(|m| {
        m.sessions = vec![app(1, MediaPlayback::Playing, true)];
        m.media_fails = true;
    });
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::PlayPause, Origin::Focused);

    // Assert
    assert!(sent.is_err());
    assert_eq!(control.sent(), []);
}

#[test]
fn an_action_that_cannot_read_the_applications_asks_for_media_to_be_reached_again() {
    // Arrange
    let (manager, system) = with_widget();
    system.set(|m| m.media_fails = true);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Focused);

    // Assert
    assert!(sent.is_err());
    assert_eq!(control.recovers(), 1);
    assert_eq!(control.sent(), []);
}

#[test]
fn an_action_that_reads_the_applications_does_not_ask_for_media_to_be_reached_again() {
    // Arrange
    let (manager, system) = with_widget();
    system.set(|m| m.sessions = vec![app(1, MediaPlayback::Playing, true)]);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(control.recovers(), 0);
}

/// A manager that has drawn while application 1 was the one chosen, and
/// the system it reads, which then changes so that application 2 is.
fn drawn_then_another_chosen() -> (BarManager, FakeSystem) {
    let (mut manager, system) = with_widget();
    system.set(|m| {
        m.sessions = vec![
            app(1, MediaPlayback::Playing, true),
            app(2, MediaPlayback::Playing, false),
        ]
    });
    manager.update(&[]);
    system.set(|m| {
        m.sessions = vec![
            app(1, MediaPlayback::Paused, false),
            app(2, MediaPlayback::Playing, true),
        ]
    });
    (manager, system)
}

#[test]
fn a_click_goes_to_the_application_the_widget_drew() {
    // Arrange
    let (mut manager, system) = with_widget();
    system.set(|m| m.sessions = vec![app(1, MediaPlayback::Playing, true)]);
    manager.update(&[]);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Bar(0));

    // Assert
    assert!(sent.is_ok());
    assert_eq!(
        control.sent(),
        [(MediaSessionId::new(1), MediaCommand::Next)]
    );
}

#[test]
fn a_click_does_nothing_when_the_widget_would_now_show_another_application() {
    // Arrange -- the widget drew application 1, and has not been redrawn
    let (manager, _system) = drawn_then_another_chosen();
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Bar(0));

    // Assert
    assert!(sent.is_ok());
    assert_eq!(control.sent(), []);
}

#[test]
fn a_hotkey_goes_to_the_application_chosen_now() {
    // Arrange
    let (manager, _system) = drawn_then_another_chosen();
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Focused);

    // Assert
    assert!(sent.is_ok());
    assert_eq!(
        control.sent(),
        [(MediaSessionId::new(2), MediaCommand::Next)]
    );
}

#[test]
fn a_click_goes_to_the_application_chosen_now_when_the_bar_has_no_media_widget() {
    // Arrange -- a media action bound to a click on another widget
    let system = FakeSystem::default();
    system.set(|m| m.sessions = vec![app(5, MediaPlayback::Playing, true)]);
    let config = bar("left = []\nright = [{ type = \"clock\" }]");
    let mut manager = start(config, &[left()], &FakeRenderer::default(), &system);
    manager.update(&[]);
    let control = FakeControl::default();

    // Act
    let sent = manager.media(&control, MediaCommand::Next, Origin::Bar(0));

    // Assert
    assert!(sent.is_ok());
    assert_eq!(
        control.sent(),
        [(MediaSessionId::new(5), MediaCommand::Next)]
    );
}
