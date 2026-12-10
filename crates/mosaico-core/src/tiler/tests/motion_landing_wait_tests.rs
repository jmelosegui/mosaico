//! A window lands where a posted placement takes it on its report of the
//! placement: not on that of a frame still queued ahead of it, however
//! late the placement's comes, and wherever it leaves the window. A window
//! the user grabs is no longer waited for, and one that a placement made
//! without a wait leaves there has nothing drawn later.

use crate::frames::FrameControl;
use crate::id::wid;
use crate::tiler::Platform;
use crate::tiler::tests::fake_platform::Call;
use crate::{Action, WindowEvent};

use super::super::posted_tests::slow_swap;
use super::super::{Manager, REFRESH, animated, bordered_at, frame_by_frame, swap, two};
use super::bordered;

/// Window 1 reports where it is.
fn report(manager: &mut Manager) {
    manager.handle_event(&WindowEvent::LocationChanged { window: wid(1) });
}

#[test]
fn a_window_that_has_not_reported_its_placement_keeps_its_border_until_it_does() {
    // Arrange -- window 1 stops responding once it got to the first frame
    // of a swap, which ends the swap with its placement held back behind
    // the frame.
    let (platform, mut manager) = two(&animated());
    let right = platform.window(2).rect;
    swap(&mut manager);
    platform.advance(REFRESH);
    manager.frame();
    platform.edit(1, |w| w.hung = true);
    frame_by_frame(&platform, &mut manager);
    let due = manager.frame_due(Some(platform.now()));
    platform.advance(REFRESH * 120);
    let waited = platform.take_calls();

    // Act -- much later its application responds, gets to what is queued
    // for it, and reports where each leaves the window, the placement 10
    // pixels wider than placed, as a console sized to whole text cells may.
    platform.edit(1, |w| w.hung = false);
    platform.catch_up(1);
    report(&mut manager);
    platform.catch_up(1);
    platform.edit(1, |w| w.rect.width += 10);
    report(&mut manager);

    // Assert -- nothing is drawn ahead of it, nothing wakes the daemon for
    // it, and it lands on its report, wherever that leaves it.
    assert_eq!(due, None);
    let repainted = waited.contains(&Call::Repaint(wid(1)));
    assert!(!bordered(&waited, 1) && !repainted, "{waited:?}");
    let calls = platform.take_calls();
    assert!(calls.contains(&Call::Repaint(wid(1))), "{calls:?}");
    assert!(bordered_at(&calls, 1, right), "{calls:?}");
}

#[test]
fn a_window_that_reports_the_frame_ahead_of_its_placement_lands_only_on_the_placement() {
    // Arrange -- window 1, slow, has its placement behind its first frame.
    let (platform, mut manager, [_, right]) = slow_swap();

    // Act -- it gets to the frame, and reports it, away from its slot;
    // then to its placement, posted on that report, and reports that.
    platform.catch_up_queued(1);
    report(&mut manager);
    let framed = platform.take_calls();
    platform.catch_up(1);
    report(&mut manager);

    // Assert -- it lands on the report of the placement, not before.
    assert!(!framed.contains(&Call::Repaint(wid(1))), "{framed:?}");
    assert!(!bordered(&framed, 1), "{framed:?}");
    let calls = platform.take_calls();
    assert!(calls.contains(&Call::Repaint(wid(1))), "{calls:?}");
    assert!(bordered_at(&calls, 1, right), "{calls:?}");
}

#[test]
fn a_window_the_user_grabs_on_its_way_is_no_longer_waited_for() {
    // Arrange -- window 1, slow, has its placement on its way.
    let (platform, mut manager, _) = slow_swap();

    // Act -- the user grabs it, and drags it away.
    manager.handle_event(&WindowEvent::move_started(wid(1)));
    platform.edit(1, |w| w.rect.y += 100);
    report(&mut manager);

    // Assert -- nothing is left to draw for it.
    assert_eq!(manager.frame_due(Some(platform.now())), None);
}

#[test]
fn a_window_placed_again_where_it_was_sent_and_found_there_is_no_longer_waited_for() {
    // Arrange -- window 1, slow, gets to everything, two pixels narrower,
    // as a window that rounds its size may, without its reports being
    // passed on to the tiler.
    let (platform, mut manager, _) = slow_swap();
    for _ in 0..4 {
        platform.catch_up(1);
        platform.reported(wid(1));
    }
    platform.edit(1, |w| w.rect.width -= 2);

    // Act -- laid out again, it is placed where it was sent last, and found
    // there: that placement is not waited for, nor is the one before.
    manager.handle_action(&Action::Retile);
    platform.take_calls();
    report(&mut manager);

    // Assert
    let calls = platform.take_calls();
    assert!(!calls.contains(&Call::Repaint(wid(1))), "{calls:?}");
}
