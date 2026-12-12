//! How the table keeps one thing posted to a window on its way at a time:
//! a change made while the window has not reported what was posted to it
//! is held back, and handed back one at a time as the window reports each.

use crate::config::HidingBehaviour;
use crate::frames::{Change, Order};

use super::*;

/// A placement of window 1 at `x`.
fn place_at(x: i32) -> Change {
    Change::Place(at(x))
}

/// The table and probe once a frame was posted to window 1, which has not
/// reported it.
fn unreported() -> (FrameTable<i32>, Probe) {
    let mut table = FrameTable::default();
    let mut probe = Probe::new(false);
    place(&mut table, &mut probe, frame(120, true));
    (table, probe)
}

/// Window 1 reports the last thing posted to it, and the platform posts
/// the next change held back for it, if any, and notes it.
fn report(table: &mut FrameTable<i32>, probe: &Probe) -> Option<Change> {
    table.reported(wid(1), probe);
    let next = table.next_held(wid(1), probe);
    if next.is_some() {
        table.posted(wid(1), probe, probe.now);
    }
    next
}

#[test]
fn a_change_made_while_a_frame_is_not_reported_is_held_back() {
    // Arrange
    let (mut table, probe) = unreported();

    // Act
    let order = table.order(wid(1), &probe, probe.now);

    // Assert
    assert_eq!(order, Order::Hold);
}

#[test]
fn a_change_made_once_the_window_reported_its_frame_is_posted_behind_it() {
    // Arrange
    let (mut table, probe) = unreported();
    table.reported(wid(1), &probe);

    // Act
    let order = table.order(wid(1), &probe, probe.now);

    // Assert
    assert_eq!(order, Order::Post);
}

#[test]
fn changes_held_back_are_handed_back_one_report_at_a_time_in_order() {
    // Arrange
    let (mut table, probe) = unreported();
    table.hold(wid(1), &probe, place_at(200));
    table.hold(wid(1), &probe, Change::PutBehind(wid(2)));

    // Act
    let early = table.next_held(wid(1), &probe);
    let first = report(&mut table, &probe);
    let before_its_report = table.next_held(wid(1), &probe);
    let second = report(&mut table, &probe);
    let last = report(&mut table, &probe);

    // Assert
    assert_eq!(early, None);
    assert_eq!(first, Some(place_at(200)));
    assert_eq!(before_its_report, None);
    assert_eq!(second, Some(Change::PutBehind(wid(2))));
    assert_eq!(last, None);
}

#[test]
fn a_change_held_back_drops_an_earlier_one_that_sets_the_same() {
    // Arrange
    let (mut table, probe) = unreported();
    let hide = Change::Hide(HidingBehaviour::Hide);
    table.hold(wid(1), &probe, place_at(200));
    table.hold(wid(1), &probe, hide);
    table.hold(wid(1), &probe, Change::PutBehind(wid(2)));

    // Act
    table.hold(wid(1), &probe, place_at(300));
    table.hold(wid(1), &probe, Change::Show(HidingBehaviour::Hide));
    let handed: Vec<_> = std::iter::from_fn(|| report(&mut table, &probe)).collect();

    // Assert
    let show = Change::Show(HidingBehaviour::Hide);
    assert_eq!(handed, [Change::PutBehind(wid(2)), place_at(300), show]);
}

#[test]
fn a_window_is_caught_up_once_nothing_posted_is_unreported_nor_held_back() {
    // Arrange
    let (mut table, probe) = unreported();
    table.hold(wid(1), &probe, place_at(200));

    // Act
    let posted = table.caught_up(wid(1), &probe);
    report(&mut table, &probe);
    let held_posted = table.caught_up(wid(1), &probe);
    report(&mut table, &probe);
    let reported = table.caught_up(wid(1), &probe);

    // Assert
    assert!(!posted && !held_posted);
    assert!(reported);
}

#[test]
fn a_frame_waits_while_a_change_is_held_back_for_its_window() {
    // Arrange -- the window reported its frame, but a change was held back
    // for it before, and is not posted yet.
    let (mut table, mut probe) = unreported();
    table.hold(wid(1), &probe, place_at(200));
    table.reported(wid(1), &probe);

    // Act
    let outcome = place(&mut table, &mut probe, frame(140, false));

    // Assert -- the frame would overtake it.
    assert_eq!(outcome, FrameOutcome::Pending);
}

#[test]
fn a_window_nothing_was_posted_to_is_caught_up_and_changed_at_once() {
    // Arrange
    let mut table = FrameTable::<i32>::default();
    let probe = Probe::new(true);

    // Act
    let order = table.order(wid(1), &probe, probe.now);

    // Assert
    assert_eq!(order, Order::AtOnce);
    assert!(table.caught_up(wid(1), &probe));
}

#[test]
fn a_reveal_held_back_drops_no_change_of_show_state_held_before_it() {
    // Arrange -- a reveal leaves a minimized window minimized, so what came
    // before it still matters.
    let (mut table, probe) = unreported();
    let show = Change::Show(HidingBehaviour::Minimize);
    table.hold(wid(1), &probe, show);

    // Act
    table.hold(wid(1), &probe, Change::Reveal);
    let handed: Vec<_> = std::iter::from_fn(|| report(&mut table, &probe)).collect();

    // Assert
    assert_eq!(handed, [show, Change::Reveal]);
}

#[test]
fn a_placement_held_back_is_dropped_on_its_own() {
    // Arrange
    let (mut table, probe) = unreported();
    let hide = Change::Hide(HidingBehaviour::Hide);
    table.hold(wid(1), &probe, place_at(200));
    table.hold(wid(1), &probe, hide);

    // Act
    table.drop_held_placement(wid(1), &probe);
    let handed: Vec<_> = std::iter::from_fn(|| report(&mut table, &probe)).collect();

    // Assert
    assert_eq!(handed, [hide]);
}

#[test]
fn everything_held_back_is_taken_out_at_once_in_order() {
    // Arrange
    let (mut table, probe) = unreported();
    table.hold(wid(1), &probe, place_at(200));
    table.hold(wid(1), &probe, Change::Reveal);

    // Act
    let taken = table.take_all_held();

    // Assert -- and nothing is left held back.
    assert_eq!(taken, [(wid(1), vec![place_at(200), Change::Reveal])]);
    assert_eq!(report(&mut table, &probe), None);
}

#[test]
fn a_hide_held_back_drops_no_show_held_before_it() {
    // Arrange -- a hide leaves a minimized window minimized, so a show
    // before it, which restores the window, still matters.
    let (mut table, probe) = unreported();
    let show = Change::Show(HidingBehaviour::Hide);
    let hide = Change::Hide(HidingBehaviour::Hide);
    table.hold(wid(1), &probe, show);

    // Act
    table.hold(wid(1), &probe, hide);
    let handed: Vec<_> = std::iter::from_fn(|| report(&mut table, &probe)).collect();

    // Assert
    assert_eq!(handed, [show, hide]);
}

#[test]
fn a_hide_held_back_drops_no_minimize_held_before_it() {
    // Arrange
    let (mut table, probe) = unreported();
    let hide = Change::Hide(HidingBehaviour::Hide);
    table.hold(wid(1), &probe, Change::Minimize);

    // Act
    table.hold(wid(1), &probe, hide);
    let handed: Vec<_> = std::iter::from_fn(|| report(&mut table, &probe)).collect();

    // Assert -- the window stays minimized under the hide.
    assert_eq!(handed, [Change::Minimize, hide]);
}
