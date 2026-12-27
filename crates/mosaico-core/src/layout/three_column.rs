use crate::{Rect, WindowId};

use super::heights::Heights;
use super::min_column::fit_column;
use super::min_limits::{centered, fit, widest};
use super::min_size::MinSize;
use super::resized::{Own, Resized};
use super::split_edges::{Border, Side as Edge};
use super::stack_slots::column_slots;
use super::vertical_stack::{after_master, master_limits, stack_border};
use super::{Layout, Side};

/// Three-column layout with a master pane in the center and stacks on
/// both sides. Extra windows alternate between the left and right stacks.
///
/// ```text
/// +------+-----------+------+
/// |  2   |           |  3   |
/// +------+     1     +------+
/// |  4   | (master)  |  5   |
/// +------+-----------+------+
/// ```
#[derive(Debug, Clone)]
pub struct ThreeColumnLayout {
    /// Gap in pixels between windows.
    pub gap: i32,
    /// Ratio of width given to the center master pane (0.0–1.0).
    pub ratio: f64,
}

impl Default for ThreeColumnLayout {
    fn default() -> Self {
        Self { gap: 8, ratio: 0.5 }
    }
}

impl Layout for ThreeColumnLayout {
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)> {
        self.apply_heights(windows, work_area, [None, None])
    }

    fn name(&self) -> &'static str {
        "3Col"
    }

    fn apply_resized(
        &self,
        windows: &[WindowId],
        area: &Rect,
        resized: &Resized,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        let ratio = resized.master(0).unwrap_or(self.ratio);
        let columns = resized.lines.each_ref().map(Heights::ends);
        let layout = Self {
            gap: self.gap,
            ratio,
        };
        layout.apply_fitted(windows, area, columns, mins)
    }

    fn border(&self, count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
        if count > 2 {
            columns_border(count, index, side)
        } else {
            stack_border(count, index, side)
        }
    }

    /// The master is in no line; the windows after it alternate between the
    /// left column, line 0, and the right one, line 1.
    fn line(&self, index: usize) -> Option<usize> {
        index.checked_sub(1).map(|side| side % 2)
    }

    fn line_windows(&self, count: usize, index: usize) -> Vec<usize> {
        if count > 2 {
            (2 - index % 2..count).step_by(2).collect()
        } else {
            after_master(count)
        }
    }

    fn limits(&self, mins: &[MinSize], _split: usize, len: i32) -> Option<(i32, i32)> {
        if mins.len() > 2 {
            let (master, sides) = mins.split_first()?;
            centered(master.along(true), widest(sides), self.gap, len)
        } else {
            master_limits(mins, self.gap, len)
        }
    }

    fn ratio(&self, resized: &Resized, split: usize) -> Option<f64> {
        resized.master(split)
    }

    fn set_ratio(&self, resized: &mut Resized, split: usize, ratio: f64) {
        resized.set_master(split, ratio);
    }

    /// One window alone fills the work area, and of two the master is on
    /// the left. From three on, the windows after the master alternate
    /// between the left column, at odd indices, and the right one, at even
    /// ones, so the window goes at the end when that is its column, or else
    /// just before the last window, which alone moves to the other column.
    fn index_at_side(&self, count: usize, side: Side) -> usize {
        match (count, side) {
            (0, _) | (1, Side::Left) => 0,
            (1, Side::Right) => 1,
            _ => {
                let end_is_left = count % 2 == 1;
                if end_is_left == (side == Side::Left) {
                    count
                } else {
                    count - 1
                }
            }
        }
    }

    fn insert(&self, resized: &mut Resized, index: usize, count: usize) {
        match index.checked_sub(1) {
            Some(side) if side + 1 >= count => resized.lines[side % 2].join(side / 2),
            None if count < 2 => {}
            _ => resized.lines = Default::default(),
        }
    }

    fn remove(&self, resized: &mut Resized, index: usize, count: usize) {
        match index.checked_sub(1) {
            Some(side) if side + 2 >= count => resized.lines[side % 2].leave(side / 2),
            _ => resized.lines = Default::default(),
        }
    }

    fn own(&self, resized: &Resized, index: usize) -> Own {
        let share = index
            .checked_sub(1)
            .and_then(|side| resized.lines[side % 2].share(side / 2));
        Own { ratio: None, share }
    }

    /// A window back in the other side column moved the side windows after
    /// it there, as a close at home does, and sends both columns back to
    /// equal heights.
    fn give(&self, resized: &mut Resized, back: &[(usize, usize, Own)], count: usize) {
        let side = |window: usize| window.checked_sub(1).map(|at| at % 2);
        if back.iter().any(|&(index, was, _)| side(index) != side(was)) {
            resized.lines = Default::default();
            return;
        }
        for (column, chain) in resized.lines.iter_mut().enumerate() {
            let mine = |&(index, _, own): &(usize, usize, Own)| {
                let at = index.checked_sub(1).filter(|at| at % 2 == column)?;
                Some((at / 2, own.share?))
            };
            let shares: Vec<(usize, f64)> = back.iter().filter_map(mine).collect();
            let windows = count.saturating_sub(1 + column).div_ceil(2);
            chain.restore(&shares, windows);
        }
    }
}

