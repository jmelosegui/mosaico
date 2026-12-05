//! A window that comes into view without being shown again (#278).
//!
//! Some applications show a window before they let it be seen: that is a
//! window being opened. A window that comes into view without a show
//! reported was open already.

use super::*;

/// Two monitors: window 1 on monitor 0, focused, and window 2 on
/// monitor 1.
fn two_monitors() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h
}

#[test]
fn a_window_shown_out_of_view_opens_on_the_focused_monitor_once_revealed() {
    // Arrange -- #278: Telegram, opened again from the tray, is shown
    // while it is still out of view, on monitor 1 where it was
    let mut h = two_monitors();
    let mut window = FakeWindow::app(1);
    window.cloaked = true;
    h.desktop.windows.insert(wid(99), window);
    h.event(WindowEvent::Created { window: wid(99) });
    assert_eq!(h.active(1), vec![2], "setup: not taken in out of view");

    // Act
    h.window(99).cloaked = false;
    h.event(WindowEvent::Revealed { window: wid(99) });

    // Assert -- a window being opened
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
}

#[test]
fn a_window_revealed_without_a_show_is_taken_in_where_it_is() {
    // Arrange -- window 99 is open on monitor 1, out of view, and no show
    // of it was reported
    let mut h = two_monitors();
    h.desktop.windows.insert(wid(99), FakeWindow::app(1));

    // Act
    h.event(WindowEvent::Revealed { window: wid(99) });

    // Assert -- not opened: it stays on its monitor and takes no focus
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

#[test]
fn a_minimized_window_that_is_revealed_is_left_alone() {
    // Arrange -- mosaico showed a window it had hidden, which minimized
    // itself meanwhile and was dropped
    let mut h = two_monitors();
    let mut window = FakeWindow::app(0);
    window.minimized = true;
    h.desktop.windows.insert(wid(99), window);

    // Act
    h.event(WindowEvent::Revealed { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

#[test]
fn a_managed_window_revealed_on_a_workspace_out_of_view_stays_there() {
    // Arrange -- window 1 is on workspace 1, and the user went to
    // workspace 2; a reveal of window 1 comes in late, from when mosaico
    // showed it again before the switch
    let mut h = Harness::new(1, &[(1, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::GoToWorkspace(2));
    let window = h.window(1);
    window.visible = true;
    window.cloaked = false;
    window.minimized = false;

    // Act
    h.event(WindowEvent::Revealed { window: wid(1) });

    // Assert
    assert_eq!(h.active(0), Vec::<u64>::new());
    assert_eq!(h.workspace(0, 0).windows(), &[wid(1)]);
}
