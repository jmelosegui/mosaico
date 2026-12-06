//! Held effects do not wait for input to go quiet.

use super::*;

#[test]
fn held_effects_are_flushed_as_soon_as_the_loop_has_nothing_left_to_run() {
    // Arrange -- a hotkey made the tiler hold a focus change.
    let t0 = Instant::now();
    let mut scheduler = Scheduler::default();
    scheduler.step(received(vec![task("hotkey")]), t0);

    // Act -- no time goes by.
    let wait = scheduler.begin_wait(Some(t0), None, None, t0);
    let steps = scheduler.step(timed_out(), t0);

    // Assert -- nothing waits for input to go quiet.
    assert_eq!(wait, Some(Duration::ZERO));
    assert_eq!(steps, vec![Step::Flush]);
}

#[test]
fn input_that_arrives_while_effects_are_held_comes_after_the_flush() {
    // Arrange
    let t0 = Instant::now();
    let mut scheduler = Scheduler::default();
    scheduler.begin_wait(Some(t0), None, None, t0);

    // Act
    let steps = scheduler.step(received(vec![task("hotkey")]), t0);

    // Assert
    assert_eq!(steps, vec![Step::Flush, Step::Run("hotkey")]);
}
