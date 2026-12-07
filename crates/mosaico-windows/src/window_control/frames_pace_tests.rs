//! How often a hidden window of a thread of the test's own gets frames:
//! once the report of the one before is passed on, and never past a frame
//! it has not got to, however long that takes.

use std::thread;
use std::time::Duration;

use mosaico_core::WindowControl;

use crate::window::test_threads::{ThreadWindow, within_a_second};
use crate::window::test_windows::Takes;

use super::*;

/// How long each test posts frames for: longer than any limit by time a
/// frame was ever held back for.
const RUN: Duration = Duration::from_millis(600);

/// Posts `window` a frame every 10 ms for `RUN`, each a pixel further
/// right and wider than the last, and returns what was found of each.
fn post_for(control: &Win32WindowControl, window: WindowId) -> Vec<FrameOutcome> {
    let started = std::time::Instant::now();
    let mut found = Vec::new();
    for step in 0.. {
        if started.elapsed() >= RUN {
            break;
        }
        let rect = Rect::new(40 + step, 30, 250 + step, 90);
        found.push(post(control, frame(window, rect, step == 0)));
        thread::sleep(Duration::from_millis(10));
    }
    found
}

/// How many of `found` were posted, or not needed.
fn handled(found: &[FrameOutcome]) -> usize {
    found
        .iter()
        .filter(|&&o| o != FrameOutcome::Pending)
        .count()
}

#[test]
fn a_slow_window_gets_no_frame_past_the_one_it_has_not_got_to() {
    // Arrange -- its thread never gets to its messages.
    let Some(owned) = ThreadWindow::new() else {
        return;
    };
    let window = owned.id();

    // Act
    let found = within_a_second(move || post_for(&Win32WindowControl::default(), window));
    drop(owned);

    // Assert -- the first only: never a backlog.
    let found = found.expect("place_frames returned at once");
    assert_eq!(handled(&found), 1, "{found:?}");
}

/// Posts a window that takes its moves as `takes` frames for a while,
/// then places and repaints it, and returns what was found of the frames
/// and whether the placement and the repaint returned at once.
fn frames_then_place(takes: Takes) -> Option<(Vec<FrameOutcome>, bool)> {
    let owned = ThreadWindow::taking(takes)?;
    owned.pump();
    let window = owned.id();
    let found = within_a_second(move || {
        let control = Win32WindowControl::default();
        let found = post_for(&control, window);
        let target = Rect::new(400, 30, 250, 90);
        let finished = control.place(window, target).is_ok() && control.repaint(window).is_ok();
        (found, finished)
    });
    drop(owned);
    Some(found.expect("nothing waited for the window"))
}

#[test]
fn a_window_that_puts_its_size_back_gets_frames_as_it_reports_them() {
    // Arrange / Act -- it never shows a move.
    let Some((found, finished)) = frames_then_place(Takes::PutsBack) else {
        return;
    };

    // Assert -- and placing it waits for nothing.
    assert!(handled(&found) > 1, "{found:?}");
    assert!(finished, "placing or repainting it failed");
}

#[test]
fn a_window_that_rounds_its_size_gets_frames_as_it_reports_them() {
    // Arrange / Act -- it never reaches the size it is asked for.
    let Some((found, finished)) = frames_then_place(Takes::RoundsSize) else {
        return;
    };

    // Assert
    assert!(handled(&found) > 1, "{found:?}");
    assert!(finished, "placing or repainting it failed");
}
