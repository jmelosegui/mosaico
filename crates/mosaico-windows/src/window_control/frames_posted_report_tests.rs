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
fn a_posted_hide_of_a_shown_window_is_reported_and_the_report_leaves_it_hidden() {
    // Arrange -- shown, inside a window that never is.
    let Some(owned) = ThreadWindow::child(true) else {
        return;
    };
    let win = Window::from_id(owned.id());

    // Act
    let found = reported(&owned, |win| {
        hiding::hide(win, HidingBehaviour::Hide, true).expect("the system took the post");
        // Posted, not made: the window is shown until its thread gets
        // to it.
        assert!(win.is_shown(), "the hide was made without waiting");
    });
    let hidden = within_two_seconds(|| !win.is_shown());
    drop(owned);

    // Assert -- the report posted after the hide does not show it again.
    assert_eq!(found, (0, true));
    assert!(
        hidden,
        "the window is shown after its thread got to the hide"
    );
}

#[test]
fn a_posted_show_of_a_hidden_window_is_reported_and_leaves_it_shown_not_minimized() {
    // Arrange -- hidden, inside a window that never is shown.
    let Some(owned) = ThreadWindow::child(false) else {
        return;
    };
    let win = Window::from_id(owned.id());

    // Act
    let found = reported(&owned, |win| {
        hiding::show(win, HidingBehaviour::Hide, true).expect("the system took the post");
        assert!(!win.is_shown(), "the show was made without waiting");
    });
    let shown = within_two_seconds(|| win.is_shown());
    let minimized = win.is_minimized();
    drop(owned);

    // Assert
    assert_eq!(found, (0, true));
    assert!(
        shown,
        "the window is hidden after its thread got to the show"
    );
    assert!(!minimized);
}

#[test]
fn a_posted_minimize_is_reported_and_the_report_leaves_the_window_minimized() {
    // Arrange
    let Some(owned) = ThreadWindow::child(true) else {
        return;
    };
    let win = Window::from_id(owned.id());

    // Act
    let found = reported(&owned, |win| {
        hiding::minimize(win, true).expect("the system took the post");
        assert!(!win.is_minimized(), "the minimize was made without waiting");
    });
    let minimized = within_two_seconds(|| win.is_minimized());
    drop(owned);

    // Assert -- the report posted after it does not restore it.
    assert_eq!(found, (0, true));
    assert!(
        minimized,
        "the window is not minimized after its thread got to it"
    );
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
