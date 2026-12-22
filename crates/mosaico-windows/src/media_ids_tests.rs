//! What numbers the media sessions (#314).

use std::collections::HashSet;

use mosaico_core::bar::MediaSessionId;

use super::Ids;

/// The application ids, as the system lists them.
fn apps(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

#[test]
fn no_applications_get_no_ids() {
    // Arrange
    let mut ids = Ids::default();

    // Act
    let assigned = ids.assign(&[]);

    // Assert
    assert!(assigned.is_empty());
}

#[test]
fn an_application_keeps_its_id_across_calls() {
    // Arrange
    let mut ids = Ids::default();
    let first = ids.assign(&apps(&["player"]));

    // Act
    let second = ids.assign(&apps(&["player"]));

    // Assert
    assert_eq!(first, second);
}

#[test]
fn applications_keep_their_ids_in_whatever_order_they_are_listed() {
    // Arrange
    let mut ids = Ids::default();
    let first = ids.assign(&apps(&["music", "video"]));

    // Act
    let second = ids.assign(&apps(&["video", "music"]));

    // Assert
    assert_eq!(second, vec![first[1], first[0]]);
}

#[test]
fn two_applications_get_different_ids() {
    // Arrange
    let mut ids = Ids::default();

    // Act
    let assigned = ids.assign(&apps(&["music", "video"]));

    // Assert
    assert_ne!(assigned[0], assigned[1]);
}

#[test]
fn two_sessions_of_one_application_get_different_ids_and_keep_them() {
    // Arrange
    let mut ids = Ids::default();
    let first = ids.assign(&apps(&["browser", "browser"]));

    // Act
    let second = ids.assign(&apps(&["browser", "browser"]));

    // Assert
    assert_ne!(first[0], first[1]);
    assert_eq!(first, second);
}

#[test]
fn an_application_that_left_and_came_back_gets_an_id_none_had_before() {
    // Arrange
    let mut ids = Ids::default();
    let mut seen: HashSet<MediaSessionId> = HashSet::new();
    seen.extend(ids.assign(&apps(&["music", "video"])));
    seen.extend(ids.assign(&apps(&["video"])));

    // Act
    let back = ids.assign(&apps(&["music", "video"]));

    // Assert
    assert!(!seen.contains(&back[0]));
    assert!(seen.contains(&back[1]));
}
