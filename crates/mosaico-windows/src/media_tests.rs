//! What the media watch keeps for the bar (#314).

use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};

use mosaico_core::bar::{MediaCommand, MediaPlayback, MediaSession, MediaSessionId};

use super::{Found, Signal, next, store};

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
fn any_change_is_reported_for_core_to_judge() {
    // Arrange -- what a change means for the widget is core's to decide,
    // so a change to an application the widget does not show is reported
    // too.
    let paused = |title: &str| MediaSession {
        playback: MediaPlayback::Paused,
        ..playing(title)
    };
    let found = Mutex::new(Found::Sessions(vec![playing("Song"), paused("Video")]));

    // Act
    let changed = store(&found, vec![playing("Song"), paused("Next video")]);

    // Assert
    assert!(changed);
    assert!(
        matches!(&*found.lock().unwrap(), Found::Sessions(s) if *s == [playing("Song"), paused("Next video")])
    );
}

/// The session numbered `id`.
fn id(id: u64) -> MediaSessionId {
    MediaSessionId::new(id)
}

/// Runs `next` on `rx`, and what it ran at once.
fn wait(rx: &Receiver<Signal>) -> (Option<Signal>, Vec<(MediaSessionId, MediaCommand)>) {
    let mut ran = Vec::new();
    let woken = next(rx, |session, command| ran.push((session, command)));
    (woken, ran)
}

#[test]
fn a_command_alone_runs_at_once_and_the_wait_goes_on() {
    // Arrange
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Command(id(1), MediaCommand::Next)).unwrap();
    tx.send(Signal::Session).unwrap();

    // Act
    let (woken, ran) = wait(&rx);

    // Assert
    assert_eq!(ran, [(id(1), MediaCommand::Next)]);
    assert_eq!(woken, Some(Signal::Session));
}

#[test]
fn commands_before_a_change_of_the_sessions_run_at_once() {
    // Arrange
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Command(id(1), MediaCommand::Next)).unwrap();
    tx.send(Signal::Command(id(2), MediaCommand::Previous))
        .unwrap();
    tx.send(Signal::Sessions).unwrap();

    // Act
    let (woken, ran) = wait(&rx);

    // Assert
    assert_eq!(
        ran,
        [(id(1), MediaCommand::Next), (id(2), MediaCommand::Previous)]
    );
    assert_eq!(woken, Some(Signal::Sessions));
}

#[test]
fn a_command_after_a_change_of_the_sessions_is_dropped() {
    // Arrange -- core chose it from a list that is out of date
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Sessions).unwrap();
    tx.send(Signal::Command(id(1), MediaCommand::PlayPause))
        .unwrap();

    // Act
    let (woken, ran) = wait(&rx);

    // Assert
    assert_eq!(ran, []);
    assert_eq!(woken, Some(Signal::Sessions));
}

#[test]
fn only_the_commands_before_a_change_of_the_sessions_run() {
    // Arrange
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Command(id(9), MediaCommand::Next)).unwrap();
    tx.send(Signal::Sessions).unwrap();
    tx.send(Signal::Command(id(3), MediaCommand::Previous))
        .unwrap();
    tx.send(Signal::Session).unwrap();
    tx.send(Signal::Command(id(2), MediaCommand::Next)).unwrap();

    // Act
    let (woken, ran) = wait(&rx);

    // Assert
    assert_eq!(ran, [(id(9), MediaCommand::Next)]);
    assert_eq!(woken, Some(Signal::Sessions));
}

#[test]
fn a_command_after_a_change_that_is_not_of_the_sessions_runs_at_once() {
    // Arrange
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Session).unwrap();
    tx.send(Signal::Command(id(4), MediaCommand::Next)).unwrap();

    // Act
    let (woken, ran) = wait(&rx);

    // Assert
    assert_eq!(ran, [(id(4), MediaCommand::Next)]);
    assert_eq!(woken, Some(Signal::Session));
}

#[test]
fn a_stop_ends_the_wait_even_with_changes_and_commands_queued_after_it() {
    // Arrange
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Stop).unwrap();
    tx.send(Signal::Sessions).unwrap();
    tx.send(Signal::Command(id(1), MediaCommand::Next)).unwrap();

    // Act
    let (wake, ran) = wait(&rx);

    // Assert
    assert!(wake.is_none());
    assert_eq!(ran, []);
}

#[test]
fn a_stop_seen_while_taking_what_else_was_said_ends_the_wait() {
    // Arrange
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Session).unwrap();
    tx.send(Signal::Stop).unwrap();

    // Act
    let (wake, _ran) = wait(&rx);

    // Assert
    assert!(wake.is_none());
}
