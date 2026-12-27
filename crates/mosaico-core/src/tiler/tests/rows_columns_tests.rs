//! The rows and the columns on the desktop: the layout cycle, the tiles,
//! moving focus and windows along them, resizing by the mouse and by the
//! keys, the minimum sizes, and monocle.

use crate::id::wid;
use crate::tiler::tests::{FakeWindow, Harness};
use crate::{Action, Direction, LayoutKind, MinSize, Rect, WindowEvent};

use super::support::{held, resize_to, resizing};

fn bottom(rect: &Rect) -> i32 {
    rect.y + rect.height
}

fn right(rect: &Rect) -> i32 {
    rect.x + rect.width
}

/// Windows `1..=count` tiled on one monitor with `kind`, the splits moved
/// by the edges of the windows the user resizes.
fn laid_out(kind: LayoutKind, count: u64) -> Harness {
    let windows: Vec<(u64, usize)> = (1..=count).map(|id| (id, 0)).collect();
    let mut h = Harness::with_settings(resizing(), 1, &windows);
    cycle_to(&mut h, kind);
    h
}

fn cycle_to(h: &mut Harness, kind: LayoutKind) {
    for _ in 0..5 {
        if layout_of(h) == kind {
            return;
        }
        h.action(Action::CycleLayout);
    }
    assert_eq!(layout_of(h), kind, "the cycle reaches the layout");
}

fn layout_of(h: &Harness) -> LayoutKind {
    h.tiler.monitors()[0].active().layout_kind()
}

#[test]
fn the_layout_key_goes_through_columns_and_rows_and_the_previous_key_back() {
    // Arrange
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);

    // Act
    let mut forward = vec![layout_of(&h)];
    for _ in 0..5 {
        h.action(Action::CycleLayout);
        forward.push(layout_of(&h));
    }
    let mut back = vec![layout_of(&h)];
    for _ in 0..5 {
        h.action(Action::CycleLayoutPrev);
        back.push(layout_of(&h));
    }

    // Assert
    let order = [
        LayoutKind::Bsp,
        LayoutKind::VerticalStack,
        LayoutKind::ThreeColumn,
        LayoutKind::Columns,
        LayoutKind::Rows,
        LayoutKind::Bsp,
    ];
    assert_eq!(forward, order);
    let mut reversed = order;
    reversed.reverse();
    assert_eq!(back, reversed);
}

#[test]
fn rows_stack_the_windows_and_columns_line_them_up() {
    // Arrange / Act
    let rows = laid_out(LayoutKind::Rows, 3);
    let columns = laid_out(LayoutKind::Columns, 3);

    // Assert
    let tall = |h: &Harness, id| h.rect_of(id);
    for id in 1..=3 {
        assert_eq!((tall(&rows, id).x, tall(&rows, id).width), (8, 1904));
        assert_eq!((tall(&columns, id).y, tall(&columns, id).height), (8, 1064));
    }
    assert_eq!(rows.rect_of(2).y, bottom(&rows.rect_of(1)) + 8);
    assert_eq!(rows.rect_of(3).y, bottom(&rows.rect_of(2)) + 8);
    assert_eq!(columns.rect_of(2).x, right(&columns.rect_of(1)) + 8);
    assert_eq!(columns.rect_of(3).x, right(&columns.rect_of(2)) + 8);
}

#[test]
fn focus_goes_up_and_down_the_rows_and_not_sideways() {
    // Arrange
    let mut h = laid_out(LayoutKind::Rows, 3);
    h.event(WindowEvent::Focused { window: wid(1) });

    // Act / Assert
    h.action(Action::Focus(Direction::Down));
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
    h.action(Action::Focus(Direction::Down));
    assert_eq!(h.tiler.focused_window(), Some(wid(3)));
    h.action(Action::Focus(Direction::Right));
    assert_eq!(h.tiler.focused_window(), Some(wid(3)));
    h.action(Action::Focus(Direction::Up));
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
}

#[test]
fn focus_goes_left_and_right_along_the_columns_and_not_up_or_down() {
    // Arrange
    let mut h = laid_out(LayoutKind::Columns, 3);
    h.event(WindowEvent::Focused { window: wid(1) });

    // Act / Assert
    h.action(Action::Focus(Direction::Right));
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
    h.action(Action::Focus(Direction::Down));
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
    h.action(Action::Focus(Direction::Right));
    h.action(Action::Focus(Direction::Left));
    assert_eq!(h.tiler.focused_window(), Some(wid(2)));
}

