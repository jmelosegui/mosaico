//! Resizing the rows and the columns: the edge between two windows trades
//! length between them alone, from the mouse and from the keys, and each
//! layout remembers what it was given.

use crate::LayoutKind;

use super::split_edges::{Border, Side, border};
use super::split_support::{GAP, LANDSCAPE, dragged, held, lay_out, lay_out_with, unmoved};
use super::{Axis, Tiles, resized_splits, stepped_splits};

#[test]
fn the_edge_between_two_rows_is_a_split_of_the_column() {
    // Arrange
    let kind = LayoutKind::Rows;

    // Act / Assert
    assert_eq!(border(kind, 3, 0, Side::Bottom), Some((0, Border::Above)));
    assert_eq!(border(kind, 3, 1, Side::Top), Some((0, Border::Below)));
    assert_eq!(border(kind, 3, 1, Side::Bottom), Some((1, Border::Above)));
    assert_eq!(border(kind, 3, 2, Side::Top), Some((1, Border::Below)));
    assert_eq!(border(kind, 3, 0, Side::Top), None);
    assert_eq!(border(kind, 3, 2, Side::Bottom), None);
    for index in 0..3 {
        assert_eq!(border(kind, 3, index, Side::Left), None);
        assert_eq!(border(kind, 3, index, Side::Right), None);
    }
}

#[test]
fn the_edge_between_two_columns_is_a_split_of_the_row() {
    // Arrange
    let kind = LayoutKind::Columns;

    // Act / Assert
    assert_eq!(border(kind, 3, 0, Side::Right), Some((0, Border::Above)));
    assert_eq!(border(kind, 3, 1, Side::Left), Some((0, Border::Below)));
    assert_eq!(border(kind, 3, 1, Side::Right), Some((1, Border::Above)));
    assert_eq!(border(kind, 3, 2, Side::Left), Some((1, Border::Below)));
    assert_eq!(border(kind, 3, 0, Side::Left), None);
    assert_eq!(border(kind, 3, 2, Side::Right), None);
    for index in 0..3 {
        assert_eq!(border(kind, 3, index, Side::Top), None);
        assert_eq!(border(kind, 3, index, Side::Bottom), None);
    }
}

#[test]
fn dragging_the_edge_between_two_rows_trades_height_between_them_alone() {
    // Arrange
    let kind = LayoutKind::Rows;
    let before = lay_out(kind, 3, GAP, &LANDSCAPE);
    let ratios = unmoved(3);
    let tiles = Tiles::new(kind, GAP, &before, &ratios);
    let drop = dragged(before[0], Side::Bottom, 100);

    // Act
    let moved = resized_splits(tiles, 0, held(Side::Bottom), before[0], drop);

    // Assert
    let ratios = moved.unwrap_or_default();
    let after = lay_out_with(kind, &ratios, (3, GAP), &LANDSCAPE, &[]);
    assert_eq!(after[0], drop);
    assert_eq!(after[1].y, drop.y + drop.height + GAP);
    assert_eq!(after[1].y + after[1].height, before[1].y + before[1].height);
    assert_eq!(after[2], before[2]);
}

#[test]
fn dragging_the_edge_between_two_columns_trades_width_between_them_alone() {
    // Arrange
    let kind = LayoutKind::Columns;
    let before = lay_out(kind, 3, GAP, &LANDSCAPE);
    let ratios = unmoved(3);
    let tiles = Tiles::new(kind, GAP, &before, &ratios);
    let drop = dragged(before[1], Side::Left, -90);

    // Act -- the left edge of the middle one.
    let moved = resized_splits(tiles, 1, held(Side::Left), before[1], drop);

    // Assert
    let ratios = moved.unwrap_or_default();
    let after = lay_out_with(kind, &ratios, (3, GAP), &LANDSCAPE, &[]);
    assert_eq!(after[1], drop);
    assert_eq!(after[0].x, before[0].x);
    assert_eq!(after[0].x + after[0].width + GAP, drop.x);
    assert_eq!(after[2], before[2]);
}

#[test]
fn an_outer_edge_and_an_edge_across_the_layout_move_nothing() {
    for (kind, outer, across) in [
        (LayoutKind::Rows, Side::Top, Side::Right),
        (LayoutKind::Columns, Side::Left, Side::Bottom),
    ] {
        // Arrange
        let before = lay_out(kind, 3, GAP, &LANDSCAPE);
        let ratios = unmoved(3);
        let tiles = Tiles::new(kind, GAP, &before, &ratios);
        let drag = |side: Side, by: i32| {
            let rect = dragged(before[0], side, by);
            resized_splits(tiles, 0, held(side), before[0], rect)
        };

        // Act / Assert
        assert!(drag(outer, 80).is_none(), "{kind:?} {outer:?}");
        assert!(drag(across, -80).is_none(), "{kind:?} {across:?}");
    }
}

