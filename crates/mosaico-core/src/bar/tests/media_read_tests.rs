//! A read put together from answers in any order (#317).

use super::{MediaAsked, MediaListing, MediaRead};
use crate::bar::{MediaControls, MediaPlayback, MediaSession, MediaSessionId};

fn id(n: u64) -> MediaSessionId {
    MediaSessionId::new(n)
}

/// A playing session `n` of `app`.
fn listing(n: u64, app: &str) -> MediaListing {
    MediaListing {
        id: id(n),
        app: app.into(),
        playback: MediaPlayback::Playing,
        controls: MediaControls::ALL,
    }
}

fn text(title: &str, artist: &str) -> Option<(String, String)> {
    Some((title.into(), artist.into()))
}

/// The session `n` with `title` by `artist`, as a read reports it.
fn shown(n: u64, title: &str, artist: &str, current: bool) -> MediaSession {
    MediaSession {
        id: id(n),
        title: title.into(),
        artist: artist.into(),
        playback: MediaPlayback::Playing,
        current,
        controls: MediaControls::ALL,
    }
}

fn titles(read: &MediaRead) -> Vec<String> {
    read.sessions().into_iter().map(|s| s.title).collect()
}

#[test]
fn answers_in_any_order_give_the_sessions_in_the_order_they_were_listed() {
    // Arrange
    let mut read = MediaRead::default();
    let this = read.begin(
        vec![listing(1, "a"), listing(2, "b"), listing(3, "c")],
        None,
    );

    // Act
    read.answer(this, MediaAsked::Session(id(3)), text("Three", "C"));
    read.answer(this, MediaAsked::Session(id(1)), text("One", "A"));
    read.answer(this, MediaAsked::Session(id(2)), text("Two", "B"));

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
    let this = read.begin(
        vec![listing(1, "a"), listing(2, "b"), listing(3, "c")],
        None,
    );

    // Act
    read.answer(this, MediaAsked::Session(id(3)), text("Three", "C"));
    read.answer(this, MediaAsked::Session(id(1)), text("One", "A"));

    // Assert
    assert_eq!(titles(&read), ["One", "Three"]);
}

#[test]
fn nothing_is_shown_before_any_answer() {
    // Arrange
    let mut read = MediaRead::default();

    // Act
    read.begin(vec![listing(1, "a")], None);

    // Assert
    assert!(read.sessions().is_empty());
}

#[test]
fn an_answer_to_a_read_that_was_replaced_is_dropped() {
    // Arrange
    let mut read = MediaRead::default();
    let old = read.begin(vec![listing(1, "a")], None);
    read.begin(vec![listing(1, "a")], None);

    // Act
    let taken = read.answer(old, MediaAsked::Session(id(1)), text("Old", "A"));

    // Assert
    assert!(!taken);
    assert!(read.sessions().is_empty());
}

#[test]
fn an_answer_for_a_session_the_read_does_not_list_is_dropped() {
    // Arrange
    let mut read = MediaRead::default();
    let this = read.begin(vec![listing(1, "a")], None);

    // Act
    let taken = read.answer(this, MediaAsked::Session(id(7)), text("Other", "X"));

    // Assert
    assert!(!taken);
    assert!(read.sessions().is_empty());
}

#[test]
fn a_session_keeps_the_text_it_had_until_the_next_read_answers() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.begin(vec![listing(1, "a")], None);
    read.answer(first, MediaAsked::Session(id(1)), text("Song", "A"));

    // Act
    let second = read.begin(vec![listing(1, "a")], None);

    // Assert
    assert_eq!(titles(&read), ["Song"]);
    read.answer(second, MediaAsked::Session(id(1)), text("Next", "A"));
    assert_eq!(titles(&read), ["Next"]);
}

#[test]
fn a_session_that_left_takes_its_text_with_it() {
    // Arrange
    let mut read = MediaRead::default();
    let first = read.begin(vec![listing(1, "a"), listing(2, "b")], None);
    read.answer(first, MediaAsked::Session(id(1)), text("One", "A"));
    read.answer(first, MediaAsked::Session(id(2)), text("Two", "B"));

    // Act
    read.begin(vec![listing(2, "b")], None);

    // Assert
    assert_eq!(titles(&read), ["Two"]);
}

#[test]
fn a_session_whose_text_cannot_be_read_is_left_out() {
    // Arrange
    let mut read = MediaRead::default();
    let this = read.begin(vec![listing(1, "a"), listing(2, "b")], None);

    // Act
    read.answer(this, MediaAsked::Session(id(1)), None);
    read.answer(this, MediaAsked::Session(id(2)), text("Two", "B"));

    // Assert
    assert_eq!(titles(&read), ["Two"]);
}

#[test]
fn the_current_session_is_the_one_of_the_current_application_with_its_text() {
    // Arrange
    let mut read = MediaRead::default();
    let this = read.begin(
        vec![listing(1, "browser"), listing(2, "browser")],
        Some("browser".into()),
    );
    read.answer(this, MediaAsked::Session(id(1)), text("Tab one", "A"));
    read.answer(this, MediaAsked::Session(id(2)), text("Tab two", "B"));

    // Act
    read.answer(this, MediaAsked::Current, text("Tab two", "B"));

    // Assert
    let current: Vec<bool> = read.sessions().iter().map(|s| s.current).collect();
    assert_eq!(current, [false, true]);
}

#[test]
fn until_the_current_session_answers_the_first_of_its_application_is_current() {
    // Arrange
    let mut read = MediaRead::default();
    let this = read.begin(
        vec![listing(1, "browser"), listing(2, "browser")],
        Some("browser".into()),
    );

    // Act
    read.answer(this, MediaAsked::Session(id(2)), text("Tab two", "B"));
    read.answer(this, MediaAsked::Session(id(1)), text("Tab one", "A"));

    // Assert
    let current: Vec<bool> = read.sessions().iter().map(|s| s.current).collect();
    assert_eq!(current, [true, false]);
}

#[test]
fn a_current_session_that_never_answers_costs_only_its_text() {
    // Arrange
    let mut read = MediaRead::default();
    let this = read.begin(vec![listing(1, "music")], Some("music".into()));

    // Act
    read.answer(this, MediaAsked::Session(id(1)), text("Song", "A"));

    // Assert
    assert_eq!(read.sessions(), [shown(1, "Song", "A", true)]);
}
