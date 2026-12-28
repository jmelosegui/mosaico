//! The list of every action a key can run.

use super::{Action, Direction, MAX_WORKSPACES};

impl Action {
    /// Every action a key can run, bound by default or not: the
    /// parameterized ones once for each value they take (each direction,
    /// each workspace from 1 to [`MAX_WORKSPACES`]).
    ///
    /// The order is stable: the same list on every call, in the order the
    /// actions are declared.
    pub fn all() -> Vec<Action> {
        let directions = [
            Direction::Left,
            Direction::Down,
            Direction::Up,
            Direction::Right,
        ];
        let workspaces = 1..=MAX_WORKSPACES;
        let mut all: Vec<Action> = directions.into_iter().map(Action::Focus).collect();
        all.extend(directions.into_iter().map(Action::Move));
        all.extend([Action::Retile, Action::ToggleMonocle, Action::CloseFocused]);
        all.extend(workspaces.clone().map(Action::GoToWorkspace));
        all.extend([Action::GoToWorkspaceNext, Action::GoToWorkspacePrev]);
        all.extend(workspaces.map(Action::SendToWorkspace));
        all.extend([
            Action::MinimizeFocused,
            Action::CycleLayout,
            Action::CycleLayoutPrev,
            Action::ResetLayouts,
            Action::TogglePause,
            Action::ToggleFloat,
            Action::CycleFloat,
            Action::GrowWidth,
            Action::ShrinkWidth,
            Action::GrowHeight,
            Action::ShrinkHeight,
            Action::MediaPlayPause,
            Action::MediaNext,
            Action::MediaPrevious,
        ]);
        all
    }
}
