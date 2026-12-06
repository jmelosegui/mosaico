//! Landing on a monitor whose workspace is empty (#280): the user is on
//! the left monitor typing in a window, moves to the right monitor, which
//! shows an empty workspace, and expects keyboard focus and the pointer
//! to go with them. Whatever the OS then reports focused is followed.

use crate::Direction;
use crate::config::Color;

use super::*;

const FOCUSED: &str = "#111111";

fn following_cursor() -> Settings {
    let mut settings = Settings {
        mouse_follows_focus: true,
        ..Settings::with_gap(8)
    };
    settings.borders.colors.focused = FOCUSED.into();
    settings.borders.colors.unfocused = "#222222".into();
    settings
}

/// The color of the last border the latest step drew around `window`.
fn border_color(h: &Harness, window: u64) -> Option<Color> {
    h.effects.iter().rev().find_map(|e| match e {
        Effect::Border { window: w, style } if *w == wid(window) => style.as_ref().map(|s| s.color),
        _ => None,
    })
}

/// Window 1 focused on monitor 0, and monitor 1 showing an empty workspace.
fn typing_on_the_left() -> Harness {
    let mut h = Harness::with_settings(following_cursor(), 2, &[(1, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h
}

fn right_monitor() -> Rect {
    Rect::new(MON_W, 0, MON_W, MON_H)
}

#[test]
fn moving_to_an_empty_monitor_takes_keyboard_focus_off_the_window_left() {
    // Arrange
    let mut h = typing_on_the_left();

    // Act
    h.action(Action::Focus(Direction::Right));

    // Assert -- no window keeps keys, so a key pressed now (alt, say)
    // does not reach window 1.
    assert_eq!(h.desktop.focused, None);
    assert_eq!(h.tiler.focused_monitor(), 1);
    assert_eq!(h.tiler.focused_window(), None);
}

#[test]
fn moving_to_an_empty_monitor_takes_the_pointer_there() {
    // Arrange
    let mut h = typing_on_the_left();

    // Act
    h.action(Action::Focus(Direction::Right));

    // Assert -- a launcher that opens where the pointer is opens on the
    // monitor the user moved to.
    let area = right_monitor();
    assert_eq!(h.desktop.cursor, Some((area.center_x(), area.center_y())));
}

#[test]
fn the_window_left_is_followed_when_the_os_gives_it_focus_back() {
    // Arrange -- the pointer is still on the empty monitor.
    let mut h = typing_on_the_left();
    h.action(Action::Focus(Direction::Right));

    // Act -- the user presses Esc, and the system hands keyboard focus
    // back to window 1.
    h.event(WindowEvent::Focused { window: wid(1) });

    // Assert -- the window that has the keys has the focused border.
    assert_eq!(h.tiler.focused_window(), Some(wid(1)));
    assert_eq!(h.tiler.focused_monitor(), 0);
    assert_eq!(border_color(&h, 1), Color::from_hex(FOCUSED));
}
