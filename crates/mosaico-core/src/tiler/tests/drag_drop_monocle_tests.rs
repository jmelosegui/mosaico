//! Dragging the window monocle shows onto another monitor: it goes there,
//! and monocle ends on the workspace it left, with `drag_to_swap` on and
//! off (#291).

use crate::id::wid;
use crate::tiler::Settings;
use crate::tiler::tests::{Harness, MON_H, MON_W};
use crate::{Action, Rect, WindowEvent};

use super::super::support::{center, drag_to, swapping};

/// Windows 1 and 2 on the first monitor, in monocle with window 1, and
/// window 3 on the second.
fn monocle_on_first(settings: Settings) -> Harness {
    let mut h = Harness::with_settings(settings, 2, &[(1, 0), (2, 0), (3, 1)]);
    h.event(WindowEvent::Focused { window: wid(1) });
    h.action(Action::ToggleMonocle);
    h
}

/// Asserts monocle ended on the first monitor's workspace, which tiles
/// window 2 alone, and window 1 is on the second monitor.
fn assert_monocle_ended(h: &Harness) {
    let ws = h.workspace(0, 0);
    assert!(!ws.monocle(), "monocle stayed on the workspace left");
    assert_eq!(ws.monocle_window(), None);
    assert_eq!(h.active(0), vec![2]);
    assert!(h.active(1).contains(&1));
    assert_eq!(h.rect_of(2), Rect::new(8, 8, MON_W - 16, MON_H - 16));
}

#[test]
fn dragging_the_monocle_window_onto_another_monitor_ends_monocle_where_it_left() {
    // Arrange
    let mut h = monocle_on_first(swapping());
    let there = center(h.rect_of(3));

    // Act
    drag_to(&mut h, 1, there);

    // Assert -- #291: monocle used to stay on, waiting for window 1.
    assert_monocle_ended(&h);
}

#[test]
fn with_drag_to_swap_off_dragging_the_monocle_window_away_ends_monocle_too() {
    // Arrange
    let mut h = monocle_on_first(Settings::with_gap(8));
    let there = center(h.rect_of(3));

    // Act
    drag_to(&mut h, 1, there);

    // Assert
    assert_monocle_ended(&h);
}

#[test]
fn with_drag_to_swap_off_the_window_dragged_away_takes_monitor_focus_with_it() {
    // Arrange
    let mut h = monocle_on_first(Settings::with_gap(8));
    let there = center(h.rect_of(3));

    // Act -- then the user turns monocle on for the window, now on the
    // second monitor.
    drag_to(&mut h, 1, there);
    h.action(Action::ToggleMonocle);

    // Assert -- focus used to stay on the first monitor, so monocle went
    // on there, with window 1 as its monocle window though it is not on it.
    assert_eq!(h.tiler.focused_monitor(), 1);
    assert!(!h.workspace(0, 0).monocle());
    assert!(h.workspace(1, 0).monocle());
    assert_eq!(h.workspace(1, 0).monocle_window(), Some(wid(1)));
}
