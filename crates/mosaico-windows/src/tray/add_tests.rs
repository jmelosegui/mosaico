use mosaico_core::Error;
use windows::Win32::UI::Shell::{NIM_ADD, NIM_DELETE, NIM_SETVERSION};

use super::*;

/// Runs `add_icon` against a shell that refuses `refused`, and returns
/// what it was asked, in order, and the outcome.
fn add_with_refused(refused: NOTIFY_ICON_MESSAGE) -> (Vec<NOTIFY_ICON_MESSAGE>, Result<()>) {
    let mut asked = Vec::new();
    let outcome = add_icon(|message, operation| {
        asked.push(message);
        if message == refused {
            Err(Error::platform(operation, "the shell refused the request"))
        } else {
            Ok(())
        }
    });
    (asked, outcome)
}

#[test]
fn an_icon_whose_version_is_refused_is_removed_so_a_retry_can_add_it() {
    // Arrange -- the shell adds the icon but refuses its version: the
    // icon exists, so every later add of it would be refused.

    // Act
    let (asked, outcome) = add_with_refused(NIM_SETVERSION);

    // Assert
    assert!(outcome.is_err());
    assert_eq!(asked, [NIM_ADD, NIM_SETVERSION, NIM_DELETE]);
}

#[test]
fn an_icon_the_shell_refuses_to_add_is_not_set_up_or_removed() {
    // Act
    let (asked, outcome) = add_with_refused(NIM_ADD);

    // Assert
    assert!(outcome.is_err());
    assert_eq!(asked, [NIM_ADD]);
}

#[test]
fn an_icon_the_shell_takes_is_added_and_set_up() {
    // Act -- a shell that refuses nothing it is asked here
    let (asked, outcome) = add_with_refused(NIM_DELETE);

    // Assert
    assert!(outcome.is_ok());
    assert_eq!(asked, [NIM_ADD, NIM_SETVERSION]);
}
