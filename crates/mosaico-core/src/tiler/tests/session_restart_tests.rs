//! The record of the workspaces across more than one restart, and across
//! a restart of the system (#295).

use crate::config::{Config, HidingBehaviour, WorkspaceMode};

use super::fake_platform::FakePlatform;
use super::manager_support::{TempRecord, start};
use super::*;

fn config() -> Config {
    let mut config = Config::with_gap(8);
    config.layout.hiding = HidingBehaviour::Cloak;
    config.workspaces.mode = WorkspaceMode::PerMonitor;
    config
}

/// The windows of workspace `ws` of monitor `mon`, in order.
fn windows_of(manager: &TilingManager<FakePlatform>, mon: usize, ws: usize) -> Vec<u64> {
    let ws = &manager.tiler().monitors()[mon].workspaces()[ws];
    ws.windows().iter().map(|w| w.raw()).collect()
}

/// Stops the daemon running `manager` cleanly and starts the next one.
fn restart(
    manager: TilingManager<FakePlatform>,
    platform: &FakePlatform,
    record: &TempRecord,
) -> TilingManager<FakePlatform> {
    let mut manager = manager;
    manager.restore_all_windows();
    drop(manager);
    start(platform, Some(record.file()), &config())
}

#[test]
fn a_record_from_before_the_system_restarted_is_left_unused() {
    // Arrange -- the record is written in boot 7, with window 2 on
    // workspace 2.
    let record = TempRecord::new("session-reboot");
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0), (3, 0)]);
    platform.set_boot(7);
    let mut manager = start(&platform, Some(record.file()), &config());
    let window = wid(2);
    assert!(manager.order(Order::Send {
        window,
        workspace: 1
    }));

    // Act -- the system restarts, and the ids are those of new windows.
    platform.set_boot(8);
    let next = restart(manager, &platform, &record);

    // Assert -- every window is tiled where it is.
    assert_eq!(windows_of(&next, 0, 0), vec![1, 2, 3]);
    assert_eq!(next.tiler().monitors()[0].active_workspace(), 0);
}

#[test]
fn each_restart_keeps_the_record_of_where_the_windows_went_back() {
    // Arrange -- window 2 on workspace 2, while workspace 1 is on screen.
    let record = TempRecord::new("session-again");
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, Some(record.file()), &config());
    let window = wid(2);
    assert!(manager.order(Order::Send {
        window,
        workspace: 1
    }));
    let monitor = manager.tiler().monitors()[0].id();
    assert!(manager.order(Order::Show {
        monitor,
        workspace: 0
    }));
    let next = restart(manager, &platform, &record);

    // Act -- the next daemon stops too, and another starts.
    let last = restart(next, &platform, &record);

    // Assert
    assert_eq!(windows_of(&last, 0, 0), vec![1]);
    assert_eq!(windows_of(&last, 0, 1), vec![2]);
    assert!(platform.window(2).cloaked);
}

#[test]
fn a_record_that_could_not_be_written_is_written_at_the_next_step() {
    // Arrange -- the record cannot be written: a folder has its name.
    let record = TempRecord::new("session-unwritable");
    let session = record.path().with_file_name("session.json");
    std::fs::create_dir_all(&session).expect("a folder in the way");
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, Some(record.file()), &config());
    let window = wid(2);
    assert!(manager.order(Order::Send {
        window,
        workspace: 1
    }));

    // Act -- the folder goes, and a step changes nothing.
    std::fs::remove_dir_all(&session).expect("the folder removed");
    manager.handle_action(&Action::Retile);

    // Assert -- it used to count as written.
    assert!(session.is_file(), "the record was never written");
}

#[test]
fn a_window_whose_owner_could_not_be_read_is_recorded_once_it_can() {
    // Arrange -- who owns window 2 cannot be read as it is sent to
    // workspace 2 and the record is written, then can, and a step
    // changes nothing.
    let record = TempRecord::new("session-unread");
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, Some(record.file()), &config());
    platform.edit(2, |w| w.owner_unread = true);
    let window = wid(2);
    assert!(manager.order(Order::Send {
        window,
        workspace: 1
    }));
    manager.handle_action(&Action::GoToWorkspace(1));
    platform.edit(2, |w| w.owner_unread = false);
    manager.handle_action(&Action::Retile);

    // Act
    let next = restart(manager, &platform, &record);

    // Assert -- it used to be left out of the record for good.
    assert_eq!(windows_of(&next, 0, 1), vec![2]);
}
