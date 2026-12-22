//! Which session counts as the current one (#314).

use super::{Current, Listing, current_of};

/// A session of `app` with `title` by `artist`.
fn session(app: &str, title: &str, artist: &str) -> Listing {
    Listing {
        app: app.into(),
        text: (title.into(), artist.into()),
    }
}

/// The current session: of `app`, with `title` by `artist`.
fn current(app: &str, title: &str, artist: &str) -> Current {
    Current {
        app: app.into(),
        text: Some((title.into(), artist.into())),
    }
}

#[test]
fn no_session_is_current_when_the_system_names_none() {
    // Arrange
    let listed = [session("music", "Song", "Band")];

    // Act
    let found = current_of(&listed, None);

    // Assert
    assert_eq!(found, None);
}

#[test]
fn no_session_is_current_when_its_application_is_not_listed() {
    // Arrange
    let listed = [session("music", "Song", "Band")];

    // Act
    let found = current_of(&listed, Some(&current("video", "Song", "Band")));

    // Assert
    assert_eq!(found, None);
}

#[test]
fn the_only_session_of_the_current_application_is_the_current_one() {
    // Arrange
    let listed = [
        session("video", "Clip", "Channel"),
        session("music", "Song", "Band"),
    ];

    // Act
    let found = current_of(&listed, Some(&current("music", "Other", "Other")));

    // Assert
    assert_eq!(found, Some(1));
}

#[test]
fn of_several_sessions_of_the_application_the_one_with_the_same_text_is_current() {
    // Arrange
    let listed = [
        session("browser", "Tab one", "A"),
        session("browser", "Tab two", "B"),
    ];

    // Act
    let found = current_of(&listed, Some(&current("browser", "Tab two", "B")));

    // Assert
    assert_eq!(found, Some(1));
}

#[test]
fn of_several_sessions_with_no_same_text_the_first_of_the_application_is_current() {
    // Arrange
    let listed = [
        session("music", "Song", "Band"),
        session("browser", "Tab one", "A"),
        session("browser", "Tab two", "B"),
    ];

    // Act
    let found = current_of(&listed, Some(&current("browser", "Tab three", "C")));

    // Assert
    assert_eq!(found, Some(1));
}

#[test]
fn of_several_sessions_with_text_that_cannot_be_read_the_first_is_current() {
    // Arrange
    let listed = [
        session("browser", "Tab one", "A"),
        session("browser", "Tab two", "B"),
    ];
    let unread = Current {
        app: "browser".into(),
        text: None,
    };

    // Act
    let found = current_of(&listed, Some(&unread));

    // Assert
    assert_eq!(found, Some(0));
}

#[test]
fn only_one_of_sessions_with_the_same_text_is_current() {
    // Arrange
    let listed = [
        session("browser", "Same", "A"),
        session("browser", "Same", "A"),
    ];

    // Act
    let found = current_of(&listed, Some(&current("browser", "Same", "A")));

    // Assert
    assert_eq!(found, Some(0));
}
