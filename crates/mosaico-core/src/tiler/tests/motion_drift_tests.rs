//! A tiled window that moves itself out of its slot is put back by the
//! tiling manager, not while its own placement is still on its way to it,
//! and not from what was kept for a closed window whose handle a new one
//! is given (#310).

use crate::id::wid;
use crate::tiler::tests::fake_desktop::FakeWindow;
use crate::tiler::tests::fake_platform::{Call, FakePlatform};
use crate::tiler::tests::manager_support::{settle, still};
use crate::{Rect, WindowEvent};

use super::posted_tests::slow_swap;
use super::{animated, placements, step, swap, two, wait_for_landing};

/// Where window `id` was placed among `calls`.
fn placed(calls: &[Call], id: u64) -> Vec<Rect> {
    (placements(calls).into_iter())
        .filter(|&(w, _)| w == id)
        .map(|(_, rect)| rect)
        .collect()
}

/// Window `id` moves itself to `rect`, and the platform reports it.
fn moves_itself(platform: &FakePlatform, manager: &mut super::Manager, id: u64, rect: Rect) {
    platform.edit(id, |w| w.rect = rect);
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(id) });
}

#[test]
fn a_window_that_moves_itself_out_of_its_slot_is_placed_back_by_the_manager() {
    // Arrange -- #310: two windows side by side, transitions off.
    let (platform, mut manager) = two(&still());
    let slot = platform.window(2).rect;

    // Act -- window 2 restores the place its application saved.
    moves_itself(&platform, &mut manager, 2, Rect::new(100, 100, 900, 700));

    // Assert
    let calls = platform.take_calls();
    assert_eq!(placed(&calls, 2), [slot], "{calls:?}");
    assert_eq!(platform.window(2).rect, slot);
}

#[test]
fn a_window_that_moves_itself_away_after_its_transition_is_placed_back() {
    // Arrange -- a swap that animated is over, each window in its slot.
    let (platform, mut manager) = two(&animated());
    swap(&mut manager);
    settle(&platform, &mut manager);
    let slot = platform.window(1).rect;
    platform.take_calls();

    // Act
    moves_itself(&platform, &mut manager, 1, Rect::new(300, 200, 640, 480));
    settle(&platform, &mut manager);

    // Assert
    assert_eq!(platform.window(1).rect, slot);
}

#[test]
fn a_window_a_display_change_stopped_on_its_way_is_not_put_back_before_the_rebuild() {
    // Arrange -- a swap animates, has taken a frame step, and a display
    // change is noted, which stops both windows where they are.
    let (platform, mut manager) = two(&animated());
    swap(&mut manager);
    assert!(step(&platform, &mut manager));
    manager.display_changing();
    platform.take_calls();

    // Act -- window 1 reports where its first frame took it, after its
    // application caught up with it.
    platform.catch_up(1);
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });

    // Assert -- it waits for the rebuild, which places it.
    let calls = platform.take_calls();
    assert!(placed(&calls, 1).is_empty(), "{calls:?}");
}

#[test]
fn a_window_reporting_where_its_frames_took_it_is_not_put_back_while_it_moves() {
    // Arrange -- a swap animates, and has taken a frame step.
    let (platform, mut manager) = two(&animated());
    swap(&mut manager);
    assert!(step(&platform, &mut manager));
    platform.take_calls();

    // Act -- window 1 reports where its first frame took it, on its way.
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });

    // Assert -- nothing cuts its motion short.
    let calls = platform.take_calls();
    assert!(placed(&calls, 1).is_empty(), "{calls:?}");
    assert!(manager.wants_frames());
}

#[test]
fn a_window_whose_placement_is_still_queued_is_not_put_back() {
    // Arrange -- window 1, slow, is still to get to the placement that
    // takes it to the right slot, and the desktop has it in the left one.
    let (platform, mut manager, _) = slow_swap();

    // Act -- it reports where it is, still on its way.
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });

    // Assert -- the placement on its way is left to land.
    let calls = platform.take_calls();
    assert!(placed(&calls, 1).is_empty(), "{calls:?}");
}

#[test]
fn a_new_window_given_the_handle_of_one_still_on_its_way_is_put_back_once_it_moves_itself() {
    // Arrange -- window 1, slow, closes before it got to its placement, and
    // a new window is given its handle.
    let (platform, mut manager, _) = slow_swap();
    platform.close_window(1);
    manager.handle_event(&WindowEvent::Destroyed { window: wid(1) });
    platform.open_window(1, FakeWindow::app(0));
    manager.handle_event(&WindowEvent::Created { window: wid(1) });
    settle(&platform, &mut manager);
    wait_for_landing(&platform, &mut manager);
    let slot = platform.window(1).rect;
    platform.take_calls();

    // Act -- it restores the place its application saved.
    moves_itself(&platform, &mut manager, 1, Rect::new(300, 200, 640, 480));
    settle(&platform, &mut manager);
    wait_for_landing(&platform, &mut manager);

    // Assert -- nothing kept for the closed window holds it back.
    assert_eq!(platform.window(1).rect, slot);
}
