//! What the user resized in one layout, in the shape every layout keeps it:
//! a list of split ratios and two lines of heights. Each layout says what
//! they mean for it (see [`Layout`](super::Layout)), so that nothing outside
//! the layout needs to know.

use super::heights::Heights;

/// The ratios and the heights the user gave one layout of a workspace.
///
/// A chain layout (BSP) keeps one ratio for each window but the last in
/// `ratios`. A master layout (the vertical stack, the three columns) keeps
/// the master's in `ratios[0]` alone, and what each stack or side column
/// has in `lines`. The rows and the columns keep the heights of their one
/// line in `lines[0]`. What a layout does not use stays at its default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resized {
    /// The ratio of each split, `None` where it follows the configured one.
    pub(super) ratios: Vec<Option<f64>>,
    /// The heights of the windows of each of two lines.
    pub(super) lines: [Heights; 2],
}

impl Resized {
    /// The ratio of split `split` of a master layout, which has split 0
    /// alone.
    pub(super) fn master(&self, split: usize) -> Option<f64> {
        self.ratios
            .first()
            .copied()
            .flatten()
            .filter(|_| split == 0)
    }

    /// Moves split 0 of a master layout to `ratio`; any other split is left
    /// alone.
    pub(super) fn set_master(&mut self, split: usize, ratio: f64) {
        if split == 0 {
            self.ratios = vec![Some(ratio)];
        }
    }
}

/// What one window owns of the state of one layout: its split ratio, and
/// its share of the line it is in.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Own {
    /// The ratio of the window's own split.
    pub(super) ratio: Option<f64>,
    /// The window's share of its line.
    pub(super) share: Option<f64>,
}
