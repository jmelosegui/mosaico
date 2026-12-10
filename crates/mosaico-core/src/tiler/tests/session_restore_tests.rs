//! A daemon restarted, cleanly or after being killed, puts each window
//! back on the workspace it was on (#295).

use crate::LayoutKind;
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

/// Two monitors. The first shows workspace 1, with window 1, while
/// windows 2 and 3 are on its workspace 2, laid out as a vertical stack
/// in monocle with window 3. The second shows workspace 5, with window 5,
/// and window 4 is on its workspace 1.
fn spread(record: &TempRecord) -> (FakePlatform, TilingManager<FakePlatform>) {
    let platform = FakePlatform::new(2, &[(1, 0), (2, 0), (3, 0), (4, 1), (5, 1)]);
    let mut manager = start(&platform, Some(record.file()), &config());
    let first = manager.tiler().monitors()[0].id();
    for window in [2, 3] {
        let window = wid(window);
        assert!(manager.order(Order::Send {
            window,
            workspace: 1
        }));
    }
    let layout = LayoutKind::VerticalStack;
    assert!(manager.order(Order::Layout {
        monitor: first,
        workspace: 1,
        layout,
    }));
    assert!(manager.order(Order::Monocle {
        monitor: first,
        on: true,
    }));
    assert!(manager.order(Order::Show {
        monitor: first,
        workspace: 0,
    }));
    let window = wid(5);
    assert!(manager.order(Order::Send {
        window,
        workspace: 4
    }));
    assert_spread(&platform, &manager);
    (platform, manager)
}

/// The windows of workspace `ws` of monitor `mon`, in order.
fn windows_of(manager: &TilingManager<FakePlatform>, mon: usize, ws: usize) -> Vec<u64> {
    let ws = &manager.tiler().monitors()[mon].workspaces()[ws];
    ws.windows().iter().map(|w| w.raw()).collect()
}

/// Asserts the next daemon put every window of [`spread`] back.
fn assert_spread(platform: &FakePlatform, next: &TilingManager<FakePlatform>) {
    let monitors = next.tiler().monitors();
    assert_eq!(windows_of(next, 0, 0), vec![1]);
    assert_eq!(
        windows_of(next, 0, 1),
        vec![2, 3],
        "workspace 2 lost its windows"
    );
    assert_eq!(windows_of(next, 1, 0), vec![4]);
    assert_eq!(windows_of(next, 1, 4), vec![5]);
    assert_eq!(monitors[0].active_workspace(), 0);
    assert_eq!(monitors[1].active_workspace(), 4);
    let second = &monitors[0].workspaces()[1];
    assert_eq!(second.layout_kind(), LayoutKind::VerticalStack);
    assert!(second.monocle());
    assert_eq!(second.monocle_window(), Some(wid(3)));
    for id in [2, 3, 4] {
        assert!(platform.window(id).cloaked, "window {id} is in view");
    }
    for id in [1, 5] {
        assert!(!platform.window(id).cloaked, "window {id} is out of view");
    }
}

#[test]
fn a_restarted_daemon_puts_each_window_back_on_its_workspace() {
    // Arrange
    let record = TempRecord::new("session-restart");
    let (platform, mut manager) = spread(&record);

    // Act -- `mosaico stop`, then `mosaico start`.
    manager.restore_all_windows();
    drop(manager);
    let next = start(&platform, Some(record.file()), &config());

    // Assert -- #295: every window used to come back on the workspace on
    // screen of its monitor.
    assert_spread(&platform, &next);
}

#[test]
fn a_daemon_started_after_one_was_killed_puts_each_window_back_on_its_workspace() {
    // Arrange
    let record = TempRecord::new("session-killed");
    let (platform, manager) = spread(&record);

    // Act
    drop(manager);
    let next = start(&platform, Some(record.file()), &config());

    // Assert
    assert_spread(&platform, &next);
}
