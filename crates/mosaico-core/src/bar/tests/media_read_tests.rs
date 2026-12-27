//! A read put together from answers in any order, with one request at
//! most outstanding for each session (#317).

use super::{MediaAsked, MediaChange, MediaListing, MediaRead, MediaTicket};
use crate::bar::{MediaControls, MediaPlayback, MediaSession, MediaSessionId};

pub(super) fn id(n: u64) -> MediaSessionId {
    MediaSessionId::new(n)
}

/// A playing session `n` of `app`.
pub(super) fn listing(n: u64, app: &str) -> MediaListing {
    MediaListing {
        id: id(n),
        app: app.into(),
        playback: MediaPlayback::Playing,
        controls: MediaControls::ALL,
    }
}

pub(super) fn text(title: &str, artist: &str) -> Option<(String, String)> {
    Some((title.into(), artist.into()))
}

/// The session `n` with `title` by `artist`, as a read reports it.
pub(super) fn shown(n: u64, title: &str, artist: &str, current: bool) -> MediaSession {
    MediaSession {
        id: id(n),
        title: title.into(),
        artist: artist.into(),
        playback: MediaPlayback::Playing,
        current,
        controls: MediaControls::ALL,
    }
}

pub(super) fn titles(read: &MediaRead) -> Vec<String> {
    read.sessions().into_iter().map(|s| s.title).collect()
}

pub(super) fn currents(read: &MediaRead) -> Vec<bool> {
    read.sessions().iter().map(|s| s.current).collect()
}

/// The ticket among `tickets` that is about `asked`.
pub(super) fn of(tickets: &[MediaTicket], asked: MediaAsked) -> MediaTicket {
    *tickets.iter().find(|t| t.asked() == asked).unwrap()
}

/// What was asked, in the order of the tickets.
pub(super) fn asked(tickets: &[MediaTicket]) -> Vec<MediaAsked> {
    tickets.iter().map(|t| t.asked()).collect()
}

pub(super) fn session(n: u64) -> MediaAsked {
    MediaAsked::Session(id(n))
}

/// Answers `asked` among `tickets` with `title` by `artist`.
pub(super) fn reply(
    read: &mut MediaRead,
    tickets: &[MediaTicket],
    asked: MediaAsked,
    title: &str,
    artist: &str,
) -> bool {
    read.answer(of(tickets, asked), text(title, artist))
}

#[test]
fn answers_in_any_order_give_the_sessions_in_the_order_they_were_listed() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(
        vec![listing(1, "a"), listing(2, "b"), listing(3, "c")],
        None,
        MediaChange::Sessions,
    );

    // Act
    reply(&mut read, &t, session(3), "Three", "C");
    reply(&mut read, &t, session(1), "One", "A");
    reply(&mut read, &t, session(2), "Two", "B");

    // Assert
    assert_eq!(
        read.sessions(),
        [
            shown(1, "One", "A", false),
            shown(2, "Two", "B", false),
            shown(3, "Three", "C", false)
        ]
    );
}

#[test]
fn a_session_that_never_answers_does_not_hold_back_the_others() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(
        vec![listing(1, "a"), listing(2, "b"), listing(3, "c")],
        None,
        MediaChange::Sessions,
    );

    // Act
    reply(&mut read, &t, session(3), "Three", "C");
    reply(&mut read, &t, session(1), "One", "A");

    // Assert
    assert_eq!(titles(&read), ["One", "Three"]);
}

#[test]
fn nothing_is_shown_before_any_answer() {
    // Arrange
    let mut read = MediaRead::default();

    // Act
    read.list(vec![listing(1, "a")], None, MediaChange::Sessions);

    // Assert
    assert!(read.sessions().is_empty());
}

#[test]
fn an_answer_for_a_session_the_read_does_not_list_is_dropped() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(vec![listing(1, "a")], None, MediaChange::Sessions);
    let other = read.list(vec![listing(7, "x")], None, MediaChange::Session);

    // Act
    let taken = read.answer(of(&other, session(7)), text("Other", "X"));
    let gone = reply(&mut read, &t, session(1), "Old", "A");

    // Assert
    assert!(taken);
    assert!(!gone);
    assert_eq!(titles(&read), ["Other"]);
}

#[test]
fn a_session_keeps_the_text_it_had_until_the_next_read_answers() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(vec![listing(1, "a")], None, MediaChange::Sessions);
    reply(&mut read, &first, session(1), "Song", "A");

    // Act
    let second = read.list(vec![listing(1, "a")], None, MediaChange::Session);

    // Assert
    assert_eq!(titles(&read), ["Song"]);
    reply(&mut read, &second, session(1), "Next", "A");
    assert_eq!(titles(&read), ["Next"]);
}

#[test]
fn a_session_that_left_takes_its_text_with_it() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.list(
        vec![listing(1, "a"), listing(2, "b")],
        None,
        MediaChange::Sessions,
    );
    reply(&mut read, &first, session(1), "One", "A");
    reply(&mut read, &first, session(2), "Two", "B");

    // Act
    read.list(vec![listing(2, "b")], None, MediaChange::Session);

    // Assert
    assert_eq!(titles(&read), ["Two"]);
}

#[test]
fn a_session_whose_text_cannot_be_read_is_left_out() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(
        vec![listing(1, "a"), listing(2, "b")],
        None,
        MediaChange::Sessions,
    );

    // Act
    read.answer(of(&t, session(1)), None);
    reply(&mut read, &t, session(2), "Two", "B");

    // Assert
    assert_eq!(titles(&read), ["Two"]);
}

#[test]
fn the_current_session_is_the_one_of_the_current_application_with_its_text() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(
        vec![listing(1, "browser"), listing(2, "browser")],
        Some("browser".into()),
        MediaChange::Sessions,
    );
    reply(&mut read, &t, session(1), "Tab one", "A");
    reply(&mut read, &t, session(2), "Tab two", "B");

    // Act
    reply(&mut read, &t, MediaAsked::Current, "Tab two", "B");

    // Assert
    assert_eq!(currents(&read), [false, true]);
}

#[test]
fn until_the_current_session_answers_the_first_of_its_application_is_current() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(
        vec![listing(1, "browser"), listing(2, "browser")],
        Some("browser".into()),
        MediaChange::Sessions,
    );

    // Act
    reply(&mut read, &t, session(2), "Tab two", "B");
    reply(&mut read, &t, session(1), "Tab one", "A");

    // Assert
    assert_eq!(currents(&read), [true, false]);
}

#[test]
fn a_current_session_that_never_answers_costs_only_its_text() {
    // Arrange
    let mut read = MediaRead::default();
    let t = read.list(
        vec![listing(1, "music")],
        Some("music".into()),
        MediaChange::Sessions,
    );

    // Act
    reply(&mut read, &t, session(1), "Song", "A");

    // Assert
    assert_eq!(read.sessions(), [shown(1, "Song", "A", true)]);
}
