//! The rows and the columns: every window the full width, or the full
//! height, of the work area, one after the other, with the gaps and the
//! minimum sizes the other layouts have, and their place in the cycle.

use crate::{LayoutKind, MinSize, Rect};

use super::Side;
use super::split_support::{GAP, LANDSCAPE, PORTRAIT, lay_out, lay_out_with, unmoved};

/// Where the windows of `kind` start and how long they are, along the
/// axis they line up on.
fn along(kind: LayoutKind, rect: &Rect) -> (i32, i32) {
    match kind {
        LayoutKind::Rows => (rect.y, rect.height),
        _ => (rect.x, rect.width),
    }
}

#[test]
fn a_single_window_fills_the_padded_area_in_both_layouts() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        for area in [LANDSCAPE, PORTRAIT] {
            for gap in [0, 8] {
                // Act
                let slots = lay_out(kind, 1, gap, &area);

                // Assert
                let padded = Rect::new(gap, gap, area.width - 2 * gap, area.height - 2 * gap);
                assert_eq!(slots, [padded], "{kind:?} {area:?} gap {gap}");
            }
        }
    }
}

#[test]
fn rows_stack_the_windows_top_to_bottom_at_the_full_width() {
    // Arrange / Act -- no gap, for round numbers.
    let landscape = lay_out(LayoutKind::Rows, 3, 0, &LANDSCAPE);
    let portrait = lay_out(LayoutKind::Rows, 3, 0, &PORTRAIT);

    // Assert
    let tall = [(0, 0, 1920, 360), (0, 360, 1920, 360), (0, 720, 1920, 360)];
    let narrow = [(0, 0, 1080, 640), (0, 640, 1080, 640), (0, 1280, 1080, 640)];
    let rects = |of: [(i32, i32, i32, i32); 3]| of.map(|(x, y, w, h)| Rect::new(x, y, w, h));
    assert_eq!(landscape, rects(tall));
    assert_eq!(portrait, rects(narrow));
}

#[test]
fn columns_put_the_windows_left_to_right_at_the_full_height() {
    // Arrange / Act
    let landscape = lay_out(LayoutKind::Columns, 3, 0, &LANDSCAPE);
    let portrait = lay_out(LayoutKind::Columns, 3, 0, &PORTRAIT);

    // Assert
    let wide = [(0, 0, 640, 1080), (640, 0, 640, 1080), (1280, 0, 640, 1080)];
    let thin = [(0, 0, 360, 1920), (360, 0, 360, 1920), (720, 0, 360, 1920)];
    let rects = |of: [(i32, i32, i32, i32); 3]| of.map(|(x, y, w, h)| Rect::new(x, y, w, h));
    assert_eq!(landscape, rects(wide));
    assert_eq!(portrait, rects(thin));
}

#[test]
fn two_windows_share_the_area_equally() {
    // Arrange / Act
    let rows = lay_out(LayoutKind::Rows, 2, 0, &LANDSCAPE);
    let columns = lay_out(LayoutKind::Columns, 2, 0, &LANDSCAPE);

    // Assert
    let halves = [Rect::new(0, 0, 1920, 540), Rect::new(0, 540, 1920, 540)];
    assert_eq!(rows, halves);
    let sides = [Rect::new(0, 0, 960, 1080), Rect::new(960, 0, 960, 1080)];
    assert_eq!(columns, sides);
}

#[test]
fn the_gap_between_windows_matches_the_padding_around_them() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        for area in [LANDSCAPE, PORTRAIT] {
            for count in 2..=9 {
                // Act
                let slots = lay_out(kind, count, GAP, &area);

                // Assert
                let case = format!("{kind:?} {count} in {area:?}");
                let (first, last) = (along(kind, &slots[0]), along(kind, &slots[count - 1]));
                let length = if kind == LayoutKind::Rows {
                    area.height
                } else {
                    area.width
                };
                assert_eq!(first.0, GAP, "{case}");
                assert_eq!(last.0 + last.1, length - GAP, "{case}");
                for pair in slots.windows(2) {
                    let (a, b) = (along(kind, &pair[0]), along(kind, &pair[1]));
                    assert_eq!(b.0 - (a.0 + a.1), GAP, "{case}");
                }
                for slot in &slots {
                    let (start, size, whole) = match kind {
                        LayoutKind::Rows => (slot.x, slot.width, area.width),
                        _ => (slot.y, slot.height, area.height),
                    };
                    assert_eq!((start, start + size), (GAP, whole - GAP), "{case}");
                }
            }
        }
    }
}

