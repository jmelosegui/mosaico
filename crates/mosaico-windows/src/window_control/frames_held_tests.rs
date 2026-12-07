//! The changes held back for a window that has not reported what was
//! posted to it, on windows of threads of the test's own that never
//! appear: each is posted once the window reports what came before it,
//! and not before.

use mosaico_core::WindowControl;
use mosaico_core::frames::FrameControl;

use super::reports::pass_on_within;
use super::*;
use crate::window::test_threads::{ThreadWindow, within_two_seconds};

#[test]
fn a_minimize_made_while_a_frame_is_not_reported_is_posted_once_it_is() {
    // Arrange -- a shown window given a frame, its thread parked, so the
    // frame is not reported yet.
    let Some(owned) = ThreadWindow::child(true) else {
        return;
    };
    let window = owned.id();
    let control = Win32WindowControl::default();
    post(&control, frame(window, A, true));

    // Act -- it is minimized; then its thread gets to the frame, which it
    // reports, and to what came after.
    control.minimize(window).expect("the window exists");
    let held = !control.caught_up(window);
    owned.pump();
    let frame_reported = pass_on_within(&control, window);
    let minimized = within_two_seconds(|| Window::from_id(window).is_minimized());
    let minimize_reported = pass_on_within(&control, window);
    let caught_up = control.caught_up(window);
    drop(owned);

    // Assert -- held back, posted on the frame's report, and reported.
    assert!(held);
    assert!(frame_reported && minimized && minimize_reported);
    assert!(caught_up);
}

#[test]
fn a_change_held_back_is_not_posted_before_the_window_reports() {
    // Arrange -- as above.
    let Some(owned) = ThreadWindow::child(true) else {
        return;
    };
    let window = owned.id();
    let control = Win32WindowControl::default();
    post(&control, frame(window, A, true));

    // Act -- it is minimized, and its thread gets to what was posted to
    // it, the report of which is not passed on.
    control.minimize(window).expect("the window exists");
    owned.pump();
    let minimized = within_two_seconds(|| Window::from_id(window).is_minimized());
    drop(owned);

    // Assert
    assert!(!minimized);
}

#[test]
fn everything_held_back_is_posted_when_no_report_is_to_come() {
    // Arrange -- as above.
    let Some(owned) = ThreadWindow::child(true) else {
        return;
    };
    let window = owned.id();
    let control = Win32WindowControl::default();
    post(&control, frame(window, A, true));
    control.minimize(window).expect("the window exists");

    // Act -- as on shutdown; then its thread gets to what was posted to
    // it, the reports of which are not passed on.
    control.post_all_held();
    owned.pump();
    let minimized = within_two_seconds(|| Window::from_id(window).is_minimized());
    drop(owned);

    // Assert
    assert!(minimized);
}
