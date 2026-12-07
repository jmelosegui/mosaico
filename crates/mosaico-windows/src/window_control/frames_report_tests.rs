//! The reports of where a window is that let its next frame go, on hidden
//! windows of threads of the test's own: Windows reports each frame once
//! the window's thread gets to it, even one that leaves the window where
//! it was, and never before.

use super::super::posting::{outer_rect, post as post_move};
use super::reports::{count, pass_on_within};
use super::*;
use crate::window::test_threads::{ThreadWindow, within_two_seconds};
use crate::window::test_windows::Takes;

#[test]
fn a_frame_that_leaves_the_window_where_it_is_is_reported_once_its_thread_gets_to_it() {
    // Arrange -- the window's thread handles nothing until told to.
    let Some(owned) = ThreadWindow::new() else {
        return;
    };
    let window = owned.id();
    let win = Window::from_id(window);
    count(window);
    let at = outer_rect(win).expect("the window exists");

    // Act
    post_move(win, &at).expect("the system took the post");
    let early = count(window);
    owned.pump();
    let reported = within_two_seconds(|| count(window) > 0);
    drop(owned);

    // Assert
    assert_eq!(early, 0);
    assert!(reported, "the frame was never reported");
}

/// Posts frames to a window that takes its moves as `takes`, each once the
/// report of the one before is passed on, as the daemon passes it on, and
/// returns what was found of each and whether each was reported.
fn frames_reported(takes: Takes) -> Option<Vec<(FrameOutcome, bool)>> {
    let owned = ThreadWindow::taking(takes)?;
    owned.pump();
    let window = owned.id();
    let control = Win32WindowControl::default();
    count(window);
    let mut found = Vec::new();
    for step in 0..5 {
        let rect = Rect::new(40 + 8 * step, 30, 250 + 5 * step, 90);
        let outcome = post(&control, frame(window, rect, step == 0));
        found.push((outcome, pass_on_within(&control, window)));
    }
    drop(owned);
    Some(found)
}

/// Asserts that every frame of `found` was posted and reported.
fn assert_each_posted_and_reported(found: &[(FrameOutcome, bool)]) {
    let handled = |(outcome, reported): &(FrameOutcome, bool)| {
        matches!(outcome, FrameOutcome::Handled { .. }) && *reported
    };
    assert!(found.iter().all(handled), "{found:?}");
}

#[test]
fn a_window_that_puts_its_size_back_gets_each_frame_once_it_reports() {
    // Arrange / Act -- it is never seen to move.
    let Some(found) = frames_reported(Takes::PutsBack) else {
        return;
    };

    // Assert
    assert_each_posted_and_reported(&found);
}

#[test]
fn a_window_that_rounds_its_size_gets_each_frame_once_it_reports() {
    // Arrange / Act -- it never reaches the size it is asked for.
    let Some(found) = frames_reported(Takes::RoundsSize) else {
        return;
    };

    // Assert
    assert_each_posted_and_reported(&found);
}
