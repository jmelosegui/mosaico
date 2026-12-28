//! A layout picked before the daemon stopped, and the configured layout
//! the next daemon starts with (#337).
//!
//! The record of the workspaces puts a picked layout back, so a restart
//! leaves the workspaces as they were. A configured layout changed while
//! no daemon ran is the later, explicit choice, and replaces the pick as
//! it does when the configuration is reloaded.

use crate::LayoutKind;
use crate::config::{Config, WorkspaceMode};

use super::fake_platform::FakePlatform;
use super::manager_support::{TempRecord, start};
use super::*;

fn config() -> Config {
    let mut config = Config::with_gap(8);
    config.workspaces.mode = WorkspaceMode::PerMonitor;
    config
}

/// A daemon where a vertical stack is picked for workspace 1, stopped
/// cleanly, then the next one started with `next`.
fn restarted_with(test: &str, next: &Config) -> TilingManager<FakePlatform> {
    let record = TempRecord::new(test);
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, Some(record.file()), &config());
    let monitor = manager.tiler().monitors()[0].id();
    assert!(manager.order(Order::Layout {
        monitor,
        workspace: 0,
        layout: LayoutKind::VerticalStack,
    }));
    manager.restore_all_windows();
    drop(manager);
    start(&platform, Some(record.file()), next)
}

fn layout_of_first(manager: &TilingManager<FakePlatform>) -> LayoutKind {
    manager.tiler().monitors()[0].workspaces()[0].layout_kind()
}

#[test]
fn a_picked_layout_is_put_back_while_the_configured_one_is_the_same() {
    // Arrange / Act
    let next = restarted_with("session-layout-same", &config());

    // Assert
    assert_eq!(layout_of_first(&next), LayoutKind::VerticalStack);
}

#[test]
fn a_configured_layout_changed_while_stopped_replaces_the_picked_one() {
    // Arrange -- the layout of workspace 1 is set while no daemon runs.
    let mut changed = config();
    changed.workspaces.layouts.insert(1, LayoutKind::Rows);

    // Act
    let next = restarted_with("session-layout-changed", &changed);

    // Assert
    assert_eq!(layout_of_first(&next), LayoutKind::Rows);
}

#[test]
fn a_default_layout_changed_while_stopped_replaces_the_picked_one() {
    // Arrange
    let mut changed = config();
    changed.layout.default = LayoutKind::Columns;

    // Act
    let next = restarted_with("session-layout-default", &changed);

    // Assert
    assert_eq!(layout_of_first(&next), LayoutKind::Columns);
}
