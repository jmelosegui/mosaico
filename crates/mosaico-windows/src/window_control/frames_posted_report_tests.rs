//! The reports of where a window is that every change posted to it
//! brings, on hidden windows of threads of the test's own: Windows reports
//! each once the window's thread gets to it, even one that leaves the
//! window where it was, and never before, so that the next change can wait
//! for it.

use mosaico_core::config::HidingBehaviour;

use super::super::posting::outer_rect;
use super::reports::count;
use crate::frame::BorderOffset;
use crate::window::Window;
use crate::window::test_threads::{ThreadWindow, within_two_seconds};
use crate::window_control::{hiding, stacking};

/// Posts `change` to the window of `owned`, and says how many reports of
/// it came before its thread got to its messages, and whether one came
/// after.
fn reported(owned: &ThreadWindow, change: impl FnOnce(Window)) -> (usize, bool) {
    let window = owned.id();
    count(window);
    change(Window::from_id(window));
    let early = count(window);
    owned.pump();
    (early, within_two_seconds(|| count(window) > 0))
}

#[test]
fn a_posted_hide_is_reported_once_its_thread_gets_to_it() {
    // Arrange -- a window that is hidden already, so the hide changes
    // nothing.
    let Some(owned) = ThreadWindow::new() else {
        return;
    };

    // Act
    let found = reported(&owned, |win| {
        hiding::hide(win, HidingBehaviour::Hide, true).expect("the system took the post");
    });
    drop(owned);

    // Assert
    assert_eq!(found, (0, true));
}

#[test]
fn a_posted_placement_that_leaves_the_window_where_it_is_is_reported_once_its_thread_gets_to_it() {
    // Arrange
    let Some(owned) = ThreadWindow::new() else {
        return;
    };
    let at = outer_rect(Window::from_id(owned.id())).expect("the window exists");
    let border = BorderOffset {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    // Act
    let found = reported(&owned, |win| {
        win.post_move(&at, &border)
            .expect("the system took the post");
    });
    drop(owned);

    // Assert
    assert_eq!(found, (0, true));
}

#[test]
fn a_window_put_behind_another_by_a_post_is_reported_once_its_thread_gets_to_it() {
    // Arrange -- two windows of the same band.
    let (Some(owned), Some(other)) = (ThreadWindow::new(), ThreadWindow::new()) else {
        return;
    };
    let behind = Window::from_id(other.id());

    // Act
    let found = reported(&owned, |win| {
        stacking::put_behind(win, behind, true).expect("the system took the post");
    });
    drop((owned, other));

    // Assert
    assert_eq!(found, (0, true));
}
