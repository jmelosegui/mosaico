//! The record of hidden windows while a change to one is held back: a
//! window stays in it until it is shown, not once its show is held (#303).

use crate::config::{HidingBehaviour, WorkspaceMode};
use crate::id::wid;
use crate::tiler::tests::manager_support::{TempRecord, start};
use crate::{Action, WindowEvent};

use super::{FakePlatform, animated, settle, swap};

#[test]
fn a_window_whose_show_was_held_back_as_the_daemon_dies_is_shown_by_the_next_one() {
    // Arrange -- windows 1 and 2 swap, and window 1 reports getting there;
    // then workspace 2 is put on screen, which posts window 1's hide
    // behind its last frame, and workspace 1 again before the window gets
    // to it, which holds its show back until it reports the hide.
    let record = TempRecord::new("held-show");
    let mut config = animated();
    config.layout.hiding = HidingBehaviour::Hide;
    config.workspaces.mode = WorkspaceMode::PerMonitor;
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, Some(record.file()), &config);
    platform.give_focus(1);
    manager.handle_event(&WindowEvent::Focused { window: wid(1) });
    swap(&mut manager);
    settle(&platform, &mut manager);
    manager.handle_action(&Action::GoToWorkspace(2));
    manager.handle_action(&Action::GoToWorkspace(1));
    assert!(platform.window(1).visible, "the hide got there too soon");

    // Act -- the daemon is killed, and the held show with it; the window
    // then gets to the hide, and the next daemon starts.
    drop(manager);
    platform.lose_daemon_memory();
    record.forget_session();
    platform.catch_up_queued(1);
    assert!(!platform.window(1).visible, "the hide was never posted");
    let _next = start(&platform, Some(record.file()), &config);

    // Assert
    assert!(platform.window(1).visible, "left hidden for good");
}
