//! Pausing through the tiling manager, as the daemon does for the CLI,
//! the tray, the bar and the toggle-pause hotkey (#311).

use crate::config::Config;

use super::fake_platform::FakePlatform;
use super::manager_support::{settle, start, tiled};
use super::*;

#[test]
fn a_window_opened_while_paused_is_tiled_once_resumed() {
    // Arrange
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, None, &Config::with_gap(8));
    manager.set_paused(true);

    // Act
    platform.open_window(99, FakeWindow::app(0));
    manager.handle_event(&WindowEvent::Created { window: wid(99) });
    settle(&platform, &mut manager);
    let while_paused = tiled(&manager, 0);
    manager.set_paused(false);
    settle(&platform, &mut manager);

    // Assert
    assert_eq!(while_paused, vec![1, 2]);
    assert_eq!(tiled(&manager, 0), vec![1, 2, 99]);
    assert!(!manager.paused());
}

#[test]
fn toggle_pause_pauses_and_resumes() {
    // Arrange
    let platform = FakePlatform::new(1, &[(1, 0)]);
    let mut manager = start(&platform, None, &Config::with_gap(8));

    // Act
    manager.handle_action(&Action::TogglePause);
    let paused = manager.paused();
    manager.handle_action(&Action::TogglePause);

    // Assert
    assert!(paused);
    assert!(!manager.paused());
}

#[test]
fn pausing_twice_or_resuming_while_running_changes_nothing() {
    // Arrange
    let platform = FakePlatform::new(1, &[(1, 0), (2, 0)]);
    let mut manager = start(&platform, None, &Config::with_gap(8));
    settle(&platform, &mut manager);
    platform.take_calls();

    // Act
    manager.set_paused(false);
    manager.set_paused(true);
    manager.set_paused(true);
    settle(&platform, &mut manager);

    // Assert -- nothing laid out again
    assert!(manager.paused());
    assert!(platform.take_calls().is_empty());
}
