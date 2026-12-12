//! What the log is told of a window a transition placed behind what was on
//! its way to it, as it lands: once it reports being there, or being
//! elsewhere with nothing on its way, however late that comes. A window
//! whose placement ends no transition is not logged as it lands.

use std::time::Duration;

use crate::WindowEvent;
use crate::id::wid;
use crate::tiler::tests::fake_platform::FakePlatform;
use crate::tiler::tests::manager_support::start;

use super::super::posted_tests::slow_swap;
use super::super::{animated, settle, step, swap, wait_for_landing};
use super::starting;

/// The report that window 1 is somewhere.
fn report() -> WindowEvent {
    WindowEvent::LocationChanged { window: wid(1) }
}

#[test]
fn a_window_that_reports_being_in_place_is_logged_as_in_place() {
    // Arrange -- window 1 fell behind, its placement queued behind its
    // frames, and nothing but its landing is left to log.
    let (platform, mut manager, _) = slow_swap();
    manager.transition_lines();

    // Act -- its application gets to the placement, which it reports.
    platform.catch_up(1);
    manager.handle_event(&report());

    // Assert
    let lines = manager.transition_lines();
    let landed = "transition: 0x1 is in place, 0 ms after its placement was posted";
    assert_eq!(lines, [landed], "{lines:#?}");
}

#[test]
fn a_window_whose_report_is_missed_is_not_logged_until_it_reports() {
    // Arrange -- its application gets to the placement, and the report of
    // it is missed.
    let (platform, mut manager, _) = slow_swap();
    platform.catch_up(1);
    platform.edit(1, |w| w.report_due = false);
    manager.transition_lines();

    // Act
    platform.advance(Duration::from_secs(1));
    wait_for_landing(&platform, &mut manager);

    // Assert -- nothing is taken to be anywhere by time.
    let lines = manager.transition_lines();
    assert!(lines.is_empty(), "{lines:#?}");
}

#[test]
fn a_window_kept_from_where_it_was_placed_is_logged_as_it_reports_however_late() {
    // Arrange -- window 1 fell behind, its placement held back behind its
    // frames, and nothing but its landing is left to log.
    let (platform, mut manager, _) = slow_swap();
    manager.transition_lines();

    // Act -- a second later its application gets to everything, and lands
    // 10 pixels wider than placed, as a console sized to whole text cells
    // may be, and reports it.
    platform.advance(Duration::from_secs(1));
    platform.catch_up(1);
    platform.edit(1, |w| w.rect.width += 10);
    manager.handle_event(&report());

    // Assert
    let lines = manager.transition_lines();
    let away = "transition: 0x1 is not where it was placed, with nothing on its way, 1000 ms \
                after its placement was posted";
    assert_eq!(lines, [away], "{lines:#?}");
}

#[test]
fn a_window_placed_after_a_move_that_does_not_wait_is_not_logged_as_landing() {
    // Arrange -- three windows, as window 2 is restored into another slot;
    // windows 1 and 2 swapped, and window 2 was minimized on its way.
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0), (3, 0)]);
    platform.land_pre_placements();
    let mut manager = start(&platform, None, &animated());
    swap(&mut manager);
    step(&platform, &mut manager);
    platform.edit(2, |w| w.minimized = true);
    manager.handle_event(&WindowEvent::Minimized { window: wid(2) });
    settle(&platform, &mut manager);
    manager.transition_lines();

    // Act -- restored, it is moved without waiting, then placed in full,
    // behind the frames that were on their way to it, and lands.
    platform.edit(2, |w| w.minimized = false);
    manager.handle_event(&WindowEvent::Restored { window: wid(2) });
    settle(&platform, &mut manager);
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(2) });

    // Assert -- it had no transition to end.
    let lines = manager.transition_lines();
    assert_eq!(starting(&lines, "transition: 0x2 is "), 0, "{lines:#?}");
}
