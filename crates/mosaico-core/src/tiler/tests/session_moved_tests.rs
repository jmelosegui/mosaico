//! A window the record has on a workspace, moved since the record was
//! written (#299).

use crate::id::wid;
use crate::tiler::tests::{Harness, MON_W};
use crate::tiler::{Effect, Settings};
use crate::{Action, Direction, WindowEvent};

use super::tests::{record, resume, resume_effects, windows_of};

/// Window 2 sent to workspace 2 of the first monitor, which the send
/// brings on screen, with window 1 on its workspace 1 and window 3 on the
/// second monitor.
fn sent_to_second() -> Harness {
    let mut h = Harness::new(2, &[(1, 0), (2, 0), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.action(Action::SendToWorkspace(2));
    h
}

#[test]
fn a_window_moved_to_another_monitor_since_the_record_is_tiled_where_it_is() {
    // Arrange -- #299: with the daemon stopped, the user moves window 2 to
    // the second monitor.
    let mut h = sent_to_second();
    let session = record(&h, None);
    let moved = h.window(2);
    moved.monitor = 1;
    moved.rect.x += MON_W;

    // Act
    let tiler = resume(&mut h, 2, &session);

    // Assert -- tiled in view where it is, not hidden on its old workspace
    assert_eq!(windows_of(&tiler, 0, 1), Vec::<u64>::new());
    assert_eq!(windows_of(&tiler, 1, 0), vec![3, 2]);
    assert!(!h.window(2).cloaked);
}

#[test]
fn a_window_left_on_its_monitor_goes_back_on_its_workspace() {
    // Arrange
    let mut h = sent_to_second();
    let session = record(&h, None);

    // Act
    let tiler = resume(&mut h, 2, &session);

    // Assert
    assert_eq!(windows_of(&tiler, 0, 1), vec![2]);
    assert_eq!(windows_of(&tiler, 1, 0), vec![3]);
}

#[test]
fn a_window_moved_off_a_workspace_out_of_view_is_not_hidden() {
    // Arrange -- #299: window 2 is on workspace 2 of the first monitor,
    // out of view, and is moved to the second monitor with the daemon
    // stopped.
    let mut h = sent_to_second();
    h.action(Action::GoToWorkspace(1));
    let session = record(&h, None);
    let moved = h.window(2);
    moved.monitor = 1;
    moved.rect.x += MON_W;

    // Act
    let (tiler, effects) = resume_effects(&mut h, 2, Settings::with_gap(8), &session);

    // Assert
    let hidden = |e: &Effect| matches!(*e, Effect::Hide { window, .. } if window == wid(2));
    assert!(!effects.iter().any(hidden), "{effects:?}");
    assert_eq!(windows_of(&tiler, 1, 0), vec![3, 2]);
}

#[test]
fn a_window_reaching_mostly_into_the_next_monitor_goes_back_on_its_workspace() {
    // Arrange -- window 2, on workspace 2 of the first monitor, out of
    // view, is wider than its slot, as by its minimum size, and the system
    // finds it on the second monitor, where most of it is. Nothing moves
    // it while the daemon is stopped.
    let mut h = sent_to_second();
    h.action(Action::GoToWorkspace(1));
    h.window(2).monitor = 1;
    let session = record(&h, None);

    // Act
    let tiler = resume(&mut h, 2, &session);

    // Assert
    assert_eq!(windows_of(&tiler, 0, 1), vec![2]);
    assert_eq!(windows_of(&tiler, 1, 0), vec![3]);
}

#[test]
fn a_move_to_another_monitor_that_had_not_landed_is_finished() {
    // Arrange -- window 2 is moved to the second monitor, and the daemon
    // stops before the move lands: the system still finds it on the
    // first.
    let mut h = Harness::new(2, &[(1, 0), (2, 0), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    h.action(Action::Move(Direction::Right));
    assert_eq!(h.window(2).monitor, 0, "setup: not landed");
    let session = record(&h, None);

    // Act
    let tiler = resume(&mut h, 2, &session);

    // Assert -- on the second monitor, where it was going
    assert!(windows_of(&tiler, 1, 0).contains(&2));
    assert_eq!(windows_of(&tiler, 0, 0), vec![1]);
}
