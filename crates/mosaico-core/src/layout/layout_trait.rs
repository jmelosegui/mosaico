//! The contract every tiling layout implements: where it puts windows, and
//! everything else the tiler asks of a layout, so that no code outside a
//! layout's own file needs to know which layouts there are.

use crate::{Rect, WindowId};

use super::resized::{Own, Resized};
use super::split_edges::{Border, Side as Edge};
use super::{MinSize, Side};

/// A layout algorithm that computes window positions within a work area.
///
/// Given a list of windows and the available space, a layout
/// produces a position and size for each window. It also says how the
/// splits and the lines of windows it has are named, found, kept in step
/// with the windows and limited, over the [`Resized`] state the user's
/// resizes are kept in: each layout reads that state its own way. A layout
/// is built with the gap and the ratio it lays out with
/// ([`LayoutKind::layout`](super::LayoutKind::layout)); only
/// [`apply`](Self::apply), [`apply_resized`](Self::apply_resized) and
/// [`limits`](Self::limits) depend on them, and the other methods answer
/// the same whatever they are.
pub trait Layout {
    /// Computes positions for all windows in the given work area.
    ///
    /// Returns a list of (window, rect) pairs in the same order as the
    /// input windows.
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)>;

    /// Short display name for the status bar.
    fn name(&self) -> &'static str;

    /// Lays out `windows` as [`apply`](Self::apply) does, with each split at
    /// the ratio `resized` has for it and each line at the heights it has,
    /// and each window at least as big as its minimum in `mins`, one for
    /// each window, in order, or none at all, where the area has room.
    fn apply_resized(
        &self,
        windows: &[WindowId],
        area: &Rect,
        resized: &Resized,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)>;

    /// The split the `side` edge of window `index` of `count` borders, and
    /// how, for a window in range among two or more: the caller answers
    /// `None` for any other. Split `k` is the one whose first window is
    /// window `k`. `None` for an edge that borders none.
    fn border(&self, count: usize, index: usize, side: Edge) -> Option<(usize, Border)>;

    /// Which of the two lines of [`Resized`] window `index` is in, `None`
    /// for a window in none, as the master of a stack or any window of a
    /// chain.
    fn line(&self, _index: usize) -> Option<usize> {
        Some(0)
    }

    /// The windows, top down, of the line window `index` of `count` is in.
    fn line_windows(&self, count: usize, _index: usize) -> Vec<usize> {
        (0..count).collect()
    }

    /// Whether the windows of a line are side by side, so that a line is
    /// worked out turned a quarter. They are one above the other otherwise.
    fn sideways(&self) -> bool {
        false
    }

    /// The limits of split `split`, whose area is `len` long along the
    /// split's axis, for windows with minimums `mins`, in window order.
    /// `None` where no window asks for one. Depends on the gap.
    fn limits(&self, _mins: &[MinSize], _split: usize, _len: i32) -> Option<(i32, i32)> {
        None
    }

    /// The ratio `resized` has for split `split`, `None` where it follows
    /// the configured ratio and for a split the layout does not have.
    fn ratio(&self, _resized: &Resized, _split: usize) -> Option<f64> {
        None
    }

    /// Gives split `split` the ratio `ratio`, already kept within bounds. A
    /// split the layout does not have is left alone.
    fn set_ratio(&self, _resized: &mut Resized, _split: usize, _ratio: f64) {}

    /// Where to insert a window among `count` others so this layout puts it
    /// against `side` of the work area, moving as few of the others to
    /// another column as it can.
    fn index_at_side(&self, count: usize, side: Side) -> usize {
        match side {
            Side::Left => 0,
            Side::Right => count,
        }
    }

    /// Makes room in `resized` for a window inserted at `index` among
    /// `count` windows: a split that follows the default, and an equal share
    /// of the line it joins, which the others give up in proportion.
    fn insert(&self, resized: &mut Resized, index: usize, _count: usize) {
        resized.lines[0].join(index);
    }

    /// Forgets what `resized` has for the window removed from `index` among
    /// `count` windows: its split, and its share of its line, which goes to
    /// the others in proportion.
    fn remove(&self, resized: &mut Resized, index: usize, count: usize) {
        if count > 1 {
            resized.lines[0].leave(index);
        }
    }

    /// Forgets every ratio and every height in `resized`, so that each split
    /// follows the configured ratio and each line is shared equally again.
    fn forget(&self, resized: &mut Resized) {
        resized.ratios.clear();
        resized.lines = Default::default();
    }

    /// What window `index` owns of `resized`.
    fn own(&self, resized: &Resized, index: usize) -> Own {
        Own {
            ratio: None,
            share: resized.lines[0].share(index),
        }
    }

    /// Gives each window of `back`, at `index` among `count` windows now and
    /// at `was` when it left, what it owned there, where it still has it.
    fn give(&self, resized: &mut Resized, back: &[(usize, usize, Own)], count: usize) {
        let shares: Vec<(usize, f64)> = back
            .iter()
            .filter_map(|&(index, _, own)| Some((index, own.share?)))
            .collect();
        resized.lines[0].restore(&shares, count);
    }
}
