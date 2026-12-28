//! A new window opens on the focused monitor, whatever reports it first
//! (#274).
//!
//! A window created hidden is moved toward its slot on the focused
//! monitor without waiting for its application, so until that move lands
//! the platform still reports it where the system created it. Some
//! applications set their title, or take focus, before their show is
//! handled, and the window is taken in from that report instead.

use crate::config::{RuleAction, WindowRule};

use super::*;

/// Two monitors: window 1 on monitor 0, focused, and window 2 on
/// monitor 1. Window 99 is created hidden where the system put it, on
/// monitor 1.
fn created_hidden_on_the_other_monitor() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    let mut hidden = FakeWindow::app(1);
    hidden.visible = false;
    h.desktop.windows.insert(wid(99), hidden);
    h.event(WindowEvent::Created { window: wid(99) });
    h.window(99).visible = true;
    h
}

#[test]
fn a_new_window_taken_in_on_its_title_opens_on_the_focused_monitor() {
    // Arrange -- #274: Chrome sets its title before its show is handled
    let mut h = created_hidden_on_the_other_monitor();

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });
    h.event(WindowEvent::Created { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.tiler.focused_monitor(), 0);
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
}

#[test]
fn a_new_window_taken_in_on_its_focus_opens_on_the_focused_monitor() {
    // Arrange
    let mut h = created_hidden_on_the_other_monitor();

    // Act
    h.event(WindowEvent::Focused { window: wid(99) });
    h.event(WindowEvent::Created { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.tiler.focused_monitor(), 0);
}

#[test]
fn a_new_window_opens_on_the_focused_monitor_while_the_other_shows_an_empty_workspace() {
    // Arrange -- #274 as reported: monitor 1 on workspace 2, empty
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.action(Action::GoToWorkspace(2));
    // The user goes back to window 1, with the pointer over it.
    h.desktop.cursor = Some((100, 100));
    h.event(WindowEvent::Focused { window: wid(1) });
    assert_eq!(h.tiler.focused_monitor(), 0, "setup: monitor 0 has focus");
    let mut hidden = FakeWindow::app(1);
    hidden.visible = false;
    h.desktop.windows.insert(wid(99), hidden);
    h.event(WindowEvent::Created { window: wid(99) });
    h.window(99).visible = true;

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });
    h.event(WindowEvent::Created { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), Vec::<u64>::new());
    assert_eq!(h.workspace(1, 0).windows(), &[wid(2)]);
}

/// Two monitors: window 1 on monitor 0, focused, and window 2 on
/// monitor 1. Window 99 is on screen on monitor 1, where its application
/// opened it, and nothing was reported of it yet.
fn shown_on_the_other_monitor_before_any_report() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.desktop.windows.insert(wid(99), FakeWindow::app(1));
    h
}

#[test]
fn a_new_window_whose_title_is_handled_before_its_show_opens_on_the_focused_monitor() {
    // Arrange -- #332: Explorer reports its title before its show, and
    // the window is on screen by the time a daemon that fell behind
    // handles the title
    let mut h = shown_on_the_other_monitor_before_any_report();

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });
    h.event(WindowEvent::Created { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.tiler.focused_monitor(), 0);
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
}

#[test]
fn a_new_window_whose_focus_is_handled_before_its_show_opens_on_the_focused_monitor() {
    // Arrange -- #332
    let mut h = shown_on_the_other_monitor_before_any_report();

    // Act
    h.event(WindowEvent::Focused { window: wid(99) });
    h.event(WindowEvent::Created { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1, 99]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.tiler.focused_monitor(), 0);
}

#[test]
fn a_window_shown_again_whose_title_is_handled_before_its_show_opens_on_the_focused_monitor() {
    // Arrange -- #332: window 2 was there at the start, and its
    // application hid it, as when it is closed to the tray
    let mut h = Harness::new(2, &[(1, 0), (2, 1), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.window(2).visible = false;
    h.event(WindowEvent::Hidden { window: wid(2) });
    assert_eq!(h.active(1), vec![3], "setup: dropped once hidden");
    h.window(2).visible = true;

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(2) });
    h.event(WindowEvent::Created { window: wid(2) });

    // Assert -- opened, as when its show is handled first
    assert_eq!(h.active(0), vec![1, 2]);
    assert_eq!(h.active(1), vec![3]);
}

#[test]
fn a_window_there_at_the_start_is_taken_in_on_the_monitor_it_is_on() {
    // Arrange -- the near miss: window 99 was on screen when the tiler
    // started, ruled out by the platform until it has a title
    let windows = [(1, 0), (2, 1), (99, 1)];
    let mut h = Harness::found(Settings::with_gap(8), 2, &windows, |desktop| {
        if let Some(untitled) = desktop.windows.get_mut(&wid(99)) {
            untitled.facts = None;
        }
    });
    h.event(WindowEvent::Focused { window: wid(1) });
    assert_eq!(h.active(1), vec![2], "setup: not taken in at the start");
    h.window(99).facts = FakeWindow::app(1).facts;

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });

    // Assert -- not opened: it stays on its monitor and takes no focus
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

#[test]
fn a_window_minimized_at_the_start_is_left_alone_when_its_title_changes() {
    // Arrange -- a minimized window is not on screen at the start, and a
    // title it sets is not it being opened
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    let mut minimized = FakeWindow::app(1);
    minimized.minimized = true;
    h.desktop.windows.insert(wid(99), minimized);

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.focus_request(), None);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

#[test]
fn a_window_the_rules_let_go_and_take_back_is_taken_in_on_the_monitor_it_is_on() {
    // Arrange -- window 99 opened on monitor 1 while running, the rules
    // let go of it, which leaves it on screen, and then manage it again
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.open(99, 1);
    h.event(WindowEvent::Focused { window: wid(1) });
    assert_eq!(h.active(1), vec![2, 99], "setup: opened on monitor 1");
    if let Some(facts) = h.window(99).facts.as_mut() {
        facts.class = "Excluded".into();
    }
    h.step(Input::Rules(vec![WindowRule {
        match_class: Some("Excluded".into()),
        match_title: None,
        match_path: None,
        action: RuleAction::Ignore,
    }]));
    assert_eq!(h.active(1), vec![2], "setup: let go");
    h.step(Input::Rules(Vec::new()));

    // Act
    h.event(WindowEvent::TitleChanged { window: wid(99) });

    // Assert -- not opened: it stays on its monitor and takes no focus
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

#[test]
fn a_new_window_given_the_id_of_one_that_closed_unreported_opens_on_the_focused_monitor() {
    // Arrange -- window 3 was there at the start and closes without a
    // report, which the next layout of its monitor finds
    let mut h = Harness::new(2, &[(1, 0), (2, 1), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.desktop.windows.remove(&wid(3));
    h.action(Action::Retile);
    assert_eq!(h.active(1), vec![2], "setup: found gone");
    h.desktop.windows.insert(wid(3), FakeWindow::app(1));

    // Act -- a new window gets its id, and its title is handled first
    h.event(WindowEvent::TitleChanged { window: wid(3) });
    h.event(WindowEvent::Created { window: wid(3) });

    // Assert
    assert_eq!(h.active(0), vec![1, 3]);
    assert_eq!(h.active(1), vec![2]);
}
