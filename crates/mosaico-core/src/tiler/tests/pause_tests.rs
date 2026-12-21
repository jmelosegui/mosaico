//! Pausing mosaico leaves the desktop to the user: new windows are not
//! tiled and nothing moves until it is resumed, which takes in what
//! opened meanwhile (#311).

use crate::config::{RuleAction, WindowRule};
use crate::id::wid;
use crate::tiler::tests::{FakeWindow, Harness};
use crate::tiler::{Effect, Input};
use crate::{Action, Rect, WindowEvent};

/// Windows 1 and 2 tiled on one monitor, window 1 focused, then paused.
fn paused() -> Harness {
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::TogglePause);
    h
}

/// Where the windows `ids` are once tiled together on one monitor, in
/// that order.
fn tiled_rects(ids: &[u64]) -> Vec<Rect> {
    let windows: Vec<(u64, usize)> = ids.iter().map(|&id| (id, 0)).collect();
    let h = Harness::new(1, &windows);
    ids.iter().map(|&id| h.rect_of(id)).collect()
}

fn rects(h: &Harness, ids: &[u64]) -> Vec<Rect> {
    ids.iter().map(|&id| h.rect_of(id)).collect()
}

/// Whether the last step moved or pre-placed any window.
fn moved_anything(h: &Harness) -> bool {
    h.effects
        .iter()
        .any(|e| matches!(e, Effect::Place { .. } | Effect::PrePlace { .. }))
}

/// Closes `id`: it leaves the desktop and is reported destroyed.
fn close(h: &mut Harness, id: u64) {
    h.desktop.windows.remove(&wid(id));
    h.event(WindowEvent::Destroyed { window: wid(id) });
}

fn rule(class: &str, action: RuleAction) -> WindowRule {
    WindowRule {
        match_class: Some(class.into()),
        match_title: None,
        match_path: None,
        action,
    }
}

#[test]
fn while_paused_a_new_window_is_not_tiled_and_nothing_moves() {
    // Arrange
    let mut h = paused();
    let before = rects(&h, &[1, 2]);

    // Act -- a window opens and takes focus
    h.open(99, 0);
    let opened = moved_anything(&h);
    h.event(WindowEvent::Focused { window: wid(99) });

    // Assert
    assert!(!opened, "the window was moved as it opened");
    assert!(!moved_anything(&h), "the window was moved as it took focus");
    assert_eq!(h.active(0), vec![1, 2]);
    assert_eq!(rects(&h, &[1, 2]), before);
    assert_eq!(h.rect_of(99), FakeWindow::app(0).rect);
}

#[test]
fn while_paused_a_window_created_before_it_is_shown_is_not_moved_toward_a_slot() {
    // Arrange
    let mut h = paused();
    let mut window = FakeWindow::app(0);
    window.visible = false;
    h.desktop.windows.insert(wid(99), window);

    // Act
    h.event(WindowEvent::Created { window: wid(99) });

    // Assert
    assert!(!moved_anything(&h));
    assert_eq!(h.rect_of(99), FakeWindow::app(0).rect);
}

#[test]
fn on_resume_a_window_opened_while_paused_is_tiled_and_the_others_make_room() {
    // Arrange
    let mut h = paused();
    h.open(99, 0);

    // Act
    h.action(Action::TogglePause);

    // Assert
    assert_eq!(h.active(0), vec![1, 2, 99]);
    assert_eq!(rects(&h, &[1, 2, 99]), tiled_rects(&[1, 2, 99]));
}

#[test]
fn on_resume_a_window_no_event_reported_is_tiled_too() {
    // Arrange -- window 99 opened while paused, and its reports were missed
    let mut h = paused();
    h.desktop.windows.insert(wid(99), FakeWindow::app(0));
    h.desktop.raise(wid(99));

    // Act
    h.action(Action::TogglePause);

    // Assert
    assert_eq!(h.active(0), vec![1, 2, 99]);
}

