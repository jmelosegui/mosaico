use crate::{Rect, WindowId};

use super::Layout;
use super::column::column_slots;
use super::min_column::fit_column;
use super::min_size::MinSize;
use super::resized::Resized;
use super::split_edges::{Border, Side as Edge};

/// Rows: the windows stacked top to bottom, each the full width of the
/// work area.
///
/// ```text
/// +-----------------------+
/// |           1           |
/// +-----------------------+
/// |           2           |
/// +-----------------------+
/// |           3           |
/// +-----------------------+
/// ```
#[derive(Debug, Clone)]
pub struct RowsLayout {
    /// Gap in pixels between windows.
    pub gap: i32,
}

impl Default for RowsLayout {
    fn default() -> Self {
        Self { gap: 8 }
    }
}

/// Columns: the windows side by side, left to right, each the full height
/// of the work area. The rows turned a quarter.
///
/// ```text
/// +-----------+-----------+-----------+
/// |           |           |           |
/// |     1     |     2     |     3     |
/// |           |           |           |
/// +-----------+-----------+-----------+
/// ```
#[derive(Debug, Clone)]
pub struct ColumnsLayout {
    /// Gap in pixels between windows.
    pub gap: i32,
}

impl Default for ColumnsLayout {
    fn default() -> Self {
        Self { gap: 8 }
    }
}

impl Layout for RowsLayout {
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, work_area, None, &[])
    }

    fn name(&self) -> &'static str {
        "Rows"
    }

    fn apply_resized(
        &self,
        windows: &[WindowId],
        area: &Rect,
        resized: &Resized,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, area, resized.lines[0].ends(), mins)
    }

    fn border(&self, count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
        line_border((Edge::Top, Edge::Bottom), count, index, side)
    }
}

impl Layout for ColumnsLayout {
    fn apply(&self, windows: &[WindowId], work_area: &Rect) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, work_area, None, &[])
    }

    fn name(&self) -> &'static str {
        "Cols"
    }

    fn apply_resized(
        &self,
        windows: &[WindowId],
        area: &Rect,
        resized: &Resized,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        self.apply_fitted(windows, area, resized.lines[0].ends(), mins)
    }

    fn border(&self, count: usize, index: usize, side: Edge) -> Option<(usize, Border)> {
        line_border((Edge::Left, Edge::Right), count, index, side)
    }

    fn sideways(&self) -> bool {
        true
    }
}

/// The split the `side` edge of window `index` of `count` borders in the
/// rows, or in the columns, and how: the one between a window and the next,
/// whose first window is window `k` for split `k`. A window borders it with
/// its `near` and `far` edges, which are its top and bottom edges for the
/// rows and its left and right ones for the columns; every other edge is an
/// outer one.
fn line_border(
    (near, far): (Edge, Edge),
    count: usize,
    index: usize,
    side: Edge,
) -> Option<(usize, Border)> {
    if side == near && index > 0 {
        Some((index - 1, Border::Below))
    } else if side == far && index + 1 < count {
        Some((index, Border::Above))
    } else {
        None
    }
}

impl RowsLayout {
    /// Lays out `windows` as [`Layout::apply`] does, with the windows at the
    /// heights `heights` gives them: where each but the last ends, as a
    /// share of the area without its gaps, or shared equally without
    /// them. Each window is at least as high as its minimum in `mins`,
    /// one for each window or none at all, the height coming from those
    /// with room; what cannot leave every window its minimum is left as it
    /// would be.
    pub fn apply_fitted(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        heights: Option<&[f64]>,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        line(self.gap, windows, work_area, heights, mins, false)
    }
}

impl ColumnsLayout {
    /// Lays out `windows` as [`Layout::apply`] does, with the windows at the
    /// widths `widths` gives them: where each but the last ends, as a
    /// share of the area without its gaps, or shared equally without
    /// them. Each window is at least as wide as its minimum in `mins`,
    /// one for each window or none at all, the width coming from those
    /// with room; what cannot leave every window its minimum is left as it
    /// would be.
    pub fn apply_fitted(
        &self,
        windows: &[WindowId],
        work_area: &Rect,
        widths: Option<&[f64]>,
        mins: &[MinSize],
    ) -> Vec<(WindowId, Rect)> {
        line(self.gap, windows, work_area, widths, mins, true)
    }
}

/// `rect` with its two axes swapped.
pub(super) fn transposed(rect: Rect) -> Rect {
    Rect::new(rect.y, rect.x, rect.height, rect.width)
}

/// The windows in a line, one above the other, or side by side when
/// `sideways`, which is the same line with the axes swapped.
fn line(
    gap: i32,
    windows: &[WindowId],
    work_area: &Rect,
    ends: Option<&[f64]>,
    mins: &[MinSize],
    sideways: bool,
) -> Vec<(WindowId, Rect)> {
    if windows.is_empty() {
        return Vec::new();
    }
    let padded = Rect::new(
        work_area.x + gap,
        work_area.y + gap,
        (work_area.width - gap * 2).max(1),
        (work_area.height - gap * 2).max(1),
    );
    let turn = |rect: Rect| if sideways { transposed(rect) } else { rect };
    let mins: Vec<MinSize> = match mins.len() == windows.len() {
        true => mins
            .iter()
            .map(|m| {
                if sideways {
                    MinSize::new(m.height, m.width)
                } else {
                    *m
                }
            })
            .collect(),
        false => Vec::new(),
    };
    let mut slots = column_slots(&turn(padded), windows.len(), gap, ends);
    fit_column(&mut slots, &mins, gap);
    windows
        .iter()
        .copied()
        .zip(slots.into_iter().map(turn))
        .collect()
}