/// The split the `side` edge of window `index` of three or more in three
/// columns borders, and how: the master's split 0, or one down the column
/// the window is in, whose first window is window `k` for split `k`. The
/// windows after the master alternate between the left column and the
/// right one, so the window above another in its column is two before it.
fn columns_border(count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
    let left_column = !index.is_multiple_of(2);
    let border = match (index, side) {
        (0, Edge::Left) => (0, Border::MasterLeft),
        (0, Edge::Right) => (0, Border::MasterRight),
        (_, Edge::Right) if left_column => (0, Border::LeftColumn),
        (1.., Edge::Left) if !left_column => (0, Border::RightColumn),
        (3.., Edge::Top) => (index - 2, Border::Below),
        (1.., Edge::Bottom) if index + 2 < count => (index, Border::Above),
        _ => return None,
    };
    Some(border)
}

impl ThreeColumnLayout {
    /// Lays out `windows` as [`Layout::apply`] does, with the windows of the
    /// left column and of the right one at the heights `columns` gives
    /// them: where each but the last ends, as a share of the column without
    /// its gaps, or shared equally without them. The windows after the
    /// master alternate between the left column and the right one.
    pub fn apply_heights(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        columns: [Option<&[f64]>; 2],
    ) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, work_area, columns, &[])
    }

    /// Lays out `windows` as [`apply_heights`](Self::apply_heights) does,
    /// with the master's width kept where the master and the columns beside
    /// it keep their minimum sizes, `mins`, one for each window or none at
    /// all, and the windows of each column tall enough for theirs, the
    /// height coming from those with room. What cannot leave every window
    /// its minimum is left as it would be.
    pub fn apply_fitted(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        columns: [Option<&[f64]>; 2],
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        let [left_heights, right_heights] = columns;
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
        let limits = self.limits(mins, 0, padded.width);
        let master_w = fit((padded.width as f64 * self.ratio) as i32, limits);

        // 2 windows: master left, second right.
        if windows.len() == 2 {
            let master = Rect::new(padded.x, padded.y, (master_w - half).max(1), padded.height);
            let right = Rect::new(
                padded.x + master_w + half,
                padded.y,
                (padded.width - master_w - half).max(1),
                padded.height,
            );
            return vec![(windows[0], master), (windows[1], right)];
        }

        // 3+ windows: master in center, extras alternate left/right.
        // Reserve a full `gap` on each side of the master (2 × gap total).
        let side_w = (padded.width - master_w - self.gap * 2) / 2;
        let left_x = padded.x;
        let master_x = padded.x + side_w + self.gap;
        let right_x = master_x + master_w + self.gap;
        let right_w = (padded.x + padded.width - right_x).max(1);

        let mut results = Vec::with_capacity(windows.len());

        results.push((
            windows[0],
            Rect::new(master_x, padded.y, master_w, padded.height),
        ));

        let sides = &windows[1..];
        let left: Vec<WindowId> = sides.iter().copied().step_by(2).collect();
        let right: Vec<WindowId> = sides.iter().copied().skip(1).step_by(2).collect();

        // Each column's slots are separated by a full `gap`, so the inner
        // spacing matches the outer padding.
        let left_area = Rect::new(left_x, padded.y, side_w.max(1), padded.height);
        let mut left_slots = column_slots(&left_area, left.len(), self.gap, left_heights);
        fit_column(&mut left_slots, &column_mins(mins, 0), self.gap);
        results.extend(left.into_iter().zip(left_slots));

        let right_area = Rect::new(right_x, padded.y, right_w, padded.height);
        let mut right_slots = column_slots(&right_area, right.len(), self.gap, right_heights);
        fit_column(&mut right_slots, &column_mins(mins, 1), self.gap);
        results.extend(right.into_iter().zip(right_slots));

        results
    }
}

/// The minimums of the windows of the left column, or of the right one,
/// top down: the windows after the master alternate between them. Empty
/// when the layout has no minimums.
fn column_mins(mins: &[MinSize], column: usize) -> Vec<MinSize> {
    let sides = mins.get(1..).unwrap_or_default();
    sides.iter().copied().skip(column).step_by(2).collect()
}
