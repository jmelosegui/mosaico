use crate::{Rect, WindowId};

use super::Layout;
use super::line::{line, line_border};
use super::min_size::MinSize;
use super::resized::Resized;
use super::split_edges::{Border, Side as Edge};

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
