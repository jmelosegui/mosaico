use crate::{Rect, WindowId};

use super::Layout;
use super::min_column::fit_column;
use super::min_limits::{bounds, fit, widest};
use super::min_size::MinSize;
use super::resized::{Own, Resized};
use super::split_edges::{Border, Side as Edge};
use super::stack_slots::column_slots;

/// Master/stack layout with one master pane on the left and remaining
/// windows stacked vertically on the right.
///
/// ```text
/// +-----------+-----------+
/// |           |     2     |
/// |     1     +-----------+
/// | (master)  |     3     |
/// +-----------+-----------+
/// ```
#[derive(Debug, Clone)]
pub struct VerticalStackLayout {
    /// Gap in pixels between windows.
    pub gap: i32,
    /// Ratio of width given to the master pane (0.0–1.0).
    pub ratio: f64,
}

impl Default for VerticalStackLayout {
    fn default() -> Self {
        Self { gap: 8, ratio: 0.5 }
    }
}

impl Layout for VerticalStackLayout {
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)> {
        self.apply_heights(windows, work_area, None)
    }

    fn name(&self) -> &'static str {
        "VStack"
    }

    fn apply_resized(
        &self,
        windows: &[WindowId],
        area: &Rect,
        resized: &Resized,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        let ratio = resized.master(0).unwrap_or(self.ratio);
        let layout = Self {
            gap: self.gap,
            ratio,
        };
        layout.apply_fitted(windows, area, resized.lines[0].ends(), mins)
    }

    fn border(&self, count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
        stack_border(count, index, side)
    }

    /// The master is in no line; every other window is in the stack.
    fn line(&self, index: usize) -> Option<usize> {
        (index >= 1).then_some(0)
    }

    fn line_windows(&self, count: usize, _index: usize) -> Vec<usize> {
        after_master(count)
    }

    fn limits(&self, mins: &[MinSize], _split: usize, len: i32) -> Option<(i32, i32)> {
        master_limits(mins, self.gap, len)
    }

    fn ratio(&self, resized: &Resized, split: usize) -> Option<f64> {
        resized.master(split)
    }

    fn set_ratio(&self, resized: &mut Resized, split: usize, ratio: f64) {
        resized.set_master(split, ratio);
    }

    fn insert(&self, resized: &mut Resized, index: usize, count: usize) {
        if count > 0 {
            resized.lines[0].join(index.saturating_sub(1));
        }
    }

    fn remove(&self, resized: &mut Resized, index: usize, count: usize) {
        if count > 1 {
            resized.lines[0].leave(index.saturating_sub(1));
        }
    }

    fn own(&self, resized: &Resized, index: usize) -> Own {
        let share = index
            .checked_sub(1)
            .and_then(|side| resized.lines[0].share(side));
        Own { ratio: None, share }
    }

    /// A window back keeps its share of the stack unless it is now the
    /// master.
    fn give(&self, resized: &mut Resized, back: &[(usize, usize, Own)], count: usize) {
        let share =
            |&(index, _, own): &(usize, usize, Own)| Some((index.checked_sub(1)?, own.share?));
        let shares: Vec<(usize, f64)> = back.iter().filter_map(share).collect();
        resized.lines[0].restore(&shares, count.saturating_sub(1));
    }
}

/// The windows after the master, top down: the stack.
pub(super) fn after_master(count: usize) -> Vec<usize> {
    (1..count).collect()
}

/// The limits of the master's width, `len` wide with a `gap` between it and
/// the stack, that leaves it `mins[0]` and the stack its widest window.
pub(super) fn master_limits(mins: &[MinSize], gap: i32, len: i32) -> Option<(i32, i32)> {
    let (master, stack) = mins.split_first()?;
    bounds(master.along(true), widest(stack), gap, len)
}

/// The split the `side` edge of window `index` of `count` borders in the
/// vertical stack, or in two windows of the three columns, and how: the
/// master's, or one down the stack, whose first window is window `k` for
/// split `k`.
pub(super) fn stack_border(count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
    match (index, side) {
        (0, Edge::Right) => Some((0, Border::First)),
        (1.., Edge::Left) => Some((0, Border::Rest)),
        (2.., Edge::Top) => Some((index - 1, Border::Below)),
        (1.., Edge::Bottom) if index + 1 < count => Some((index, Border::Above)),
        _ => None,
    }
}

impl VerticalStackLayout {
    /// Lays out `windows` as [`Layout::apply`] does, with the windows of the
    /// stack at the heights `stack` gives them: where each but the last
    /// ends, as a share of the stack without its gaps, or shared equally
    /// without them.
    pub fn apply_heights(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        stack: Option<&[f64]>,
    ) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, work_area, stack, &[])
    }

    /// Lays out `windows` as [`apply_heights`](Self::apply_heights) does,
    /// with the master's edge kept where the master and the stack keep
    /// their minimum sizes, `mins`, one for each window or none at all, and
    /// the windows of the stack tall enough for theirs, the height coming
    /// from those with room. What cannot leave every window its minimum is
    /// left as it would be.
    pub fn apply_fitted(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        stack: Option<&[f64]>,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        if windows.is_empty() {
            return Vec::new();
        }

        let padded = Rect::new(
            work_area.x + self.gap,
            work_area.y + self.gap,
            (work_area.width - self.gap * 2).max(1),
            (work_area.height - self.gap * 2).max(1),
        );

        if windows.len() == 1 {
            return vec![(windows[0], padded)];
        }

        let half = self.gap / 2;
        let mins = if mins.len() == windows.len() {
            mins
        } else {
            &[]
        };
        let limits = master_limits(mins, self.gap, padded.width);
        let master_w = fit((padded.width as f64 * self.ratio) as i32, limits);

        let master = Rect::new(padded.x, padded.y, (master_w - half).max(1), padded.height);

        let stack_x = padded.x + master_w + half;
        let stack_w = (padded.width - master_w - half).max(1);
        // Stack slots are separated by a full `gap` so inner spacing matches
        // the outer padding.
        let area = Rect::new(stack_x, padded.y, stack_w, padded.height);
        let mut slots = column_slots(&area, windows.len() - 1, self.gap, stack);
        fit_column(&mut slots, mins.get(1..).unwrap_or_default(), self.gap);

        let mut results = Vec::with_capacity(windows.len());
        results.push((windows[0], master));
        results.extend(windows[1..].iter().copied().zip(slots));
        results
    }
}
