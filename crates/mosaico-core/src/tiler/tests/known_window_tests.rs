//! A window known to be on screen is taken in where it is (#332).
//!
//! Only a window that turns up on screen with nothing known of it is a
//! new one. One the tiler saw before, which has not left the screen
//! since, is taken in on the monitor it is on.

use super::*;

/// Two monitors: window 1 on monitor 0, focused, and window 2 on
/// monitor 1.
fn two_monitors() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h
}

#[test]
fn a_window_restored_with_its_focus_reported_first_stays_on_its_monitor() {
    // Arrange -- window 99 opened on monitor 1 while running, and was
    // minimized, which takes it out of the layout
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.open(99, 1);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.window(99).minimized = true;
    h.event(WindowEvent::Minimized { window: wid(99) });
    assert_eq!(h.active(1), vec![2], "setup: dropped once minimized");

    // Act -- restored, as from the task switcher, which reports its focus
    // before its restore
    h.window(99).minimized = false;
    h.event(WindowEvent::Focused { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn a_window_found_minimized_and_restored_with_its_focus_first_stays_on_its_monitor() {
    // Arrange -- window 99 opened on monitor 1 while running, and was
    // minimized without a report, which the next layout finds
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.open(99, 1);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.window(99).minimized = true;
    h.action(Action::Retile);
    assert_eq!(h.active(1), vec![2], "setup: found minimized");

    // Act
    h.window(99).minimized = false;
    h.event(WindowEvent::Focused { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn a_window_minimized_at_the_start_and_restored_with_its_focus_first_stays_on_its_monitor() {
    // Arrange -- minimized windows are not listed at the start; this one
    // sets a title meanwhile
    let mut h = two_monitors();
    let mut minimized = FakeWindow::app(1);
    minimized.minimized = true;
    h.desktop.windows.insert(wid(99), minimized);
    h.event(WindowEvent::TitleChanged { window: wid(99) });

    // Act
    h.window(99).minimized = false;
    h.event(WindowEvent::Focused { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn a_window_opened_while_paused_and_managed_later_stays_on_its_monitor() {
    // Arrange -- window 99 opens on monitor 1 while paused, ruled out by
    // the platform until it has a title, so the resume leaves it
    let mut h = two_monitors();
    h.action(Action::TogglePause);
    let mut untitled = FakeWindow::app(1);
    untitled.facts = None;
    h.desktop.windows.insert(wid(99), untitled);
    h.event(WindowEvent::Created { window: wid(99) });
    h.action(Action::TogglePause);
    assert_eq!(h.active(1), vec![2], "setup: not taken in on resume");
    h.window(99).facts = FakeWindow::app(1).facts;

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });

    // Assert -- not opened: it stays on its monitor and takes no focus
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

/// Two monitors: window 1 on monitor 0, focused, and windows 2 and 99 on
/// monitor 1, window 99 opened while running and minimized since.
fn minimized_on_the_other_monitor() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.open(99, 1);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.window(99).minimized = true;
    h.event(WindowEvent::Minimized { window: wid(99) });
    assert_eq!(h.active(1), vec![2], "setup: dropped once minimized");
    h
}

#[test]
fn a_window_restored_with_its_restore_reported_first_comes_back_on_its_monitor() {
    // Arrange -- #334: the user is on monitor 0 and restores window 99
    // from the taskbar; the system puts it back where it was
    let mut h = minimized_on_the_other_monitor();
    h.window(99).minimized = false;

    // Act
    h.event(WindowEvent::Restored { window: wid(99) });

    // Assert -- back on its monitor, with the focus the user gave it
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
    assert_eq!(h.tiler.focused_monitor(), 1);
    assert_eq!(h.focus_request(), Some(99));
}

#[test]
fn a_window_restored_comes_back_on_its_monitor_whichever_report_comes_first() {
    // Arrange -- #334: the focus is reported before the restore
    let mut h = minimized_on_the_other_monitor();
    h.window(99).minimized = false;

    // Act
    h.event(WindowEvent::Focused { window: wid(99) });
    h.event(WindowEvent::Restored { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
    assert_eq!(h.tiler.focused_monitor(), 1);
}

#[test]
fn a_window_never_seen_that_is_restored_opens_on_the_focused_monitor() {
    // Arrange -- the near miss: window 99 started minimized on monitor 1
    // and nothing was reported of it, so its restore is it being opened
    let mut h = two_monitors();
    h.desktop.windows.insert(wid(99), FakeWindow::app(1));

    // Act
    h.event(WindowEvent::Restored { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
}

/// One monitor in monocle on window 1, with window 2 minimized before
/// that and back on screen now.
fn restored_into_monocle() -> Harness {
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.window(2).minimized = true;
    h.event(WindowEvent::Minimized { window: wid(2) });
    h.action(Action::ToggleMonocle);
    assert!(h.workspace(0, 0).monocle(), "setup: in monocle");
    h.window(2).minimized = false;
    h
}

#[test]
fn a_window_restored_into_monocle_fills_it_with_its_restore_reported_first() {
    // Arrange
    let mut h = restored_into_monocle();

    // Act
    h.event(WindowEvent::Restored { window: wid(2) });
    h.event(WindowEvent::Focused { window: wid(2) });

    // Assert
    assert!(h.workspace(0, 0).monocle());
    assert_eq!(h.workspace(0, 0).monocle_window(), Some(wid(2)));
    assert_eq!(h.rect_of(2), h.rect_of(1), "it fills the monitor");
}

#[test]
fn a_window_restored_into_monocle_fills_it_with_its_focus_reported_first() {
    // Arrange -- #334: the same, whichever report comes first
    let mut h = restored_into_monocle();

    // Act
    h.event(WindowEvent::Focused { window: wid(2) });
    h.event(WindowEvent::Restored { window: wid(2) });

    // Assert
    assert!(h.workspace(0, 0).monocle());
    assert_eq!(h.workspace(0, 0).monocle_window(), Some(wid(2)));
    assert_eq!(h.rect_of(2), h.rect_of(1), "it fills the monitor");
}
