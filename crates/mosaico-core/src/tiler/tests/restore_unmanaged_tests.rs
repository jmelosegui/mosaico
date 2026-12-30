//! A window the tiler did not manage that is first managed as it is
//! restored (#341).
//!
//! It was open, and seen minimized, so it is not a window being opened:
//! it comes back on the monitor it is on, whichever of its restore and
//! its focus is reported first.

use crate::config::{RuleAction, WindowRule};

use super::*;

/// Two monitors: window 1 on monitor 0, focused, and window 2 on
/// monitor 1. Window 99 opened on monitor 1 without a caption, so it
/// was not managed, was minimized, and a rule that tiles it was added
/// while it was.
fn opted_in_while_minimized() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    let mut window = FakeWindow::app(1);
    if let Some(facts) = window.facts.as_mut() {
        facts.class = "Slicer".into();
        facts.has_caption = false;
    }
    h.desktop.windows.insert(wid(99), window);
    h.event(WindowEvent::Created { window: wid(99) });
    h.window(99).minimized = true;
    h.event(WindowEvent::Minimized { window: wid(99) });
    h.step(Input::Rules(vec![WindowRule {
        match_class: Some("Slicer".into()),
        match_title: None,
        match_path: None,
        action: RuleAction::Tile,
    }]));
    assert_eq!(h.active(1), vec![2], "setup: not taken in while minimized");
    h
}

#[test]
fn it_comes_back_on_its_monitor_when_its_focus_is_reported_first() {
    // Arrange
    let mut h = opted_in_while_minimized();

    // Act -- the user restores it from the taskbar
    h.window(99).minimized = false;
    h.event(WindowEvent::Focused { window: wid(99) });
    h.event(WindowEvent::Restored { window: wid(99) });

    // Assert -- on monitor 1, where it is, not on the focused monitor
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn it_comes_back_on_its_monitor_when_its_restore_is_reported_first() {
    // Arrange
    let mut h = opted_in_while_minimized();

    // Act
    h.window(99).minimized = false;
    h.event(WindowEvent::Restored { window: wid(99) });
    h.event(WindowEvent::Focused { window: wid(99) });

    // Assert
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn it_has_focus_once_it_is_back() {
    // Arrange
    let mut h = opted_in_while_minimized();

    // Act
    h.window(99).minimized = false;
    h.event(WindowEvent::Focused { window: wid(99) });
    h.event(WindowEvent::Restored { window: wid(99) });

    // Assert -- the user asked for it
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
}
