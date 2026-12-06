//! A window's report that its position changed, which is not input.

use super::*;

#[test]
fn a_position_report_finds_what_is_due_by_the_time_it_arrives() {
    // Arrange -- effects are held as the loop starts waiting.
    let t0 = Instant::now();
    let mut scheduler = Scheduler::default();
    scheduler.begin_wait(Some(t0), None, None, t0);

    // Act
    let steps = scheduler.step(received(vec![event(moved(1))]), t0);

    // Assert -- as a timeout would have, and before the report.
    assert_eq!(steps, vec![Step::Flush, Step::Events(vec![moved(1)])]);
}
