//! The window monocle shows stays on its workspace: sending it to another
//! does nothing until monocle ends (#291).

use super::*;

#[test]
fn sending_the_monocle_window_to_another_workspace_does_nothing() {
    // Arrange -- window 1 fills the monitor in monocle, window 2 behind.
    // Window 1 has focus at the start.
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.action(Action::ToggleMonocle);
    let front = h.rect_of(1);

    // Act
    let sent = h.action(Action::SendToWorkspace(2)).to_vec();

    // Assert -- #291: window 1 used to go to workspace 2, and the monitor
    // with it. It stays in monocle where it is.
    assert_eq!(sent, Vec::<Effect>::new());
    assert_eq!(h.tiler.monitors()[0].active_workspace(), 0);
    let ws = h.workspace(0, 0);
    assert_eq!(ws.windows(), [wid(1), wid(2)]);
    assert!(ws.monocle());
    assert_eq!(ws.monocle_window(), Some(wid(1)));
    assert!(h.workspace(0, 1).is_empty());
    assert_eq!(h.rect_of(1), front);
}

#[test]
fn once_monocle_ends_the_window_is_sent() {
    // Arrange
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.action(Action::ToggleMonocle);
    h.action(Action::ToggleMonocle);

    // Act
    h.action(Action::SendToWorkspace(2));

    // Assert
    assert_eq!(h.tiler.monitors()[0].active_workspace(), 1);
    assert_eq!(h.workspace(0, 1).windows(), [wid(1)]);
    assert_eq!(h.workspace(0, 0).windows(), [wid(2)]);
}
