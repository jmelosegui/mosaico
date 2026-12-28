//! What the rows and the columns share: both are one line of windows, the
//! columns the rows turned a quarter.

use crate::{Rect, WindowId};

use super::min_column::fit_column;
use super::min_size::MinSize;
use super::split_edges::{Border, Side as Edge};
use super::stack_slots::column_slots;

/// The split the `side` edge of window `index` of `count` borders in the
/// rows, or in the columns, and how: the one between a window and the next,
/// whose first window is window `k` for split `k`. A window borders it with
/// its `near` and `far` edges, which are its top and bottom edges for the
/// rows and its left and right ones for the columns; every other edge is an
/// outer one.
pub(super) fn line_border(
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

/// `rect` with its two axes swapped.
pub(super) fn transposed(rect: Rect) -> Rect {
    Rect::new(rect.y, rect.x, rect.height, rect.width)
}

/// The windows in a line, one above the other, or side by side when
/// `sideways`, which is the same line with the axes swapped.
pub(super) fn line(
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
