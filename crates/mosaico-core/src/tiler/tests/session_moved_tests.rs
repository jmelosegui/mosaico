//! A window the record has on a workspace, moved since the record was
//! written (#299).

use crate::id::wid;
use crate::tiler::tests::{Harness, MON_W};
use crate::{Action, WindowEvent};

use super::tests::{record, resume, windows_of};

/// Window 2 sent to workspace 2 of the first monitor, out of view, with
/// window 1 on its workspace 1 and window 3 on the second monitor.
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
