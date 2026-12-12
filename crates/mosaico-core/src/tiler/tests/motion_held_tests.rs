//! What becomes of the changes the platform holds back for a window until
//! it reports what was posted to it, when no report is to come for them:
//! on shutdown they are all posted, and a placement the user takes the
//! window away from is dropped.

use crate::WindowEvent;
use crate::id::wid;

use super::posted_tests::slow_swap;
use crate::tiler::tests::fake_desktop::FakeWindow;

#[test]
fn shutdown_posts_what_was_held_back_as_no_report_will_let_it_go() {
    // Arrange -- window 1, slow, has its placement held back behind its
    // first frame.
    let (platform, mut manager, [_, right]) = slow_swap();

    // Act -- the daemon stops, and its application then gets to everything
    // queued for it, with no one to pass its reports on.
    manager.restore_all_windows();
    platform.catch_up_queued(1);

    // Assert -- placed where it was going.
    assert_eq!(platform.window(1).rect, right);
}

#[test]
fn a_placement_held_back_for_a_window_the_user_grabs_is_dropped() {
    // Arrange -- window 1, slow, has its placement held back behind its
    // frame, which it gets to without its report being passed on yet.
    let (platform, mut manager, _) = slow_swap();
    platform.catch_up_queued(1);

    // Act -- the user grabs it, and drags it away; then its application
    // gets to everything, and reports it.
    manager.handle_event(&WindowEvent::move_started(wid(1)));
    platform.edit(1, |w| w.rect.y += 100);
    let dragged = platform.window(1).rect;
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });
    platform.catch_up(1);
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });

    // Assert -- left where the user took it.
    assert_eq!(platform.window(1).rect, dragged);
}

#[test]
fn what_was_held_back_for_a_closed_window_never_reaches_one_given_its_handle() {
    // Arrange -- window 1, slow, has its placement held back behind its
    // first frame, and is closed before its application gets to any of it.
    let (platform, mut manager, _) = slow_swap();
    let thread = platform.window(1).thread;
    platform.close_window(1);
    manager.handle_event(&WindowEvent::Destroyed { window: wid(1) });

    // Act -- its thread opens a window the system gives the same handle,
    // one that is not tiled, which reports where it is.
    let mut reused = FakeWindow::app(0);
    reused.facts = None;
    reused.thread = thread;
    let opened = reused.rect;
    platform.open_window(1, reused);
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });
    platform.catch_up(1);

    // Assert -- left where it opened.
    assert_eq!(platform.window(1).rect, opened);
}
