//! Which split an edge of a tile borders.
//!
//! Split `k` divides windows `k..` into window `k` and the rest, side by
//! side for even `k` in BSP and one above the other for odd `k`. There,
//! window `k` borders split `k` with its far edge, its right one for even
//! `k` and its bottom one for odd `k`, unless it is the last window, and
//! splits `k - 1` and `k - 2`, which it lies beyond, with its near edges.
//! In the vertical stack, the master's right edge and the left edge of each
//! window of the stack border split 0, and two windows in the three columns
//! split the same way. With three or more there, the master's two edges and
//! the inner edge of each window of a side column border split 0, and the
//! master stays centered, so both its edges follow either one. Down a stack
//! or a side column, a window borders the split above it with its top edge,
//! unless it is the first there, and its own with its bottom edge, unless it
//! is the last. In the rows and the columns every window
//! is in one such line: the rows use their top and bottom edges, the columns
//! their left and right ones. Every other edge, an outer edge of the area, borders none.
//!
//! Each layout says which split an edge borders (`border` of
//! [`Layout`](super::Layout)); this module keeps the vocabulary and the
//! guard they share.

use crate::LayoutKind;

/// An edge of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The left edge.
    Left,
    /// The top edge.
    Top,
    /// The right edge.
    Right,
    /// The bottom edge.
    Bottom,
}

/// How a window borders a split, which says what an edge of it dropped
/// somewhere makes of the split.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Border {
    /// With its far edge: it is the split's first window.
    First,
    /// With a near edge: it lies in the rest, beyond the split.
    Rest,
    /// Down a stack or a column, with its bottom edge: it is the split's
    /// first window, above the split.
    Above,
    /// Down a stack or a column, with its top edge: it is the window below
    /// the split's first, a whole gap below it.
    Below,
    /// The centered master of the three columns, with its left edge.
    MasterLeft,
    /// The centered master of the three columns, with its right edge.
    MasterRight,
    /// A window of the left column, with its right edge.
    LeftColumn,
    /// A window of the right column, with its left edge.
    RightColumn,
}

/// The split the `side` edge of window `index` of `count` borders in
/// `kind`, and how, if it borders one.
pub(super) fn border(
    kind: LayoutKind,
    count: usize,
    index: usize,
    side: Side,
) -> Option<(usize, Border)> {
    if index >= count || count < 2 {
        return None;
    }
    kind.shape().border(count, index, side)
}

#[cfg(test)]
#[path = "split_edges_tests.rs"]
mod tests;
