//! A daemon that dies as it hides a window (#298): the next one has to
//! show the window again, as it does every window in the record of
//! hidden windows.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::WindowEvent;
use crate::config::{Config, HidingBehaviour, WorkspaceMode};

use super::fake_platform::FakePlatform;
use super::manager_support::{TempRecord, start};
use super::*;

fn config() -> Config {
    let mut config = Config::with_gap(8);
    config.layout.hiding = HidingBehaviour::Hide;
    config.workspaces.mode = WorkspaceMode::PerMonitor;
    config
}

#[test]
fn a_window_hidden_as_the_daemon_dies_is_shown_by_the_next_one() {
    // Arrange -- window 2 is sent to workspace 2, and the daemon dies
    // right after the system hides it.
    let record = TempRecord::new("hidden-crash");
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, Some(record.file()), &config());
    platform.give_focus(2);
    manager.handle_event(&WindowEvent::Focused { window: wid(2) });
    platform.die_after_hiding(2);
    let send = AssertUnwindSafe(|| manager.handle_action(&Action::SendToWorkspace(2)));
    assert!(catch_unwind(send).is_err(), "setup: the daemon died");
    assert!(!platform.window(2).visible, "setup: hidden");

    // Act
    let _next = start(&platform, Some(record.file()), &config());

    // Assert
    assert!(platform.window(2).visible, "left hidden for good");
}
