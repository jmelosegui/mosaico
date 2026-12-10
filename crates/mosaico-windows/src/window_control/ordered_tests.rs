//! What `make` notes of the changes it makes, and how a repaint is
//! made, on hidden windows of the test's own.

use mosaico_core::frames::{ASYNC_GRACE, Change, Frame, FrameControl};
use windows::Win32::Graphics::Gdi::RDW_UPDATENOW;

use crate::window::test_windows::HiddenWindow;

use super::*;

/// The first frame of a motion of `window`.
fn first_frame(window: WindowId) -> Frame {
    Frame {
        window,
        rect: Rect::new(40, 30, 120, 90),
        first: true,
    }
}

/// Posts each window its first frame, which a window of the test's
/// thread takes at once.
fn post_first_frames(control: &Win32WindowControl, windows: &[&HiddenWindow]) {
    let frames: Vec<Frame> = windows.iter().map(|w| first_frame(w.id())).collect();
    control
        .place_frames(&frames, &mut Vec::new())
        .expect("frames are supported");
}

#[test]
fn a_change_it_posted_is_noted_and_one_that_failed_is_not() {
    // Arrange -- two windows that took their frames at once, and reported
    // them, so only the grace has the changes made right after posted.
    let (Some(one), Some(two)) = (HiddenWindow::new(), HiddenWindow::new()) else {
        return;
    };
    let control = Win32WindowControl::default();
    post_first_frames(&control, &[&one, &two]);
    for window in [&one, &two] {
        control.frames().reported(window.id(), &Probe);
    }

    // Act -- a change to each, the second failing, as the window it is to
    // be put behind does not exist.
    let made = control.make(one.id(), Change::Place(Rect::new(50, 30, 120, 90)));
    let gone = WindowId::from_raw(0);
    let failed = control.make(two.id(), Change::PutBehind(gone));

    // Assert -- long after the grace, the one posted still holds, as the
    // window has not reported it, and the frames, reported, do not.
    let later = Instant::now() + ASYNC_GRACE * 4;
    assert!(made.is_ok() && failed.is_err());
    assert!(control.posts_behind_at(one.id(), later));
    assert!(!control.posts_behind_at(two.id(), later));
}

#[test]
fn a_repaint_waits_for_the_paint_only_while_nothing_posted_may_be_queued() {
    // Arrange -- a frame posted to one window, nothing to the other.
    let (Some(one), Some(two)) = (HiddenWindow::new(), HiddenWindow::new()) else {
        return;
    };
    let control = Win32WindowControl::default();
    post_first_frames(&control, &[&one]);

    // Act
    let (posted, made) = (
        control.repaint_flags(one.id()),
        control.repaint_flags(two.id()),
    );

    // Assert
    assert_eq!(posted & RDW_UPDATENOW, Default::default());
    assert_eq!(made & RDW_UPDATENOW, RDW_UPDATENOW);
    assert_eq!(posted | RDW_UPDATENOW, made);
}
