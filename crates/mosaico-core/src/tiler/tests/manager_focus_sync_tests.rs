//! The tiling manager keeps the focus the system reports, however soon
//! after its own focus changes it comes.

use crate::config::Config;
use crate::{Action, Direction, WindowEvent};

use super::fake_platform::FakePlatform;
use super::manager_support::start;
use super::*;

#[test]
fn the_window_that_has_focus_after_a_close_is_followed_after_quick_switches() {
    // Arrange -- window 1 on monitor 0 and window 2 on monitor 1, and the
    // user switches between them quickly, ending on window 2.
    let platform = FakePlatform::new(2, &[(1, 0), (2, 1)]);
    let mut manager = start(&platform, None, &Config::with_gap(8));
    manager.flush_pending();
    for direction in [Direction::Right, Direction::Left, Direction::Right] {
        manager.handle_action(&Action::Focus(direction));
        manager.flush_pending();
    }
    assert_eq!(platform.focused(), Some(wid(2)));

    // Act -- window 2 closes, and the system gives focus to window 1.
    platform.close_window(2);
    manager.handle_event(&WindowEvent::Destroyed { window: wid(2) });
    platform.give_focus(1);
    manager.handle_event(&WindowEvent::Focused { window: wid(1) });
    manager.flush_pending();

    // Assert -- window 1 has the keys, so it has the focus.
    assert_eq!(manager.tiler().focused_window(), Some(wid(1)));
}
