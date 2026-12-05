use super::*;

#[test]
fn an_icon_the_shell_refuses_at_first_is_asked_for_again() {
    // Arrange -- #272: at logon the daemon starts before the notification
    // area is ready, and the shell refuses the icon.
    let mut presence = IconPresence::default();

    // Act
    let next = presence.added(false);

    // Assert
    assert!(matches!(next, AddNext::RetryIn(_)), "{next:?}");
    assert!(!presence.is_shown());
}

#[test]
fn an_icon_the_shell_refuses_until_it_is_ready_ends_up_shown() {
    // Arrange
    let mut presence = IconPresence::default();
    presence.added(false);
    presence.added(false);

    // Act
    let next = presence.added(true);

    // Assert
    assert_eq!(next, AddNext::Wait);
    assert!(presence.is_shown());
}

#[test]
fn an_icon_the_shell_refuses_after_it_restarted_is_asked_for_again() {
    // Arrange
    let mut presence = IconPresence::default();
    presence.added(true);
    presence.shell_restarted();

    // Act
    let next = presence.added(false);

    // Assert
    assert!(matches!(next, AddNext::RetryIn(_)), "{next:?}");
    assert!(!presence.is_shown());
}

#[test]
fn an_icon_the_shell_adds_needs_nothing_more() {
    // Arrange -- the near miss: a shell that is ready
    let mut presence = IconPresence::default();

    // Act
    let next = presence.added(true);

    // Assert
    assert_eq!(next, AddNext::Wait);
    assert!(presence.is_shown());
}

#[test]
fn a_late_retry_the_shell_refuses_for_an_icon_it_has_leaves_it_shown() {
    // Arrange -- a retry already queued when the icon was added runs
    // anyway, and the shell refuses to add an icon it already has.
    let mut presence = IconPresence::default();
    presence.added(false);
    presence.added(true);

    // Act
    let next = presence.added(false);

    // Assert -- no retries against the icon on screen.
    assert_eq!(next, AddNext::Wait);
    assert!(presence.is_shown());
}
