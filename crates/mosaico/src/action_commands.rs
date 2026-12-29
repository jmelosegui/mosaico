//! The `action` subcommands: the actions the daemon carries out, as the
//! command line names them.

use clap::Subcommand;

use mosaico_core::Action;
use mosaico_core::action::Direction;

#[derive(Subcommand)]
pub(crate) enum DirectionCommands {
    /// Left
    Left,
    /// Right
    Right,
    /// Up
    Up,
    /// Down
    Down,
}

#[derive(Subcommand)]
pub(crate) enum ActionCommands {
    /// Focus a window in the given direction
    Focus {
        #[command(subcommand)]
        direction: DirectionCommands,
    },
    /// Move the focused window in the given direction
    Move {
        #[command(subcommand)]
        direction: DirectionCommands,
    },
    /// Re-apply the current layout
    Retile,
    /// Toggle monocle mode (focused window fills the monitor)
    ToggleMonocle,
    /// Close the currently focused window
    CloseFocused,
    /// Cycle to the next layout on the focused workspace
    CycleLayout,
    /// Cycle to the layout before the current one on the focused workspace
    CycleLayoutPrev,
    /// Put every workspace back on its configured layout
    ResetLayouts,
    /// Switch to workspace N (1-8) on the focused monitor
    GoToWorkspace {
        /// Workspace number (1-8)
        n: u8,
    },
    /// Switch to the workspace after the one on screen on the focused
    /// monitor
    #[command(alias = "goto-workspace-next")]
    GoToWorkspaceNext,
    /// Switch to the workspace before the one on screen on the focused
    /// monitor
    #[command(alias = "goto-workspace-prev")]
    GoToWorkspacePrev,
    /// Send the focused window to workspace N (1-8)
    SendToWorkspace {
        /// Workspace number (1-8)
        n: u8,
    },
    /// Float the focused window above the tiles, or tile it again
    ToggleFloat,
    /// Focus the next floating window on the focused monitor
    CycleFloat,
    /// Widen the focused window, floating or tiled
    GrowWidth,
    /// Narrow the focused window, floating or tiled
    ShrinkWidth,
    /// Heighten the focused window, floating or tiled
    GrowHeight,
    /// Shorten the focused window, floating or tiled
    ShrinkHeight,
    /// Pause what the media widget shows while it plays, play it otherwise
    MediaPlayPause,
    /// Skip to what comes after what the media widget shows
    MediaNext,
    /// Go back to what came before what the media widget shows
    MediaPrevious,
}

impl ActionCommands {
    /// The action the subcommand names.
    pub(crate) fn action(self) -> Action {
        match self {
            Self::Focus { direction: d } => Action::Focus(direction(d)),
            Self::Move { direction: d } => Action::Move(direction(d)),
            Self::Retile => Action::Retile,
            Self::ToggleMonocle => Action::ToggleMonocle,
            Self::CloseFocused => Action::CloseFocused,
            Self::CycleLayout => Action::CycleLayout,
            Self::CycleLayoutPrev => Action::CycleLayoutPrev,
            Self::ResetLayouts => Action::ResetLayouts,
            Self::GoToWorkspace { n } => Action::GoToWorkspace(n),
            Self::GoToWorkspaceNext => Action::GoToWorkspaceNext,
            Self::GoToWorkspacePrev => Action::GoToWorkspacePrev,
            Self::SendToWorkspace { n } => Action::SendToWorkspace(n),
            Self::ToggleFloat => Action::ToggleFloat,
            Self::CycleFloat => Action::CycleFloat,
            Self::GrowWidth => Action::GrowWidth,
            Self::ShrinkWidth => Action::ShrinkWidth,
            Self::GrowHeight => Action::GrowHeight,
            Self::ShrinkHeight => Action::ShrinkHeight,
            Self::MediaPlayPause => Action::MediaPlayPause,
            Self::MediaNext => Action::MediaNext,
            Self::MediaPrevious => Action::MediaPrevious,
        }
    }
}

fn direction(d: DirectionCommands) -> Direction {
    match d {
        DirectionCommands::Left => Direction::Left,
        DirectionCommands::Right => Direction::Right,
        DirectionCommands::Up => Direction::Up,
        DirectionCommands::Down => Direction::Down,
    }
}

#[cfg(test)]
#[path = "action_commands_tests.rs"]
mod tests;
