//! Reloading the window rules while a window they now manage is open
//! (#340).
//!
//! A window without a caption is left alone unless a rule opts it in.
//! A rule added while it is open applies to it right away, where it is.

use crate::config::{RuleAction, WindowRule};

use super::*;

/// Two monitors: window 1 on monitor 0, focused, window 2 on monitor 1,
/// and window 99 open on monitor 1 without a caption, so not managed.
fn with_an_unmanaged_window() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    let mut window = FakeWindow::app(1);
    if let Some(facts) = window.facts.as_mut() {
        facts.class = "Slicer".into();
        facts.has_caption = false;
    }
    h.desktop.windows.insert(wid(99), window);
    h.event(WindowEvent::Created { window: wid(99) });
    assert_eq!(h.active(1), vec![2], "setup: window 99 is not managed");
    h
}

/// A rule that does `action` with window 99.
fn rule(action: RuleAction) -> Vec<WindowRule> {
    vec![WindowRule {
        match_class: Some("Slicer".into()),
        match_title: None,
        match_path: None,
        action,
    }]
}

#[test]
fn an_open_window_the_new_rules_tile_is_taken_in_at_once() {
    // Arrange
    let mut h = with_an_unmanaged_window();

    // Act
    h.step(Input::Rules(rule(RuleAction::Tile)));

    // Assert
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn it_is_taken_in_on_the_monitor_it_is_on_and_takes_no_focus() {
    // Arrange -- the focused monitor is 0, the window is on monitor 1
    let mut h = with_an_unmanaged_window();

    // Act
    h.step(Input::Rules(rule(RuleAction::Tile)));

    // Assert -- it was open already, so it is not opened where the
    // user is
    assert_eq!(h.active(0), vec![1]);
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
}

#[test]
fn an_open_window_the_new_rules_float_floats_at_once() {
    // Arrange
    let mut h = with_an_unmanaged_window();

    // Act
    h.step(Input::Rules(rule(RuleAction::Float)));

    // Assert
    assert_eq!(h.workspace(1, 0).floating(), &[wid(99)]);
    assert_eq!(h.active(1), vec![2]);
}

#[test]
fn a_minimized_window_the_new_rules_tile_waits_for_its_restore() {
    // Arrange
    let mut h = with_an_unmanaged_window();
    h.window(99).minimized = true;
    h.event(WindowEvent::Minimized { window: wid(99) });

    // Act
    h.step(Input::Rules(rule(RuleAction::Tile)));

    // Assert
    assert_eq!(h.active(1), vec![2]);
}

#[test]
fn an_open_window_the_new_rules_still_ignore_is_left_alone() {
    // Arrange
    let mut h = with_an_unmanaged_window();

    // Act -- a rule for another window
    h.step(Input::Rules(vec![WindowRule {
        match_class: Some("Other".into()),
        match_title: None,
        match_path: None,
        action: RuleAction::Tile,
    }]));

    // Assert
    assert_eq!(h.active(1), vec![2]);
    assert!(h.effects.is_empty(), "nothing changed: {:?}", h.effects);
}

#[test]
fn a_window_the_rules_managed_all_along_is_not_taken_in_by_a_reload() {
    // Arrange -- window 98 has a caption and is open, and nothing of it
    // was reported yet: its show is still to be handled
    let mut h = with_an_unmanaged_window();
    h.desktop.windows.insert(wid(98), FakeWindow::app(1));

    // Act
    h.step(Input::Rules(rule(RuleAction::Tile)));

    // Assert -- only the window the new rules opted in
    assert_eq!(h.active(1), vec![2, 99]);
}

#[test]
fn one_that_has_the_system_focus_is_the_focused_window_once_taken_in() {
    // Arrange -- the user works in window 99, which the tiler does not
    // follow while the rules ignore it
    let mut h = with_an_unmanaged_window();
    h.desktop.focused = Some(wid(99));
    h.event(WindowEvent::Focused { window: wid(99) });
    assert_eq!(
        h.tiler.focused_window(),
        Some(wid(1)),
        "setup: not followed"
    );

    // Act
    h.step(Input::Rules(rule(RuleAction::Tile)));

    // Assert -- the tiler says what the system says
    assert_eq!(h.tiler.focused_window(), Some(wid(99)));
    assert_eq!(h.tiler.focused_monitor(), 1);
}