#[test]
fn the_resize_keys_move_the_edge_along_the_layout_and_not_across_it() {
    // Arrange
    let rows = lay_out(LayoutKind::Rows, 3, GAP, &LANDSCAPE);
    let columns = lay_out(LayoutKind::Columns, 3, GAP, &LANDSCAPE);
    let ratios = unmoved(3);
    let row_tiles = Tiles::new(LayoutKind::Rows, GAP, &rows, &ratios);
    let column_tiles = Tiles::new(LayoutKind::Columns, GAP, &columns, &ratios);

    // Act
    let taller = stepped_splits(row_tiles, 0, Axis::Height, true, 54);
    let wider_row = stepped_splits(row_tiles, 0, Axis::Width, true, 54);
    let wider = stepped_splits(column_tiles, 0, Axis::Width, true, 54);
    let taller_column = stepped_splits(column_tiles, 0, Axis::Height, true, 54);

    // Assert
    let taller = taller.unwrap_or_default();
    let grown = lay_out_with(LayoutKind::Rows, &taller, (3, GAP), &LANDSCAPE, &[]);
    assert_eq!(grown[0].height, rows[0].height + 54);
    let wider = wider.unwrap_or_default();
    let widened = lay_out_with(LayoutKind::Columns, &wider, (3, GAP), &LANDSCAPE, &[]);
    assert_eq!(widened[0].width, columns[0].width + 54);
    assert!(wider_row.is_none());
    assert!(taller_column.is_none());
}

#[test]
fn each_layout_remembers_its_own_sizes() {
    // Arrange
    let mut ratios = unmoved(3);

    // Act
    ratios.set_heights(LayoutKind::Rows, 0, &[0.5, 0.25, 0.25]);
    ratios.set_heights(LayoutKind::Columns, 0, &[0.2, 0.2, 0.6]);

    // Assert -- one does not change the other, or the stack.
    let heights = |kind, window| ratios.heights(kind, window);
    assert_eq!(heights(LayoutKind::Rows, 2), Some(vec![0.5, 0.25, 0.25]));
    assert_eq!(heights(LayoutKind::Columns, 1), Some(vec![0.2, 0.2, 0.6]));
    assert_eq!(heights(LayoutKind::VerticalStack, 1), None);
    let at = |kind| lay_out_with(kind, &ratios, (3, 0), &LANDSCAPE, &[]);
    assert_eq!(at(LayoutKind::Rows)[0].height, 540);
    assert_eq!(at(LayoutKind::Columns)[2].width, 1152);
    assert_eq!(
        at(LayoutKind::VerticalStack),
        lay_out(LayoutKind::VerticalStack, 3, 0, &LANDSCAPE)
    );
}

#[test]
fn a_window_that_joins_or_leaves_keeps_the_others_in_proportion() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        // Arrange
        let mut ratios = unmoved(3);
        ratios.set_heights(kind, 0, &[0.5, 0.25, 0.25]);

        // Act
        ratios.insert(3, 3);
        let joined = ratios.heights(kind, 0).unwrap_or_default();
        ratios.remove(1, 4);
        let left = ratios.heights(kind, 0).unwrap_or_default();

        // Assert
        assert_eq!(joined.len(), 4, "{kind:?}");
        assert!((joined.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert_eq!(left.len(), 3, "{kind:?}");
        assert!((left.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert!((left[0] / left[2] - 1.5).abs() < 1e-9, "{kind:?}: {left:?}");
    }
}

#[test]
fn a_window_that_comes_back_gets_its_share_back() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        // Arrange
        let mut ratios = unmoved(3);
        ratios.set_heights(kind, 0, &[0.5, 0.3, 0.2]);
        let own = ratios.owned_by(1);

        // Act
        ratios.remove(1, 3);
        ratios.insert(1, 2);
        ratios.give(&[(1, 1, own)], 3);

        // Assert
        let shares = ratios.heights(kind, 0).unwrap_or_default();
        assert_eq!(shares.len(), 3, "{kind:?}");
        assert!((shares[1] - 0.3).abs() < 1e-9, "{kind:?}: {shares:?}");
    }
}

#[test]
fn forgetting_the_splits_shares_the_length_equally_again() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        // Arrange
        let mut ratios = unmoved(3);
        ratios.set_heights(kind, 0, &[0.5, 0.25, 0.25]);

        // Act
        ratios.forget();

        // Assert
        assert_eq!(ratios.heights(kind, 0), None);
    }
}
