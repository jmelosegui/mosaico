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
fn a_late_reveal_of_a_window_hidden_again_leaves_it_on_its_workspace() {
    // Arrange -- window 1 is on workspace 1, and the user went to
    // workspace 2, which hid it again; a reveal of window 1 comes in late,
    // from when mosaico showed it before the switch
    let mut h = Harness::new(1, &[(1, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::GoToWorkspace(2));
    assert!(h.window(1).cloaked, "setup: hidden by the switch");

    // Act
    h.event(WindowEvent::Revealed { window: wid(1) });

    // Assert
    assert_eq!(h.active(0), Vec::<u64>::new());
    assert_eq!(h.workspace(0, 0).windows(), &[wid(1)]);
}

#[test]
fn a_managed_window_revealed_on_a_workspace_out_of_view_brings_it_into_view() {
    // Arrange -- the browser is on workspace 1 and the user is on
    // workspace 2, in the terminal; clicking a link there makes the
    // browser bring itself into view, without the focus the system keeps
    // from it
    let mut h = Harness::new(1, &[(1, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::GoToWorkspace(2));
    h.desktop.windows.insert(wid(2), FakeWindow::app(0));
    h.event(WindowEvent::Created { window: wid(2) });
    h.event(WindowEvent::Focused { window: wid(2) });
    assert_eq!(h.active(0), vec![2], "setup: on workspace 2");
    assert!(h.window(1).cloaked, "setup: the browser is out of view");

    // Act
    h.window(1).cloaked = false;
    h.event(WindowEvent::Revealed { window: wid(1) });

    // Assert -- its workspace comes into view, with it focused, as when
    // it is picked from the taskbar
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.workspace(0, 1).windows(), &[wid(2)]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

/// Window 1 on workspace 1, out of view, uncloaked but kept out of view
/// some other way by `out_of_view`, as by another hiding strategy, and
/// window 2 focused on workspace 2.
fn uncloaked_out_of_view(out_of_view: impl FnOnce(&mut FakeWindow)) -> Harness {
    let mut h = Harness::new(1, &[(1, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::GoToWorkspace(2));
    h.desktop.windows.insert(wid(2), FakeWindow::app(0));
    h.event(WindowEvent::Created { window: wid(2) });
    h.event(WindowEvent::Focused { window: wid(2) });
    let window = h.window(1);
    window.cloaked = false;
    out_of_view(window);
    h
}

#[test]
fn a_managed_window_revealed_while_minimized_leaves_its_workspace_out_of_view() {
    // Arrange -- #293: a reveal of a window it showed comes in late, after
    // a switch away minimized it
    let mut h = uncloaked_out_of_view(|w| w.minimized = true);

    // Act
    h.event(WindowEvent::Revealed { window: wid(1) });

    // Assert -- it did not come into view
    assert_eq!(h.active(0), vec![2]);
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
}

#[test]
fn a_managed_window_revealed_while_hidden_leaves_its_workspace_out_of_view() {
    // Arrange -- #293: as above, with the switch away hiding it
    let mut h = uncloaked_out_of_view(|w| w.visible = false);

    // Act
    h.event(WindowEvent::Revealed { window: wid(1) });

    // Assert
    assert_eq!(h.active(0), vec![2]);
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
}
