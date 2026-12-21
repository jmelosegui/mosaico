//! A tiled window that moves itself out of its slot, as an application
//! restoring the size and place it saved does, is put back (#310).

use crate::id::wid;
use crate::{Action, Rect, WindowEvent};

use super::super::Timing;
use super::{Harness, MON_H};

/// How many times a window that keeps leaving its slot on its own is put
/// back before it is left where it puts itself.
const CORRECTIONS: usize = 5;

/// Three windows on one monitor, window 3 opened last, so it has focus,
/// and the slot of each.
fn three() -> (Harness, [Rect; 3]) {
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.open(3, 0);
    let slots = [1, 2, 3].map(|id| h.rect_of(id));
    (h, slots)
}

/// Where the last step placed window `id`.
fn placed(h: &Harness, id: u64) -> Vec<Rect> {
    (h.placements().into_iter())
        .filter(|&(w, ..)| w == id)
        .map(|(_, rect, _)| rect)
        .collect()
}

/// Window `id` moves itself to `rect` and reports where it is.
fn moves_itself(h: &mut Harness, id: u64, rect: Rect) {
    h.window(id).rect = rect;
    h.event(WindowEvent::LocationChanged { window: wid(id) });
}

/// Where window `id` puts itself instead of `slot`: the whole height of
/// the monitor at the slot's left edge, as a browser restoring the
/// column it had beside one other window does.
fn saved_place(slot: Rect) -> Rect {
    Rect::new(slot.x, 8, slot.width, MON_H - 16)
}

#[test]
fn a_new_window_that_restores_its_saved_place_is_put_back_in_its_slot() {
    // Arrange -- #310: window 3, just opened and focused, was placed in
    // its slot.
    let (mut h, [_, _, slot]) = three();

    // Act -- it restores the place it saved last time, over window 2.
    moves_itself(&mut h, 3, saved_place(slot));

    // Assert -- it is placed back in its slot, at once and only once, and
    // its neighbours, where they were, are not placed.
    let placements = h.placements();
    let back: Vec<_> = placements.iter().filter(|&&(w, ..)| w == 3).collect();
    assert_eq!(back, [&(3, slot, Timing::Now)], "{:?}", h.effects);
    assert_eq!(h.rect_of(3), slot);
    assert!(placed(&h, 1).is_empty() && placed(&h, 2).is_empty());
}

#[test]
fn a_window_without_focus_that_moves_itself_away_is_put_back_in_its_slot() {
    // Arrange -- window 1 does not have focus.
    let (mut h, [slot, ..]) = three();

    // Act
    moves_itself(&mut h, 1, Rect::new(slot.x + 300, slot.y + 200, 640, 480));

    // Assert
    assert_eq!(placed(&h, 1), [slot], "{:?}", h.effects);
    assert_eq!(h.rect_of(1), slot);
}

#[test]
fn a_window_that_keeps_leaving_its_slot_is_put_back_a_few_times_then_left_alone() {
    // Arrange
    let (mut h, [slot, ..]) = three();
    let away = Rect::new(slot.x + 300, slot.y + 200, 640, 480);

    // Act -- it moves itself away again each time it is put back.
    let mut put_back = 0;
    for _ in 0..CORRECTIONS + 3 {
        moves_itself(&mut h, 1, away);
        put_back += placed(&h, 1).len();
    }

    // Assert -- no fight without end: it is left where it puts itself.
    assert_eq!(put_back, CORRECTIONS);
    assert_eq!(h.rect_of(1), away);
}

#[test]
fn a_window_left_alone_is_put_back_again_once_the_layout_places_it() {
    // Arrange -- window 1 left its slot too often, and was left alone.
    let (mut h, [slot, ..]) = three();
    let away = Rect::new(slot.x + 300, slot.y + 200, 640, 480);
    for _ in 0..CORRECTIONS + 1 {
        moves_itself(&mut h, 1, away);
    }

    // Act -- the user retiles, which places it in its slot, and it moves
    // itself away once more.
    h.action(Action::Retile);
    assert_eq!(h.rect_of(1), slot);
    moves_itself(&mut h, 1, away);

    // Assert
    assert_eq!(placed(&h, 1), [slot], "{:?}", h.effects);
}

#[test]
fn a_new_window_given_the_id_of_one_left_alone_is_put_back() {
    // Arrange -- window 3 left its slot too often, and closed.
    let (mut h, [_, _, slot]) = three();
    let away = Rect::new(slot.x + 40, slot.y + 40, 640, 480);
    for _ in 0..CORRECTIONS + 1 {
        moves_itself(&mut h, 3, away);
    }
    h.desktop.windows.remove(&wid(3));
    h.event(WindowEvent::Destroyed { window: wid(3) });

    // Act -- a new window is given its id, and moves itself away.
    h.open(3, 0);
    let slot = h.rect_of(3);
    moves_itself(&mut h, 3, Rect::new(slot.x + 40, slot.y + 40, 640, 480));

    // Assert
    assert_eq!(placed(&h, 3), [slot], "{:?}", h.effects);
}

#[test]
fn a_window_that_shrinks_itself_where_its_slot_starts_is_put_back_in_its_slot() {
    // Arrange -- window 3, just opened and focused, was placed in its slot.
    let (mut h, [_, _, slot]) = three();

    // Act -- it keeps its corner but goes back to a size of its own, far
    // smaller than its slot, as Zen does on a cold start (#310).
    let shrunk = Rect::new(slot.x, slot.y, slot.width - 86, slot.height / 2);
    moves_itself(&mut h, 3, shrunk);

    // Assert
    assert_eq!(placed(&h, 3), [slot], "{:?}", h.effects);
    assert_eq!(h.rect_of(3), slot);
}

#[test]
fn a_browser_that_moves_itself_four_times_as_it_starts_ends_in_its_slot() {
    // Arrange -- window 3, just opened and focused, was placed in its slot.
    let (mut h, [_, _, slot]) = three();
    let offset = Rect::new(slot.x + 22, slot.y + 22, slot.width, slot.height);

    // Act -- as Zen does on a cold start: it moves itself 22 px off its
    // slot twice, then to the place it saved, then shrinks itself where
    // its slot starts, and is put back each time (#310).
    for rect in [
        offset,
        offset,
        saved_place(slot),
        Rect::new(slot.x, slot.y, slot.width - 86, slot.height / 2),
    ] {
        moves_itself(&mut h, 3, rect);
    }

    // Assert
    assert_eq!(placed(&h, 3), [slot], "{:?}", h.effects);
    assert_eq!(h.rect_of(3), slot);
}
