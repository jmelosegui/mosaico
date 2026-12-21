//! The windows a report of where they are leaves where they are, beside
//! the tiled window that moved itself out of its slot (#310).

use crate::event::{DragStart, Grab};
use crate::id::wid;
use crate::{Action, Rect, WindowEvent};

use super::{Harness, MON_H, MON_W};

/// Two windows side by side on one monitor, window 2 focused, and the
/// slot of each.
fn two() -> (Harness, [Rect; 2]) {
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.event(WindowEvent::Focused { window: wid(2) });
    let slots = [1, 2].map(|id| h.rect_of(id));
    (h, slots)
}

/// Whether the last step placed window `id`.
fn places(h: &Harness, id: u64) -> bool {
    h.placements().iter().any(|&(w, ..)| w == id)
}

/// Window `id` reports where it is.
fn reports(h: &mut Harness, id: u64) {
    h.event(WindowEvent::LocationChanged { window: wid(id) });
}

#[test]
fn a_window_in_its_slot_that_reports_where_it_is_is_not_placed() {
    // Arrange
    let (mut h, _) = two();

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_window_that_sized_itself_where_its_slot_starts_is_left_that_size() {
    // Arrange -- window 1 is a console, which sizes itself to whole text
    // cells, or one that cannot be as small as its slot.
    let (mut h, [slot, _]) = two();
    h.window(1).rect = Rect::new(slot.x, slot.y, slot.width + 10, slot.height + 7);

    // Act
    reports(&mut h, 1);

    // Assert -- putting it back would only have it size itself again.
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_window_off_its_slot_by_a_pixel_or_two_is_not_placed() {
    // Arrange
    let (mut h, [slot, _]) = two();
    h.window(1).rect = Rect::new(slot.x + 2, slot.y - 1, slot.width, slot.height);

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_maximized_window_without_focus_is_left_maximized() {
    // Arrange -- window 1, without focus, is maximized by its application.
    let (mut h, _) = two();
    h.window(1).maximized = true;
    h.window(1).rect = Rect::new(0, 0, MON_W, MON_H);

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_window_that_fills_the_monitor_as_a_fullscreen_one_does_is_left_there() {
    // Arrange -- a video player in window 1 goes fullscreen, which covers
    // the monitor without being maximized.
    let (mut h, _) = two();
    h.window(1).rect = Rect::new(0, 0, MON_W, MON_H);

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_window_that_goes_fullscreen_on_another_monitor_is_left_there() {
    // Arrange -- window 1, tiled on the first of two monitors, is a video
    // player the user sends fullscreen to the second one.
    let mut h = Harness::new(2, &[(1, 0), (2, 0), (3, 1)]);
    h.window(1).rect = Rect::new(MON_W, 0, MON_W, MON_H);
    h.window(1).monitor = 1;

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_minimized_window_is_left_minimized() {
    // Arrange -- window 1 is minimized, which is not reported yet, and the
    // system parks it off screen.
    let (mut h, _) = two();
    h.window(1).minimized = true;
    h.window(1).rect = Rect::new(-32000, -32000, 160, 28);

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_floating_window_the_user_moved_is_left_where_they_put_it() {
    // Arrange -- window 2 floats.
    let (mut h, _) = two();
    h.action(Action::ToggleFloat);
    let moved = Rect::new(500, 300, 640, 480);
    h.window(2).rect = moved;

    // Act
    reports(&mut h, 2);

    // Assert
    assert!(!places(&h, 2), "{:?}", h.effects);
    assert_eq!(h.rect_of(2), moved);
}

#[test]
fn a_window_the_user_drags_is_not_put_back_while_they_drag_it() {
    // Arrange -- the user grabs window 1 by its title bar.
    let (mut h, [slot, _]) = two();
    h.event(WindowEvent::Focused { window: wid(1) });
    let start = DragStart {
        grab: Some(Grab::TitleBar),
        rect: Some(slot),
        maximized: Some(false),
        pointer: Some((slot.center_x(), slot.y + 10)),
    };
    h.event(WindowEvent::MoveStarted {
        window: wid(1),
        start,
    });
    h.window(1).rect = Rect::new(slot.x + 200, slot.y + 150, slot.width, slot.height);

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn a_window_on_a_workspace_out_of_view_is_not_placed() {
    // Arrange -- window 1 is sent to workspace 2, which comes into view
    // with it, so window 2 is on workspace 1, out of view, and is moved.
    let (mut h, [_, slot]) = two();
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::SendToWorkspace(2));
    assert_eq!(h.active(0), [1]);
    h.window(2).rect = Rect::new(slot.x - 200, slot.y + 150, 640, 480);

    // Act
    reports(&mut h, 2);

    // Assert
    assert!(!places(&h, 2), "{:?}", h.effects);
}

#[test]
fn a_window_behind_the_monocle_one_is_not_placed() {
    // Arrange -- window 2 fills the monitor in monocle, window 1 behind.
    let (mut h, _) = two();
    h.action(Action::ToggleMonocle);
    h.window(1).rect = Rect::new(300, 200, 640, 480);

    // Act
    reports(&mut h, 1);

    // Assert
    assert!(!places(&h, 1), "{:?}", h.effects);
}

#[test]
fn while_paused_a_window_that_moved_out_of_its_slot_is_left_there() {
    // Arrange -- paused, then window 1, without focus, moves itself, and
    // window 2, with focus, is moved by the user.
    let (mut h, [one, two_slot]) = two();
    h.action(Action::TogglePause);
    h.window(1).rect = Rect::new(one.x + 200, one.y + 150, one.width, one.height);
    h.window(2).rect = Rect::new(two_slot.x - 300, two_slot.y + 100, 600, 400);

    // Act
    reports(&mut h, 1);
    let one_placed = places(&h, 1);
    reports(&mut h, 2);

    // Assert -- the desktop is the user's until they resume (#311).
    assert!(!one_placed, "window 1 was put back while paused");
    assert!(!places(&h, 2), "{:?}", h.effects);
}

#[test]
fn a_window_a_little_smaller_than_its_slot_where_it_starts_is_left_that_size() {
    // Arrange -- window 1 is a console, which sizes itself to whole text
    // cells, so it falls short of its slot by less than a cell each way.
    let (mut h, [slot, _]) = two();
    h.window(1).rect = Rect::new(slot.x, slot.y, slot.width - 15, slot.height - 30);

    // Act
    reports(&mut h, 1);

    // Assert -- putting it back would only have it size itself again.
    assert!(!places(&h, 1), "{:?}", h.effects);
}
