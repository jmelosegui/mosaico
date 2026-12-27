mod bsp;
mod column;
mod heights;
mod min_column;
mod min_limits;
mod min_size;
mod ratio_at;
mod rows;
mod split_apply;
mod split_chains;
mod split_changes;
mod split_edges;
mod split_ratios;
mod split_resize;
mod split_step;
mod stack_edge;
mod three_column;
mod tiles;
mod vertical_stack;

use serde::{Deserialize, Serialize};

use crate::{Rect, WindowId};

pub use bsp::BspLayout;
pub use min_size::MinSize;
pub use rows::{ColumnsLayout, RowsLayout};
pub(crate) use split_chains::OwnSplits;
pub(crate) use split_changes::changes;
pub use split_ratios::{MAX_SPLIT_RATIO, MIN_SPLIT_RATIO, SplitRatios};
pub use split_resize::resized_splits;
pub use split_step::{Axis, stepped_splits};
pub use three_column::ThreeColumnLayout;
pub use tiles::Tiles;
pub use vertical_stack::VerticalStackLayout;

/// Available tiling layout algorithms.
#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutKind {
    /// Binary Space Partitioning — recursive subdivision.
    #[default]
    Bsp,
    /// Master pane on the left, vertical stack on the right.
    VerticalStack,
    /// Master pane in the center, stacks on both sides.
    ThreeColumn,
    /// Windows stacked top to bottom, each the full width of the work area.
    Rows,
    /// Windows side by side, each the full height of the work area.
    Columns,
}

impl LayoutKind {
    /// Returns the next layout in the cycle.
    pub fn next(self) -> Self {
        match self {
            Self::Bsp => Self::VerticalStack,
            Self::VerticalStack => Self::ThreeColumn,
            Self::ThreeColumn => Self::Columns,
            Self::Columns => Self::Rows,
            Self::Rows => Self::Bsp,
        }
    }

    /// Returns the layout before this one in the cycle, the inverse of
    /// [`next`](Self::next).
    pub fn prev(self) -> Self {
        match self {
            Self::Bsp => Self::Rows,
            Self::VerticalStack => Self::Bsp,
            Self::ThreeColumn => Self::VerticalStack,
            Self::Columns => Self::ThreeColumn,
            Self::Rows => Self::Columns,
        }
    }

    /// Short display name for the status bar.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bsp => "BSP",
            Self::VerticalStack => "VStack",
            Self::ThreeColumn => "3Col",
            Self::Rows => "Rows",
            Self::Columns => "Cols",
        }
    }

    /// Where to insert a window among `count` others so this layout puts
    /// it against `side` of the work area, moving as few of the others to
    /// another column as it can.
    pub fn index_at_side(self, count: usize, side: Side) -> usize {
        match (self, side) {
            (Self::ThreeColumn, _) => three_column::index_at_side(count, side),
            (_, Side::Left) => 0,
            (_, Side::Right) => count,
        }
    }
}

/// A vertical edge of the work area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The left edge.
    Left,
    /// The right edge.
    Right,
}

/// A layout algorithm that computes window positions within a work area.
///
/// Given a list of windows and the available space, a layout
/// produces a position and size for each window.
pub trait Layout {
    /// Computes positions for all windows in the given work area.
    ///
    /// Returns a list of (window, rect) pairs in the same order as the
    /// input windows.
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)>;
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "split_test_support.rs"]
mod split_support;

#[cfg(test)]
mod stack_reference;

#[cfg(test)]
#[path = "stack_layout_tests.rs"]
mod stack_layout_tests;

#[cfg(test)]
mod rows_columns_tests;

#[cfg(test)]
mod rows_columns_resize_tests;
