//! The pointer a drag holds through the focus changes the tiler makes
//! without it, as a click on the bar of another monitor, and their
//! reports, and focus follows mouse while a window is held.

use crate::action::Origin;
use crate::event::{DragStart, Edges, Grab};
use crate::id::wid;
use crate::tiler::TilingManager;
use crate::tiler::tests::fake_platform::{Call, DESKTOP, FakePlatform};
use crate::tiler::tests::manager_support::{start, still};
use crate::{Action, Direction, WindowEvent};

use super::tests::{centered_on, moves_pointer};

/// The manager on windows 1 and 2 on the first monitor and window 3 on
/// the second, the pointer following focus, with window 1 held by `grab`.
fn holding(grab: Grab) -> (FakePlatform, TilingManager<FakePlatform>) {
    let platform = FakePlatform::new(2, &[(1, 0), (2, 0), (3, 1)]);
    let mut manager = start(&platform, None, &still());
    manager.flush_pending();
    let start = DragStart {
        grab: Some(grab),
        ..DragStart::default()
    };
    let window = wid(1);
    manager.handle_event(&WindowEvent::MoveStarted { window, start });
    platform.take_calls();
    (platform, manager)
}

/// A click on the second monitor's bar moves focus there, which window 3
/// reports, then a key gives focus to window 2, and the user lets go of
/// window 1. Returns the calls before it is let go and those after.
fn bar_then_key(
    platform: &FakePlatform,
    manager: &mut TilingManager<FakePlatform>,
) -> [Vec<Call>; 2] {
    manager.handle_action_from(&Action::CycleLayout, Origin::Bar(1));
    manager.flush_pending();
    manager.handle_event(&WindowEvent::Focused { window: wid(3) });
    manager.handle_action(&Action::Focus(Direction::Left));
    manager.flush_pending();
    let held = platform.take_calls();
    manager.handle_event(&WindowEvent::moved(wid(1)));
    manager.flush_pending();
    [held, platform.take_calls()]
}

#[test]
fn a_bar_moving_focus_mid_drag_leaves_the_pointer_held_through_its_report() {
    // Arrange -- window 1 held by its title bar.
    let (platform, mut manager) = holding(Grab::TitleBar);

    // Act
    let [held, dropped] = bar_then_key(&platform, &mut manager);

    // Assert -- the pointer goes to window 2 only once window 1 is let go.
    assert!(!moves_pointer(&held), "{held:?}");
    let at = platform.window(2).rect;
    assert!(dropped.contains(&centered_on(at)), "{dropped:?}");
}

#[test]
fn a_bar_moving_focus_mid_resize_leaves_the_pointer_held_through_its_report() {
    // Arrange -- window 1 held by its right edge.
    let right = Edges {
        right: true,
        ..Edges::default()
    };
    let (platform, mut manager) = holding(Grab::Edges(right));

    // Act
    let [held, dropped] = bar_then_key(&platform, &mut manager);

    // Assert
    assert!(!moves_pointer(&held), "{held:?}");
    let at = platform.window(2).rect;
    assert!(dropped.contains(&centered_on(at)), "{dropped:?}");
}

#[test]
fn focus_follows_mouse_waits_until_the_held_window_is_let_go() {
    // Arrange -- window 1 held by its title bar.
    let (platform, mut manager) = holding(Grab::TitleBar);

    // Act -- the pointer rests on window 2 while window 1 is held, then
    // again once it is let go.
    manager.handle_event(&WindowEvent::MouseHover { window: wid(2) });
    manager.flush_pending();
    let held = platform.take_calls();
    manager.handle_event(&WindowEvent::moved(wid(1)));
    manager.handle_event(&WindowEvent::MouseHover { window: wid(2) });
    manager.flush_pending();
    let after = platform.take_calls();

    // Assert
    assert!(!held.contains(&Call::Focus(wid(2))), "{held:?}");
    assert!(after.contains(&Call::Focus(wid(2))), "{after:?}");
}

#[test]
fn a_key_moving_focus_to_an_empty_monitor_mid_drag_leaves_the_pointer_held() {
    // Arrange -- window 1, alone on the first monitor, held by its title
    // bar; the second monitor is empty.
    let platform = FakePlatform::new(2, &[(1, 0)]);
    let mut manager = start(&platform, None, &still());
    manager.flush_pending();
    let start = DragStart {
        grab: Some(Grab::TitleBar),
        ..DragStart::default()
    };
    let window = wid(1);
    manager.handle_event(&WindowEvent::MoveStarted { window, start });
    platform.take_calls();

    // Act -- a key moves focus to the empty monitor, which gives the keys
    // to the desktop.
    manager.handle_action(&Action::Focus(Direction::Right));
    manager.flush_pending();
    let held = platform.take_calls();

    // Assert -- the pointer stays with the user's drag.
    assert!(!moves_pointer(&held), "{held:?}");
}

