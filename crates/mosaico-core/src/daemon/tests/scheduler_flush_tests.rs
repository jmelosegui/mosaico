//! When the effects the tiling manager holds back are flushed.

use super::*;

#[test]
fn nothing_is_flushed_while_nothing_is_held() {
    // Arrange
    let t0 = Instant::now();
    let mut scheduler = Scheduler::default();
    scheduler.step(received(vec![task("tick")]), t0);

    // Act
    let wait = scheduler.begin_wait(None, None, None, t0 + ms(1));
    let steps = scheduler.step(timed_out(), t0 + ms(100));

    // Assert
    assert_eq!(wait, None);
    assert!(steps.is_empty(), "{steps:?}");
}

#[test]
fn a_hold_made_at_startup_is_flushed_once_the_loop_first_waits() {
    // Arrange -- the first focus change is held as tiling starts, and
    // the rest of startup takes 30 ms before the loop first waits.
    let t0 = Instant::now();
    let mut scheduler = Scheduler::default();
    let held = Some(t0);

    // Act
    let wait = scheduler.begin_wait(held, None, None, t0 + ms(30));
    let steps = scheduler.step(timed_out(), t0 + ms(30));

    // Assert
    assert_eq!(wait, Some(Duration::ZERO));
    assert_eq!(steps, vec![Step::Flush]);
}

#[test]
fn a_hold_made_by_a_rebuild_is_flushed_once_the_rebuild_is_done() {
    // Arrange -- the rebuild holds a focus change 5 ms in and takes
    // 30 ms in all.
    let t0 = Instant::now();
    let mut scheduler = Scheduler::default();
    scheduler.step(display_changed(), t0);
    scheduler.begin_wait(None, None, None, t0 + SETTLE);
    let rebuild = scheduler.step(timed_out(), t0 + SETTLE);
    let done = t0 + SETTLE + ms(30);
    let held = Some(t0 + SETTLE + ms(5));

    // Act
    let wait = scheduler.begin_wait(held, None, None, done);
    let steps = scheduler.step(timed_out(), done);

    // Assert
    assert_eq!(rebuild, vec![Step::RebuildMonitors]);
    assert_eq!(wait, Some(Duration::ZERO));
    assert_eq!(steps, vec![Step::Flush]);
}
