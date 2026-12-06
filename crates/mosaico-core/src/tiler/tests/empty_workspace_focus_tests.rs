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

/// Typing on the left, then over to the empty right monitor, where a
/// launcher opens at the pointer and closes once it started an app. The
/// system hands focus back to window 1 as the launcher closes.
fn launched_from_the_right() -> Harness {
    let mut h = typing_on_the_left();
    h.action(Action::Focus(Direction::Right));
    h.event(WindowEvent::Focused { window: wid(50) });
    h.event(WindowEvent::Focused { window: wid(1) });
    h
}

#[test]
fn an_app_started_from_a_launcher_opens_where_the_launcher_was() {
    // Arrange
    let mut h = launched_from_the_right();

    // Act -- the app's window shows up next to window 1, where the
    // system put it.
    h.open(2, 0);

    // Assert
    assert_eq!(h.active(1), vec![2]);
    assert_eq!(h.active(0), vec![1]);
}

#[test]
fn an_app_started_from_a_launcher_is_moved_toward_where_the_launcher_was() {
    // Arrange
    let mut h = launched_from_the_right();
    let mut hidden = FakeWindow::app(0);
    hidden.visible = false;
    h.desktop.windows.insert(wid(2), hidden);

    // Act -- created hidden, so it is moved before it is shown.
    let effects = h.event(WindowEvent::Created { window: wid(2) }).to_vec();

    // Assert
    let moved_right = effects.iter().any(
        |e| matches!(*e, Effect::PrePlace { window, rect } if window == wid(2) && rect.x >= MON_W),
    );
    assert!(moved_right, "{effects:?}");
}

#[test]
fn a_new_window_opens_on_the_focused_monitor_when_the_pointer_does_not_follow() {
    // Arrange -- the pointer was left on monitor 1, but it does not
    // follow focus, so it says nothing about where the user is.
    let mut h = Harness::new(2, &[(1, 0)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.desktop.cursor = Some((MON_W + 100, 100));

    // Act
    h.open(2, 0);

    // Assert
    assert_eq!(h.active(0), vec![1, 2]);
}

#[test]
fn a_workspace_switch_right_after_an_app_opens_acts_where_it_opened() {
    // Arrange -- the app's window opened on monitor 1, and its own focus
    // report has not come yet.
    let mut h = launched_from_the_right();
    h.open(2, 0);

    // Act
    h.action(Action::GoToWorkspace(2));

    // Assert -- the monitor the app opened on switches, not monitor 0.
    assert_eq!(h.tiler.monitors()[1].active_workspace(), 1);
    assert_eq!(h.tiler.monitors()[0].active_workspace(), 0);
}

#[test]
fn an_app_started_from_a_taskbar_on_the_monitors_edge_opens_on_that_monitor() {
    // Arrange -- monitor 0 keeps its taskbar on its right edge, next to
    // monitor 1, and the user starts an app from it.
    let mut h = typing_on_the_left();
    let mut monitors = displays(2);
    monitors[0].work_area.width = MON_W - 100;
    let bar = BarReservation::default();
    h.step(Input::WorkAreas { monitors, bar });
    h.desktop.cursor = Some((MON_W - 10, 500));

    // Act -- the app's window shows up on monitor 1.
    h.open(2, 1);

    // Assert -- the pointer is on monitor 0, nearer monitor 1's work area
    // than its own.
    assert_eq!(h.active(0), vec![1, 2]);
    assert!(h.active(1).is_empty());
}
