mod bsp;
mod columns;
mod heights;
mod layout_trait;
mod line;
mod min_column;
mod min_limits;
mod min_size;
mod ratio_at;
mod resized;
mod rows;
mod split_apply;
mod split_chains;
mod split_changes;
mod split_edges;
mod split_ratios;
mod split_resize;
mod split_step;
mod stack_edge;
mod stack_slots;
mod three_column;
mod tiles;
mod vertical_stack;

use serde::{Deserialize, Serialize};

#[cfg(test)]
use crate::Rect;

pub use bsp::BspLayout;
pub use columns::ColumnsLayout;
pub use layout_trait::Layout;
pub use min_size::MinSize;
pub use resized::{Own, Resized};
pub use rows::RowsLayout;
pub(crate) use split_chains::OwnSplits;
pub(crate) use split_changes::changes;
pub use split_edges::{Border, Side as Edge};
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
    /// Every layout, in the order [`next`](Self::next) cycles through them.
    pub const ALL: [LayoutKind; 5] = [
        Self::Bsp,
        Self::VerticalStack,
        Self::ThreeColumn,
        Self::Columns,
        Self::Rows,
    ];

    /// The layout of this kind that lays out with `gap` pixels between
    /// windows and `ratio` for the share of its first window, for the
    /// layouts that have one: the only place that knows which layout each
    /// kind is.
    pub fn layout(self, gap: i32, ratio: f64) -> Box<dyn Layout> {
        match self {
            Self::Bsp => Box::new(BspLayout { gap, ratio }),
            Self::VerticalStack => Box::new(VerticalStackLayout { gap, ratio }),
            Self::ThreeColumn => Box::new(ThreeColumnLayout { gap, ratio }),
            Self::Rows => Box::new(RowsLayout { gap }),
            Self::Columns => Box::new(ColumnsLayout { gap }),
        }
    }

    /// The layout of this kind for the questions that do not depend on the
    /// gap or the ratio it lays out with (see [`Layout`]).
    pub(crate) fn shape(self) -> Box<dyn Layout> {
        self.layout(0, 0.5)
    }

    /// Where this kind is in [`ALL`](Self::ALL).
    fn position(self) -> usize {
        Self::ALL
            .iter()
            .position(|&kind| kind == self)
            .unwrap_or_default()
    }

    /// Returns the next layout in the cycle.
    pub fn next(self) -> Self {
        Self::ALL[(self.position() + 1) % Self::ALL.len()]
    }

    /// Returns the layout before this one in the cycle, the inverse of
    /// [`next`](Self::next).
    pub fn prev(self) -> Self {
        Self::ALL[(self.position() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// Short display name for the status bar.
    pub fn name(self) -> &'static str {
        self.shape().name()
    }

    /// Where to insert a window among `count` others so this layout puts
    /// it against `side` of the work area, moving as few of the others to
    /// another column as it can.
    pub fn index_at_side(self, count: usize, side: Side) -> usize {
        self.shape().index_at_side(count, side)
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

#[cfg(test)]
mod layout_trait_tests;
