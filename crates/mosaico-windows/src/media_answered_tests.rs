//! What the media watch thread does with answers to its requests, which
//! come through its channel like everything else (#317).

use std::sync::mpsc;

use mosaico_core::bar::{MediaCommand, MediaSessionId};

use super::{Signal, next};

fn id(id: u64) -> MediaSessionId {
    MediaSessionId::new(id)
}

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
fn answers_alone_wake_the_thread_to_put_what_arrived_together() {
    // Arrange, Act
    let (woken, ran) = wait(&[Signal::Answered, Signal::Answered]);

    // Assert
    assert_eq!(woken, Some(Signal::Answered));
    assert_eq!(ran, []);
}

#[test]
fn an_answer_does_not_hide_a_change_that_came_after_it() {
    // Arrange, Act
    let (woken, _ran) = wait(&[Signal::Answered, Signal::Session]);

    // Assert
    assert_eq!(woken, Some(Signal::Session));
}

#[test]
fn an_answer_does_not_hide_a_change_of_the_sessions_that_came_after_it() {
    // Arrange, Act
    let (woken, _ran) = wait(&[Signal::Answered, Signal::Session, Signal::Sessions]);

    // Assert
    assert_eq!(woken, Some(Signal::Sessions));
}

#[test]
fn a_change_is_not_lost_to_an_answer_that_came_after_it() {
    // Arrange, Act
    let (woken, _ran) = wait(&[Signal::Session, Signal::Answered]);

    // Assert
    assert_eq!(woken, Some(Signal::Session));
}

#[test]
fn commands_are_passed_on_between_answers_that_are_still_to_come() {
    // Arrange, Act
    let (woken, ran) = wait(&[
        Signal::Command(id(1), MediaCommand::Next),
        Signal::Answered,
        Signal::Command(id(2), MediaCommand::PlayPause),
    ]);

    // Assert
    assert_eq!(woken, Some(Signal::Answered));
    assert_eq!(
        ran,
        [
            (id(1), MediaCommand::Next),
            (id(2), MediaCommand::PlayPause)
        ]
    );
}

#[test]
fn a_command_waits_for_no_answer() {
    // Arrange -- nothing else is queued: the wait ends with the command
    let (tx, rx) = mpsc::channel();
    tx.send(Signal::Command(id(1), MediaCommand::Next)).unwrap();
    tx.send(Signal::Stop).unwrap();
    let mut ran = Vec::new();

    // Act
    let woken = next(&rx, |session, command| ran.push((session, command)));

    // Assert
    assert_eq!(woken, None);
    assert_eq!(ran, [(id(1), MediaCommand::Next)]);
}

#[test]
fn a_stop_after_an_answer_ends_the_wait() {
    // Arrange, Act
    let (woken, _ran) = wait(&[Signal::Answered, Signal::Stop]);

    // Assert
    assert_eq!(woken, None);
}