#[test]
fn the_desktops_own_focus_report_mid_drag_leaves_the_pointer_held() {
    // Arrange -- window 1, alone on the first monitor, held by its title
    // bar, and a key moved focus to the empty second monitor.
    let platform = FakePlatform::new(2, &[(1, 0)]);
    let mut manager = start(&platform, None, &still());
    manager.flush_pending();
    let start = DragStart {
        grab: Some(Grab::TitleBar),
        ..DragStart::default()
    };
    let window = wid(1);
    manager.handle_event(&WindowEvent::MoveStarted { window, start });
    manager.handle_action(&Action::Focus(Direction::Right));
    manager.flush_pending();

    // Act -- the desktop, window 90, reports the focus it was given, then
    // a key moves focus back to the first monitor.
    platform.give_focus(90);
    manager.handle_event(&WindowEvent::Focused { window: wid(90) });
    platform.take_calls();
    manager.handle_action(&Action::Focus(Direction::Left));
    manager.flush_pending();
    let held = platform.take_calls();

    // Assert -- the drag still holds the pointer.
    assert!(!moves_pointer(&held), "{held:?}");
}

/// The manager on window 1, alone on the first monitor of two, held by
/// its title bar 300 pixels from its slot, and a key that moved focus to
/// the empty second monitor, which gave the keys to the desktop.
fn holding_on_the_desktop() -> (FakePlatform, TilingManager<FakePlatform>) {
    let platform = FakePlatform::new(2, &[(1, 0)]);
    let mut manager = start(&platform, None, &still());
    manager.flush_pending();
    let start = DragStart {
        grab: Some(Grab::TitleBar),
        ..DragStart::default()
    };
    let window = wid(1);
    manager.handle_event(&WindowEvent::MoveStarted { window, start });
    platform.edit(1, |w| w.rect.x += 300);
    manager.handle_action(&Action::Focus(Direction::Right));
    manager.flush_pending();
    platform.take_calls();
    (platform, manager)
}

#[test]
fn the_desktops_own_focus_report_mid_drag_leaves_the_window_held() {
    // Arrange
    let (platform, mut manager) = holding_on_the_desktop();

    // Act -- the desktop reports the focus it was given, then the user
    // asks for a retile.
    let window = wid(DESKTOP);
    manager.handle_event(&WindowEvent::Focused { window });
    manager.handle_action(&Action::Retile);
    manager.flush_pending();
    let calls = platform.take_calls();

    // Assert -- nothing places the window the user holds.
    let placed = |c: &Call| matches!(c, Call::Place(w, _) if *w == wid(1));
    assert!(!calls.iter().any(placed), "{calls:?}");
}

#[test]
fn a_launcher_taking_focus_from_the_desktop_mid_drag_lets_the_pointer_go() {
    // Arrange
    let (platform, mut manager) = holding_on_the_desktop();

    // Act -- a launcher, window 50, takes focus before the desktop reports
    // it had it, as though the drag had ended unreported, then a key
    // moves focus back to the first monitor.
    platform.give_focus(50);
    manager.handle_event(&WindowEvent::Focused { window: wid(50) });
    manager.handle_action(&Action::Focus(Direction::Left));
    manager.flush_pending();
    let calls = platform.take_calls();

    // Assert -- the pointer follows focus again.
    assert!(moves_pointer(&calls), "{calls:?}");
}

#[test]
fn a_launcher_after_the_desktops_report_ends_the_drag_on_both_sides() {
    // Arrange -- the desktop reported the focus it was given.
    let (platform, mut manager) = holding_on_the_desktop();
    let window = wid(DESKTOP);
    manager.handle_event(&WindowEvent::Focused { window });

    // Act -- a launcher, window 50, takes focus, then a key moves focus
    // back to the first monitor and the user asks for a retile.
    platform.give_focus(50);
    manager.handle_event(&WindowEvent::Focused { window: wid(50) });
    manager.handle_action(&Action::Focus(Direction::Left));
    manager.handle_action(&Action::Retile);
    manager.flush_pending();
    let calls = platform.take_calls();

    // Assert -- the pointer follows focus, and the window is laid out.
    assert!(moves_pointer(&calls), "{calls:?}");
    let placed = |c: &Call| matches!(c, Call::Place(w, _) if *w == wid(1));
    assert!(calls.iter().any(placed), "{calls:?}");
}
