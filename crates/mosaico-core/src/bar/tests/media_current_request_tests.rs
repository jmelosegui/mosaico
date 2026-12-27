//! The request for the current session's text: what discards its answer,
//! and what does not (#317).

use super::tests::{asked, currents, listing, of, reply, session};
use super::{MediaAsked, MediaChange, MediaRead};

/// Two sessions of a browser, the current one being of the browser.
fn listed(read: &mut MediaRead, change: MediaChange) -> Vec<super::MediaTicket> {
    read.list(
        vec![listing(1, "browser"), listing(2, "browser")],
        Some("browser".into()),
        change,
    )
}

/// A read whose sessions and current session were all answered, the
/// current one being the second.
fn settled() -> (MediaRead, Vec<super::MediaTicket>) {
    let mut read = MediaRead::default();
    let t = listed(&mut read, MediaChange::Sessions);
    reply(&mut read, &t, session(1), "Tab one", "A");
    reply(&mut read, &t, session(2), "Tab two", "B");
    (read, t)
}

#[test]
fn a_current_answer_counts_when_only_a_session_changed_meanwhile_and_is_asked_again_once() {
    // Arrange
    let (mut read, first) = settled();
    let again = listed(&mut read, MediaChange::Session);
    assert!(!asked(&again).contains(&MediaAsked::Current));

    // Act
    let taken = reply(&mut read, &first, MediaAsked::Current, "Tab two", "B");
    let due = read.due();

    // Assert
    assert!(taken);
    assert_eq!(currents(&read), [false, true]);
    let currents_due = asked(&due)
        .into_iter()
        .filter(|asked| *asked == MediaAsked::Current)
        .count();
    assert_eq!(currents_due, 1);
    reply(&mut read, &due, MediaAsked::Current, "Tab two", "B");
    assert!(read.due().is_empty());
}

#[test]
fn a_current_answer_after_a_change_of_the_current_session_is_discarded() {
    // Arrange
    let (mut read, first) = settled();
    listed(&mut read, MediaChange::Current);

    // Act
    let taken = reply(&mut read, &first, MediaAsked::Current, "Tab two", "B");
    let due = read.due();

    // Assert
    assert!(taken);
    assert_eq!(currents(&read), [true, false]);
    assert_eq!(asked(&due), [MediaAsked::Current]);
}

#[test]
fn a_current_answer_from_before_the_sessions_changed_is_dropped_and_asked_afresh() {
    // Arrange
    let (mut read, first) = settled();
    let after = listed(&mut read, MediaChange::Sessions);

    // Act
    let taken = reply(&mut read, &first, MediaAsked::Current, "Tab two", "B");

    // Assert
    assert!(!taken);
    assert!(asked(&after).contains(&MediaAsked::Current));
    reply(&mut read, &after, session(1), "Tab one", "A");
    reply(&mut read, &after, session(2), "Tab two", "B");
    assert_eq!(currents(&read), [true, false]);
}

#[test]
fn a_session_change_then_a_current_change_discards_the_current_answer() {
    // Arrange
    let (mut read, first) = settled();
    listed(&mut read, MediaChange::Session);
    listed(&mut read, MediaChange::Current);

    // Act
    reply(&mut read, &first, MediaAsked::Current, "Tab two", "B");

    // Assert
    assert_eq!(currents(&read), [true, false]);
}

#[test]
fn a_retry_that_fails_again_makes_nothing_due_so_the_watch_cannot_spin() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(vec![listing(1, "a")], None, MediaChange::Sessions);
    read.list(vec![listing(1, "a")], None, MediaChange::Session);
    read.answer(of(&first, session(1)), None);
    let due = read.due();

    // Act
    read.answer(of(&due, session(1)), None);

    // Assert
    assert_eq!(asked(&due), [session(1)]);
    assert!(read.due().is_empty());
}
