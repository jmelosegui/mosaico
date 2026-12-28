use crate::{Rect, WindowId};

use super::Layout;
use super::min_limits::{chain_limits, fit};
use super::min_size::MinSize;
use super::resized::{Own, Resized};
use super::split_edges::{Border, Side as Edge};
use super::split_ratios::clamped;
use super::vertical_stack::after_master;

/// Binary Space Partitioning layout.
///
/// Recursively splits the available space in half, alternating between
/// horizontal and vertical splits. The first window gets the larger
/// partition.
///
/// For example, with 3 windows on a 1920x1080 screen:
/// ```text
/// +-----------+-----------+
/// |           |     2     |
/// |     1     +-----------+
/// |           |     3     |
/// +-----------+-----------+
/// ```
#[derive(Debug, Clone)]
pub struct BspLayout {
    /// Gap in pixels between windows.
    pub gap: i32,
    /// Ratio of space given to the first window in each split (0.0–1.0).
    pub ratio: f64,
}

impl Default for BspLayout {
    fn default() -> Self {
        Self { gap: 8, ratio: 0.5 }
    }
}

impl Layout for BspLayout {
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)> {
        self.apply_splits(windows, work_area, &[])
    }

    fn name(&self) -> &'static str {
        "BSP"
    }

    fn apply_resized(
        &self,
        windows: &[WindowId],
        area: &Rect,
        resized: &Resized,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, area, &resized.ratios, mins)
    }

    /// Window `k` borders split `k` with its far edge, unless it is the
    /// last window, and splits `k - 1` and `k - 2`, which it lies beyond,
    /// with its near edges. Even splits run across, odd ones down.
    fn border(&self, count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
        let across = |split: usize| split.is_multiple_of(2);
        let far = if across(index) {
            Edge::Right
        } else {
            Edge::Bottom
        };
        if side == far && index + 1 < count {
            return Some((index, Border::First));
        }
        let near = |split: usize| if across(split) { Edge::Left } else { Edge::Top };
        (index.saturating_sub(2)..index)
            .find(|&split| near(split) == side)
            .map(|split| (split, Border::Rest))
    }

    /// A chain has no lines.
    fn line(&self, _index: usize) -> Option<usize> {
        None
    }

    fn line_windows(&self, count: usize, _index: usize) -> Vec<usize> {
        after_master(count)
    }

    fn limits(&self, mins: &[MinSize], split: usize, len: i32) -> Option<(i32, i32)> {
        let horizontal = split.is_multiple_of(2);
        chain_limits(mins.get(split..)?, horizontal, self.gap, len)
    }

    fn ratio(&self, resized: &Resized, split: usize) -> Option<f64> {
        resized.ratios.get(split).copied().flatten()
    }

    fn set_ratio(&self, resized: &mut Resized, split: usize, ratio: f64) {
        if let Some(slot) = resized.ratios.get_mut(split) {
            *slot = Some(ratio);
        }
    }

    /// A window that joins gets a split at `index`, or at the end for one
    /// that joins after the last, which follows the default; the first
    /// window gets none.
    fn insert(&self, resized: &mut Resized, index: usize, count: usize) {
        if count > 0 {
            let at = index.min(count - 1).min(resized.ratios.len());
            resized.ratios.insert(at, None);
        }
    }

    /// A window that leaves takes its own split with it, or the one before
    /// for the last window.
    fn remove(&self, resized: &mut Resized, index: usize, count: usize) {
        if count > 1 {
            let at = index.min(count - 2);
            if at < resized.ratios.len() {
                resized.ratios.remove(at);
            }
        }
    }

    /// The chain keeps a split for each window but the last.
    fn forget(&self, resized: &mut Resized) {
        resized.ratios.fill(None);
    }

    fn own(&self, resized: &Resized, index: usize) -> Own {
        Own {
            ratio: self.ratio(resized, index),
            share: None,
        }
    }

    fn give(&self, resized: &mut Resized, back: &[(usize, usize, Own)], _count: usize) {
        for &(index, _, own) in back {
            if let Some(ratio) = own.ratio {
                self.set_ratio(resized, index, clamped(ratio));
            }
        }
    }
}

impl BspLayout {
    /// Lays out `windows` as [`Layout::apply`] does, with split `k`, which
    /// divides windows `k..` into window `k` and the rest, at the ratio
    /// `splits[k]` where it has one, and at `ratio` elsewhere.
    pub fn apply_splits(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        splits: &[Option<f64>],
    ) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, work_area, splits, &[])
    }

    /// Lays out `windows` as [`apply_splits`](Self::apply_splits) does, with
    /// each split kept where the windows on both sides keep their minimum
    /// sizes, `mins`, one for each window, or none at all. A split that
    /// cannot leave every window its minimum stays where it would be.
    pub fn apply_fitted(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        splits: &[Option<f64>],
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        if windows.is_empty() {
            return Vec::new();
        }

        let mut results = Vec::with_capacity(windows.len());
        let padded = Rect::new(
            work_area.x + self.gap,
            work_area.y + self.gap,
            (work_area.width - self.gap * 2).max(1),
            (work_area.height - self.gap * 2).max(1),
        );
        let mins = if mins.len() == windows.len() {
            mins
        } else {
            &[]
        };
        self.split(windows, mins, &padded, true, splits, &mut results);
        results
    }

    fn split(
        &self,
        windows: &[WindowId],
        mins: &[MinSize],
        area: &Rect,
        horizontal: bool,
        splits: &[Option<f64>],
        results: &mut Vec<(WindowId, Rect)>,
    ) {
        if windows.len() == 1 {
            results.push((windows[0], *area));
            return;
        }

        let half = self.gap / 2;
        let ratio = splits.first().copied().flatten().unwrap_or(self.ratio);
        let len = if horizontal { area.width } else { area.height };
        let split = fit(
            (len as f64 * ratio) as i32,
            chain_limits(mins, horizontal, self.gap, len),
        );
        let (first_area, rest_area) = if horizontal {
            let first = Rect::new(area.x, area.y, (split - half).max(1), area.height);
            let rest = Rect::new(
                area.x + split + half,
                area.y,
                (area.width - split - half).max(1),
                area.height,
            );
            (first, rest)
        } else {
            let first = Rect::new(area.x, area.y, area.width, (split - half).max(1));
            let rest = Rect::new(
                area.x,
                area.y + split + half,
                area.width,
                (area.height - split - half).max(1),
            );
            (first, rest)
        };

        results.push((windows[0], first_area));
        let deeper = splits.get(1..).unwrap_or_default();
        let rest_mins = mins.get(1..).unwrap_or_default();
        self.split(
            &windows[1..],
            rest_mins,
            &rest_area,
            !horizontal,
            deeper,
            results,
        );
    }
}
