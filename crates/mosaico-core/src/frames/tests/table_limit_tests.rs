//! How long a frame posted to a window holds the next one back: until the
//! window reports where it is or is seen to move, however long that takes.

use super::*;

#[test]
fn a_frame_holds_the_next_one_back_while_the_window_has_not_moved() {
    // Arrange
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    place(&mut table, &mut probe, frame(120, true));

    // Act
    let at_once = place(&mut table, &mut probe, frame(140, false));
    probe.wait(250);
    let later = place(&mut table, &mut probe, frame(160, false));

    // Assert
    assert_eq!([at_once, later], [FrameOutcome::Pending; 2]);
    assert_eq!(probe.posted, vec![(wid(1), at(120))]);
}

#[test]
fn a_slow_window_gets_no_frame_before_it_got_to_the_last_one() {
    // Arrange -- its application gets to none of them.
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    place(&mut table, &mut probe, frame(120, true));

    // Act -- a frame every 50 ms for a second.
    let mut handled = 0;
    for step in 1..=20 {
        probe.wait(50);
        let found = place(&mut table, &mut probe, frame(120 + step, false));
        handled += usize::from(found != FrameOutcome::Pending);
    }

    // Assert -- none but the first, never a backlog.
    assert_eq!(handled, 0);
    assert_eq!(probe.posted.len(), 1);
}

#[test]
fn a_window_seen_to_move_is_held_back_until_it_reports() {
    // Arrange -- it was moved elsewhere, and the frame may still be
    // queued behind the move.
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    place(&mut table, &mut probe, frame(120, true));
    probe.window().at = at(118);

    // Act
    let moved = place(&mut table, &mut probe, frame(140, false));
    table.reported(wid(1), &probe);
    let reported = place(&mut table, &mut probe, frame(160, false));

    // Assert
    assert_eq!(moved, FrameOutcome::Pending);
    assert_eq!(reported, FrameOutcome::Handled { reached: at(118) });
    assert_eq!(probe.posted, vec![(wid(1), at(120)), (wid(1), at(160))]);
}

#[test]
fn a_frame_holds_the_next_one_back_until_the_window_reports_however_long_that_takes() {
    // Arrange -- its application has not got to it.
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    place(&mut table, &mut probe, frame(120, true));

    // Act -- a minute on.
    probe.wait(60_000);
    let outcome = place(&mut table, &mut probe, frame(140, false));

    // Assert
    assert_eq!(outcome, FrameOutcome::Pending);
    assert_eq!(probe.posted, vec![(wid(1), at(120))]);
}

#[test]
fn a_window_that_reports_where_it_is_gets_the_next_frame_at_once() {
    // Arrange -- it took the frame without moving, as one that puts its
    // size back does.
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    place(&mut table, &mut probe, frame(120, true));

    // Act
    table.reported(wid(1), &probe);
    let outcome = place(&mut table, &mut probe, frame(140, false));

    // Assert
    assert_eq!(outcome, FrameOutcome::Handled { reached: START });
    assert_eq!(probe.posted, vec![(wid(1), at(120)), (wid(1), at(140))]);
}

#[test]
fn a_report_before_a_frame_was_posted_does_not_let_the_next_one_go() {
    // Arrange -- a report of an earlier move, then a frame its
    // application has not got to.
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    table.reported(wid(1), &probe);
    place(&mut table, &mut probe, frame(120, true));

    // Act
    let outcome = place(&mut table, &mut probe, frame(140, false));

    // Assert
    assert_eq!(outcome, FrameOutcome::Pending);
}