#[test]
fn a_window_moves_down_the_rows_and_along_the_columns() {
    // Arrange
    let mut rows = laid_out(LayoutKind::Rows, 3);
    let mut columns = laid_out(LayoutKind::Columns, 3);
    rows.event(WindowEvent::Focused { window: wid(1) });
    columns.event(WindowEvent::Focused { window: wid(1) });
    let (top, left) = (rows.rect_of(1), columns.rect_of(1));

    // Act
    rows.action(Action::Move(Direction::Down));
    columns.action(Action::Move(Direction::Right));

    // Assert
    assert_eq!(rows.active(0), vec![2, 1, 3]);
    assert_eq!(rows.rect_of(2), top);
    assert_eq!(columns.active(0), vec![2, 1, 3]);
    assert_eq!(columns.rect_of(2), left);
}

#[test]
fn the_edge_between_two_rows_is_dragged_and_remembered() {
    // Arrange
    let mut h = laid_out(LayoutKind::Rows, 3);
    let (first, last) = (h.rect_of(1), h.rect_of(3));

    // Act -- the bottom edge of the first, 100 pixels down; then another
    // layout, and back.
    let taller = Rect {
        height: first.height + 100,
        ..first
    };
    resize_to(&mut h, 1, held(false, false, false, true), taller);
    let resized = [h.rect_of(1), h.rect_of(2), h.rect_of(3)];
    cycle_to(&mut h, LayoutKind::Bsp);
    cycle_to(&mut h, LayoutKind::Rows);

    // Assert
    assert_eq!(resized[0], taller);
    assert_eq!(resized[1].y, bottom(&taller) + 8);
    assert_eq!(resized[2], last);
    assert_eq!([h.rect_of(1), h.rect_of(2), h.rect_of(3)], resized);
}

#[test]
fn the_edge_between_two_columns_is_dragged_and_remembered() {
    // Arrange
    let mut h = laid_out(LayoutKind::Columns, 3);
    let (first, last) = (h.rect_of(1), h.rect_of(3));

    // Act -- the right edge of the first, 100 pixels right; then another
    // layout, and back.
    let wider = Rect {
        width: first.width + 100,
        ..first
    };
    resize_to(&mut h, 1, held(false, false, true, false), wider);
    let resized = [h.rect_of(1), h.rect_of(2), h.rect_of(3)];
    cycle_to(&mut h, LayoutKind::Bsp);
    cycle_to(&mut h, LayoutKind::Columns);

    // Assert
    assert_eq!(resized[0], wider);
    assert_eq!(resized[1].x, right(&wider) + 8);
    assert_eq!(resized[2], last);
    assert_eq!([h.rect_of(1), h.rect_of(2), h.rect_of(3)], resized);
}

#[test]
fn the_resize_keys_grow_a_row_by_its_height_and_a_column_by_its_width() {
    // Arrange
    let mut rows = laid_out(LayoutKind::Rows, 2);
    let mut columns = laid_out(LayoutKind::Columns, 2);
    rows.event(WindowEvent::Focused { window: wid(1) });
    columns.event(WindowEvent::Focused { window: wid(1) });
    let (row, column) = (rows.rect_of(1), columns.rect_of(1));

    // Act
    rows.action(Action::GrowHeight);
    columns.action(Action::GrowWidth);

    // Assert
    assert!(rows.rect_of(1).height > row.height);
    assert_eq!(rows.rect_of(1).width, row.width);
    assert!(columns.rect_of(1).width > column.width);
    assert_eq!(columns.rect_of(1).height, column.height);
}

#[test]
fn a_window_with_a_minimum_gets_it_in_both_layouts() {
    for (kind, min) in [
        (LayoutKind::Rows, MinSize::new(0, 700)),
        (LayoutKind::Columns, MinSize::new(1400, 0)),
    ] {
        // Arrange
        let mut h = laid_out(kind, 2);

        // Act
        let mut window = FakeWindow::app(0);
        window.min_size = Some(min);
        h.desktop.windows.insert(wid(3), window);
        h.desktop.raise(wid(3));
        h.event(WindowEvent::Created { window: wid(3) });

        // Assert
        let slot = h.rect_of(3);
        assert!(
            slot.height >= min.height && slot.width >= min.width,
            "{kind:?}"
        );
        assert_eq!(h.active(0), vec![1, 2, 3]);
    }
}

#[test]
fn monocle_fills_the_area_and_gives_the_rows_and_the_columns_back() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        // Arrange
        let mut h = laid_out(kind, 3);
        let before = [h.rect_of(1), h.rect_of(2), h.rect_of(3)];
        h.event(WindowEvent::Focused { window: wid(2) });

        // Act
        h.action(Action::ToggleMonocle);
        let single = h.rect_of(2);
        h.action(Action::ToggleMonocle);

        // Assert
        assert_eq!(single, Rect::new(8, 8, 1904, 1064), "{kind:?}");
        assert_eq!([h.rect_of(1), h.rect_of(2), h.rect_of(3)], before);
    }
}
