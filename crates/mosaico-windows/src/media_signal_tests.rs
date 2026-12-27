//! Which of the things the system says the media watch thread acts on
//! when it is told several at once (#317).

use std::sync::mpsc;

use mosaico_core::bar::{MediaCommand, MediaSessionId};

use super::{Signal, next};

/// Runs `next` over `signals`, and what it ran at once.
fn wait(signals: &[Signal]) -> (Option<Signal>, Vec<(MediaSessionId, MediaCommand)>) {
    let (tx, rx) = mpsc::channel();
    for signal in signals {
        tx.send(*signal).unwrap();
    }
    let mut ran = Vec::new();
    let woken = next(&rx, |session, command| ran.push((session, command)));
    (woken, ran)
}

#[test]
fn a_change_of_the_current_session_is_not_lost_to_a_change_of_a_session() {
    for signals in [
        [Signal::Current, Signal::Session],
        [Signal::Session, Signal::Current],
    ] {
        // Arrange, Act
        let (woken, _ran) = wait(&signals);

        // Assert
        assert_eq!(woken, Some(Signal::Current), "{signals:?}");
    }
}

#[test]
fn a_change_of_the_current_session_is_not_lost_to_an_answer() {
    for signals in [
        [Signal::Current, Signal::Answered],
        [Signal::Answered, Signal::Current],
    ] {
        // Arrange, Act
        let (woken, _ran) = wait(&signals);

        // Assert
        assert_eq!(woken, Some(Signal::Current), "{signals:?}");
    }
}

#[test]
fn a_change_of_the_sessions_outranks_a_change_of_the_current_session() {
    for signals in [
        [Signal::Sessions, Signal::Current],
        [Signal::Current, Signal::Sessions],
    ] {
        // Arrange, Act
        let (woken, _ran) = wait(&signals);

        // Assert
        assert_eq!(woken, Some(Signal::Sessions), "{signals:?}");
    }
}

#[test]
fn a_command_after_a_change_of_the_current_session_runs_at_once() {
    // Arrange, Act
    let (woken, ran) = wait(&[
        Signal::Current,
        Signal::Command(MediaSessionId::new(4), MediaCommand::Next),
    ]);

    // Assert
    assert_eq!(woken, Some(Signal::Current));
    assert_eq!(ran, [(MediaSessionId::new(4), MediaCommand::Next)]);
}