#[test]
fn while_paused_a_closed_window_leaves_the_layout_but_nothing_moves_until_resume() {
    // Arrange
    let mut h = Harness::new(1, &[(1, 0), (2, 0), (3, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::TogglePause);
    let before = rects(&h, &[1, 2]);

    // Act
    close(&mut h, 3);

    // Assert
    assert_eq!(h.active(0), vec![1, 2]);
    assert!(!moved_anything(&h));
    assert_eq!(rects(&h, &[1, 2]), before);

    // Act -- resumed, the hole is filled
    h.action(Action::TogglePause);

    // Assert
    assert_eq!(rects(&h, &[1, 2]), tiled_rects(&[1, 2]));
}

#[test]
fn a_window_opened_and_closed_while_paused_is_not_taken_in_on_resume() {
    // Arrange
    let mut h = paused();
    h.open(99, 0);
    close(&mut h, 99);

    // Act
    h.action(Action::TogglePause);

    // Assert
    assert_eq!(h.active(0), vec![1, 2]);
    assert_eq!(rects(&h, &[1, 2]), tiled_rects(&[1, 2]));
}

#[test]
fn while_paused_a_tiled_window_the_user_drags_stays_where_they_dropped_it() {
    // Arrange
    let mut h = paused();
    let dropped = Rect::new(300, 300, 500, 400);
    h.window(1).rect = dropped;

    // Act
    h.event(WindowEvent::Moved {
        window: wid(1),
        pointer: None,
    });

    // Assert
    assert!(!moved_anything(&h));
    assert_eq!(h.rect_of(1), dropped);
}

#[test]
fn while_paused_a_window_restored_from_minimized_is_not_tiled_until_resume() {
    // Arrange -- window 3 is minimized, so out of the layout
    let mut h = Harness::new(1, &[(1, 0), (2, 0), (3, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.window(3).minimized = true;
    h.event(WindowEvent::Minimized { window: wid(3) });
    h.action(Action::TogglePause);

    // Act
    h.window(3).minimized = false;
    h.event(WindowEvent::Restored { window: wid(3) });

    // Assert
    assert_eq!(h.active(0), vec![1, 2]);
    assert!(!moved_anything(&h));

    // Act
    h.action(Action::TogglePause);

    // Assert
    assert_eq!(h.active(0), vec![1, 2, 3]);
}

#[test]
fn on_resume_the_rules_decide_as_usual() {
    // Arrange -- one window the rules ignore and one they float open
    // while paused
    let mut h = paused();
    h.step(Input::Rules(vec![
        rule("Skip", RuleAction::Ignore),
        rule("Tool", RuleAction::Float),
    ]));
    for (id, class) in [(98, "Skip"), (99, "Tool")] {
        let mut window = FakeWindow::app(0);
        if let Some(facts) = window.facts.as_mut() {
            facts.class = class.into();
        }
        h.desktop.windows.insert(wid(id), window);
        h.desktop.raise(wid(id));
        h.event(WindowEvent::Created { window: wid(id) });
    }
    assert_eq!(h.workspace(0, 0).floating(), &[], "setup: not floated yet");

    // Act
    h.action(Action::TogglePause);

    // Assert
    assert_eq!(h.active(0), vec![1, 2]);
    assert_eq!(h.workspace(0, 0).floating(), &[wid(99)]);
}

#[test]
fn without_a_pause_a_new_window_is_tiled_at_once() {
    // Arrange -- paused and resumed
    let mut h = paused();
    h.action(Action::TogglePause);

    // Act
    h.open(99, 0);

    // Assert
    assert_eq!(h.active(0), vec![1, 2, 99]);
    assert_eq!(rects(&h, &[1, 2, 99]), tiled_rects(&[1, 2, 99]));
}

#[test]
fn on_resume_a_window_opened_with_focus_on_a_monocle_workspace_fills_it() {
    // Arrange -- monocle on, then window 99 opens and takes focus while
    // paused
    let mut h = paused();
    h.action(Action::TogglePause);
    h.action(Action::ToggleMonocle);
    h.action(Action::TogglePause);
    h.open(99, 0);
    h.event(WindowEvent::Focused { window: wid(99) });

    // Act
    h.action(Action::TogglePause);

    // Assert -- as when it opens while running: the newest window fills
    // the monocle workspace
    let ws = h.workspace(0, 0);
    assert!(ws.monocle(), "monocle was left");
    assert_eq!(ws.monocle_window(), Some(wid(99)));
}