#[test]
fn many_windows_share_the_length_to_within_a_pixel_each() {
    for (kind, total) in [(LayoutKind::Rows, 1080), (LayoutKind::Columns, 1920)] {
        // Act
        let slots = lay_out(kind, 7, 0, &LANDSCAPE);

        // Assert
        let sizes: Vec<i32> = slots.iter().map(|s| along(kind, s).1).collect();
        let spread = sizes.iter().max().unwrap_or(&0) - sizes.iter().min().unwrap_or(&0);
        // The last takes what rounding leaves, which is under a pixel each.
        assert!(spread < 7, "{sizes:?}");
        assert_eq!(sizes.iter().sum::<i32>(), total);
    }
}

#[test]
fn a_window_gets_its_minimum_along_the_layout_from_the_others() {
    // Arrange -- the first of three rows wants 700 high, and the last of
    // three columns 1200 wide.
    let none = MinSize::default();
    let rows_min = [MinSize::new(0, 700), none, none];
    let cols_min = [none, none, MinSize::new(1200, 0)];

    // Act
    let rows = lay_out_with(
        LayoutKind::Rows,
        &unmoved(3),
        (3, GAP),
        &LANDSCAPE,
        &rows_min,
    );
    let cols = lay_out_with(
        LayoutKind::Columns,
        &unmoved(3),
        (3, GAP),
        &LANDSCAPE,
        &cols_min,
    );

    // Assert -- it gets it, and the line keeps its ends.
    assert_eq!(rows[0].height, 700);
    assert_eq!(rows[0].y, GAP);
    assert_eq!(rows[2].y + rows[2].height, 1080 - GAP);
    assert_eq!(cols[2].width, 1200);
    assert_eq!(cols[2].x + cols[2].width, 1920 - GAP);
    assert_eq!(cols[0].x, GAP);
}

#[test]
fn minimums_the_area_cannot_hold_leave_the_layout_as_it_would_be() {
    for (kind, min) in [
        (LayoutKind::Rows, MinSize::new(0, 700)),
        (LayoutKind::Columns, MinSize::new(1000, 0)),
    ] {
        // Arrange -- three windows that each want more than a third.
        let mins = [min; 3];

        // Act
        let fitted = lay_out_with(kind, &unmoved(3), (3, GAP), &LANDSCAPE, &mins);

        // Assert
        assert_eq!(fitted, lay_out(kind, 3, GAP, &LANDSCAPE), "{kind:?}");
    }
}

#[test]
fn the_cycle_goes_through_the_two_layouts_and_back_in_both_directions() {
    // Arrange
    let order = [
        LayoutKind::Bsp,
        LayoutKind::VerticalStack,
        LayoutKind::ThreeColumn,
        LayoutKind::Columns,
        LayoutKind::Rows,
    ];

    // Act / Assert
    for (at, kind) in order.into_iter().enumerate() {
        assert_eq!(kind.next(), order[(at + 1) % order.len()], "{kind:?}");
        let before = order[(at + order.len() - 1) % order.len()];
        assert_eq!(kind.prev(), before, "{kind:?}");
        assert_eq!(kind.next().prev(), kind);
    }
}

#[test]
fn the_bar_names_the_two_layouts() {
    assert_eq!(LayoutKind::Rows.name(), "Rows");
    assert_eq!(LayoutKind::Columns.name(), "Cols");
}

#[test]
fn a_window_goes_against_a_side_by_its_end_of_the_line() {
    for kind in [LayoutKind::Rows, LayoutKind::Columns] {
        assert_eq!(kind.index_at_side(4, Side::Left), 0);
        assert_eq!(kind.index_at_side(4, Side::Right), 4);
    }
}
