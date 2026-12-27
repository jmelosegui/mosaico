//! The splits and the heights of a workspace's layouts, kept in step with
//! its windows as they come and go, and what each window owns of them.
//!
//! Each layout keeps its own state in step (the `insert`, `remove`, `own`
//! and `give` of [`Layout`](super::Layout)); this module runs them for every
//! layout of the workspace.
//!
//! The BSP chain keeps the split of every window that stays: a window that
//! joins gets one that follows the default, and one that leaves takes its
//! own with it. A resized stack of the vertical stack gives a window that
//! joins an equal share, which the others give up in proportion, and one
//! that leaves gives its share back to the others in proportion. A window
//! that takes the master's place brings the master to the top of the
//! stack, and a master that leaves brings the top of the stack up. In the
//! three columns, the windows after the master alternate between the left
//! column and the right one, so one that comes or goes before the last of
//! them moves every one after it to the other column, and both columns go
//! back to equal heights. One that joins after the last, or the last that
//! leaves, changes only its own column, as in the stack.

use super::resized::Own;
use super::{LayoutKind, SplitRatios};

/// What a window owns of the splits and heights of a workspace: for each
/// layout, its split and its share of its line, what it takes with it to
/// another monitor, and brings back.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct OwnSplits([Own; LayoutKind::ALL.len()]);

impl SplitRatios {
    /// Makes room for a window inserted at `index` among `count` windows,
    /// in every layout, as this module says.
    pub(crate) fn insert(&mut self, index: usize, count: usize) {
        for (layout, state) in self.each_mut() {
            layout.insert(state, index, count);
        }
    }

    /// Forgets what the window removed from `index` among `count` windows
    /// has, in every layout, as this module says.
    pub(crate) fn remove(&mut self, index: usize, count: usize) {
        for (layout, state) in self.each_mut() {
            layout.remove(state, index, count);
        }
    }

    /// Forgets every ratio and every height the user gave, of every
    /// layout, so that each split follows the configured ratio and each
    /// stack is shared equally again, as after a retile. The BSP chain
    /// keeps a split for each window but the last.
    pub(crate) fn forget(&mut self) {
        for (layout, state) in self.each_mut() {
            layout.forget(state);
        }
    }

    /// What window `index` owns.
    pub(crate) fn owned_by(&self, index: usize) -> OwnSplits {
        let own = |kind: LayoutKind| kind.shape().own(self.state(kind), index);
        OwnSplits(LayoutKind::ALL.map(own))
    }

    /// Gives each window of `back`, at `index` among `count` windows now and
    /// at `was` when it left, what it owned there, where it still has it:
    /// its split of the BSP chain, and its share of its line unless it is
    /// now the master. In each line, the windows back keep their shares, and
    /// the others share what is left, or, with no others, the shares are
    /// scaled to fill it, so a whole line back in its places has its heights
    /// back. A window back in the other side column moved the side windows
    /// after it there, as a close at home does, and sends both columns back
    /// to equal heights.
    pub(crate) fn give(&mut self, back: &[(usize, usize, OwnSplits)], count: usize) {
        for (at, (layout, state)) in self.each_mut().enumerate() {
            let owned: Vec<(usize, usize, Own)> = back
                .iter()
                .map(|&(index, was, own)| (index, was, own.0[at]))
                .collect();
            layout.give(state, &owned, count);
        }
    }
}

#[cfg(test)]
#[path = "split_stack_chain_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "split_column_chain_tests.rs"]
mod column_tests;
