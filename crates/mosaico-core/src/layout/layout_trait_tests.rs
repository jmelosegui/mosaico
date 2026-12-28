//! The seam every layout is reached through: the kinds that map to a
//! layout, the cycle they make, and the state each keeps to itself.

use crate::id::wids;
use crate::{
    BspLayout, ColumnsLayout, LayoutKind, RowsLayout, ThreeColumnLayout, VerticalStackLayout,
    WindowId,
};

use super::split_support::{AREA, GAP, unmoved};
use super::{Layout, Side, SplitRatios};

/// The window ids `1..=count`.
fn windows(count: usize) -> Vec<WindowId> {
    let ids: Vec<u64> = (1..=count as u64).collect();
    wids(&ids)
}

/// The layout struct of `kind` itself, built with `gap` and `ratio`, as
/// the trait lays it out.
fn built(kind: LayoutKind, gap: i32, ratio: f64) -> Box<dyn Layout> {
    match kind {
        LayoutKind::Bsp => Box::new(BspLayout { gap, ratio }),
        LayoutKind::VerticalStack => Box::new(VerticalStackLayout { gap, ratio }),
        LayoutKind::ThreeColumn => Box::new(ThreeColumnLayout { gap, ratio }),
        LayoutKind::Rows => Box::new(RowsLayout { gap }),
        LayoutKind::Columns => Box::new(ColumnsLayout { gap }),
    }
}

#[test]
fn every_kind_maps_to_a_layout_that_has_its_name() {
    // Arrange -- the names the status bar shows, in the order of the cycle.
    let names = ["BSP", "VStack", "3Col", "Cols", "Rows"];

    for (kind, name) in LayoutKind::ALL.into_iter().zip(names) {
        // Act
        let layout = kind.layout(GAP, 0.5);

        // Assert
        assert_eq!(layout.name(), name, "{kind:?}");
        assert_eq!(kind.name(), name, "{kind:?}");
    }
}

#[test]
fn next_and_prev_walk_the_kinds_in_order_and_wrap() {
    // Arrange
    let all = LayoutKind::ALL;

    for (at, kind) in all.into_iter().enumerate() {
        // Act
        let (next, prev) = (kind.next(), kind.prev());

        // Assert -- one step along, wrapping at the ends, and back again.
        assert_eq!(next, all[(at + 1) % all.len()], "{kind:?}");
        assert_eq!(prev, all[(at + all.len() - 1) % all.len()], "{kind:?}");
        assert_eq!(next.prev(), kind, "{kind:?}");
        assert_eq!(prev.next(), kind, "{kind:?}");
    }
}

#[test]
fn a_full_turn_of_the_cycle_visits_every_kind_once() {
    // Act
    let mut seen = vec![LayoutKind::Bsp];
    let mut kind = LayoutKind::Bsp.next();
    while kind != LayoutKind::Bsp {
        seen.push(kind);
        kind = kind.next();
    }

    // Assert
    assert_eq!(seen, LayoutKind::ALL);
}

#[test]
fn the_trait_lays_out_as_the_split_ratios_and_the_struct_do() {
    for kind in LayoutKind::ALL {
        for count in 0..=6 {
            // Arrange
            let windows = windows(count);
            let layout = kind.layout(GAP, 0.6);

            // Act
            let through_trait = layout.apply(&windows, &AREA);
            let resized = SplitRatios::default().apply(kind, GAP, 0.6, &windows, &AREA);
            let fitted = layout.apply_resized(&windows, &AREA, &Default::default(), &[]);

            // Assert
            let own = built(kind, GAP, 0.6).apply(&windows, &AREA);
            assert_eq!(through_trait, own, "{kind:?} {count}");
            assert_eq!(resized, own, "{kind:?} {count}");
            assert_eq!(fitted, own, "{kind:?} {count}");
        }
    }
}

#[test]
fn a_resize_of_one_kind_leaves_the_state_of_every_other_kind_alone() {
    for moved in LayoutKind::ALL {
        // Arrange -- five windows, nothing moved.
        let mut ratios = unmoved(5);
        let untouched = ratios.clone();

        // Act -- the first split and the heights of the first line.
        ratios.set(moved, 0, 0.7);
        ratios.set_heights(moved, 1, &[0.7, 0.3]);
        ratios.set_heights(moved, 0, &[0.7, 0.3]);

        // Assert
        for other in LayoutKind::ALL.into_iter().filter(|&kind| kind != moved) {
            for at in 0..5 {
                let (was, is) = (untouched.ratio(other, at), ratios.ratio(other, at));
                assert_eq!(is, was, "{moved:?} moved the ratio of {other:?}");
                let (was, is) = (untouched.heights(other, at), ratios.heights(other, at));
                assert_eq!(is, was, "{moved:?} moved the heights of {other:?}");
            }
        }
        assert_ne!(ratios, untouched, "{moved:?} kept nothing");
    }
}

#[test]
fn the_index_at_a_side_is_the_same_through_the_trait_and_the_kind() {
    for kind in LayoutKind::ALL {
        let layout = kind.layout(GAP, 0.5);
        for count in 0..=6 {
            for side in [Side::Left, Side::Right] {
                // Act
                let through_trait = layout.index_at_side(count, side);

                // Assert
                assert_eq!(through_trait, kind.index_at_side(count, side), "{kind:?}");
                assert!(through_trait <= count, "{kind:?} {count} {side:?}");
            }
        }
    }
}

#[test]
fn only_the_columns_lay_their_line_out_sideways() {
    // Act
    let sideways: Vec<bool> = LayoutKind::ALL
        .into_iter()
        .map(|kind| kind.layout(GAP, 0.5).sideways())
        .collect();

    // Assert
    assert_eq!(sideways, [false, false, false, true, false]);
}

#[test]
fn the_layouts_that_resize_a_line_say_which_windows_are_in_it() {
    // Arrange
    let line = |kind: LayoutKind, index| {
        let layout = kind.layout(GAP, 0.5);
        layout
            .line(index)
            .map(|line| (line, layout.line_windows(5, index)))
    };

    // Assert -- the master and a chain are in none, a stack and the rows
    // are in one, and the three columns alternate between two.
    assert_eq!(line(LayoutKind::Bsp, 2), None);
    assert_eq!(line(LayoutKind::VerticalStack, 0), None);
    assert_eq!(
        line(LayoutKind::VerticalStack, 2),
        Some((0, vec![1, 2, 3, 4]))
    );
    assert_eq!(line(LayoutKind::ThreeColumn, 1), Some((0, vec![1, 3])));
    assert_eq!(line(LayoutKind::ThreeColumn, 2), Some((1, vec![2, 4])));
    assert_eq!(line(LayoutKind::Rows, 3), Some((0, vec![0, 1, 2, 3, 4])));
}
