//! The record of hidden windows while a change to one is held back: a
//! window stays in it until it is shown, not once its show is held (#303).

use crate::config::{HidingBehaviour, WorkspaceMode};
use crate::id::wid;
use crate::tiler::tests::manager_support::{TempRecord, start};
use crate::{Action, WindowEvent};

use super::{FakePlatform, Manager, animated, land_prompt, settle, swap};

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

/// Windows 1 and 2 swap, and window 1 reports getting there; then
/// workspace 2 is put on screen, which posts window 1's hide, and
/// workspace 1 again, which holds its show back behind the hide.
fn shown_behind_its_hide(record: &TempRecord) -> (FakePlatform, Manager) {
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
    (platform, manager)
}

#[test]
fn a_window_whose_show_was_held_back_leaves_the_record_once_it_is_shown() {
    // Arrange
    let record = TempRecord::new("held-show-landed");
    let (platform, mut manager) = shown_behind_its_hide(&record);
    assert!(record.file().load().contains(wid(1)), "never recorded");

    // Act -- the window gets to the hide, then the show, and reports both.
    land_prompt(&platform, &mut manager);

    // Assert
    assert!(platform.window(1).visible);
    assert!(!record.file().load().contains(wid(1)), "still recorded");
}

#[test]
fn a_window_still_hidden_once_its_held_show_was_posted_stays_recorded() {
    // Arrange -- the window gets to the hide, then the show, which leaves
    // it hidden, as a show the platform posts late and fails to make does.
    let record = TempRecord::new("held-show-failed");
    let (platform, mut manager) = shown_behind_its_hide(&record);
    platform.catch_up(1);
    platform.edit(1, |w| w.visible = false);

    // Act
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });

    // Assert
    assert!(
        record.file().load().contains(wid(1)),
        "dropped from the record"
    );
}

#[test]
fn a_window_whose_show_is_on_its_way_at_a_clean_stop_is_shown_by_the_next_daemon() {
    // Arrange -- the daemon stops cleanly, which posts what it held back,
    // and the window gets to all of it.
    let record = TempRecord::new("held-show-stop");
    let (platform, mut manager) = shown_behind_its_hide(&record);
    manager.restore_all_windows();
    drop(manager);
    platform.lose_daemon_memory();
    record.forget_session();
    platform.catch_up_queued(1);

    // Act
    let config = animated();
    let _next = start(&platform, Some(record.file()), &config);

    // Assert -- shown, and the record of it is done with.
    assert!(platform.window(1).visible);
    assert!(!record.file().load().contains(wid(1)), "still recorded");
}

#[test]
fn a_window_still_hidden_after_its_show_leaves_the_record_once_it_shows_up() {
    // Arrange -- the window gets to the hide, then the show, which leaves
    // it hidden, and the daemon hears it.
    let record = TempRecord::new("held-show-later");
    let (platform, mut manager) = shown_behind_its_hide(&record);
    platform.catch_up(1);
    platform.edit(1, |w| w.visible = false);
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });

    // Act -- the window shows up after all, and says so.
    platform.edit(1, |w| w.visible = true);
    manager.handle_event(&WindowEvent::Restored { window: wid(1) });

    // Assert
    assert!(!record.file().load().contains(wid(1)), "still recorded");
}
