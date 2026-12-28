//! What each action is called, and which group of the page it is in.

use mosaico_core::{Action, Direction};

/// The groups of the page, in the order it shows them.
pub const GROUPS: [&str; 5] = [
    "Focus",
    "Move",
    "Workspaces",
    "Windows and layout",
    "Mosaico",
];

/// The group of `action`, one of [`GROUPS`].
pub fn group(action: Action) -> &'static str {
    match action {
        Action::Focus(_) => GROUPS[0],
        Action::Move(_) => GROUPS[1],
        Action::GoToWorkspace(_)
        | Action::GoToWorkspaceNext
        | Action::GoToWorkspacePrev
        | Action::SendToWorkspace(_) => GROUPS[2],
        Action::Retile
        | Action::ToggleMonocle
        | Action::CycleLayout
        | Action::CycleLayoutPrev
        | Action::ResetLayouts
        | Action::ToggleFloat
        | Action::CycleFloat
        | Action::GrowWidth
        | Action::ShrinkWidth
        | Action::GrowHeight
        | Action::ShrinkHeight
        | Action::CloseFocused
        | Action::MinimizeFocused => GROUPS[3],
        Action::TogglePause
        | Action::MediaPlayPause
        | Action::MediaNext
        | Action::MediaPrevious => GROUPS[4],
    }
}

/// Where `action` sits among the others of its group.
pub fn rank(action: Action) -> u8 {
    let direction = |d: Direction| match d {
        Direction::Left => 0,
        Direction::Down => 1,
        Direction::Up => 2,
        Direction::Right => 3,
    };
    match action {
        Action::Focus(d) | Action::Move(d) => direction(d),
        Action::GoToWorkspace(n) => n,
        Action::GoToWorkspaceNext => 20,
        Action::GoToWorkspacePrev => 21,
        Action::SendToWorkspace(n) => 30 + n,
        Action::ToggleMonocle => 0,
        Action::CycleLayout => 1,
        Action::CycleLayoutPrev => 2,
        Action::Retile => 3,
        Action::ResetLayouts => 4,
        Action::ToggleFloat => 5,
        Action::CycleFloat => 6,
        Action::GrowWidth => 7,
        Action::ShrinkWidth => 8,
        Action::GrowHeight => 9,
        Action::ShrinkHeight => 10,
        Action::MinimizeFocused => 11,
        Action::CloseFocused => 12,
        Action::TogglePause => 0,
        Action::MediaPlayPause => 1,
        Action::MediaNext => 2,
        Action::MediaPrevious => 3,
    }
}

/// What `action` does, as a row names it.
pub fn label(action: Action) -> String {
    match action {
        Action::Focus(dir) => format!("Focus {dir}"),
        Action::Move(dir) => format!("Move {dir}"),
        Action::GoToWorkspace(n) => format!("Go to workspace {n}"),
        Action::GoToWorkspaceNext => "Go to the next workspace".into(),
        Action::GoToWorkspacePrev => "Go to the previous workspace".into(),
        Action::SendToWorkspace(n) => format!("Send window to workspace {n}"),
        Action::Retile => "Retile".into(),
        Action::ToggleMonocle => "Toggle monocle".into(),
        Action::CycleLayout => "Cycle layout".into(),
        Action::CycleLayoutPrev => "Cycle layout backwards".into(),
        Action::ResetLayouts => "Reset layouts to the configured ones".into(),
        Action::ToggleFloat => "Float or tile the window".into(),
        Action::CycleFloat => "Focus the next floating window".into(),
        Action::GrowWidth => "Widen window".into(),
        Action::ShrinkWidth => "Narrow window".into(),
        Action::GrowHeight => "Heighten window".into(),
        Action::ShrinkHeight => "Shorten window".into(),
        Action::CloseFocused => "Close window".into(),
        Action::MinimizeFocused => "Minimize window".into(),
        Action::TogglePause => "Pause mosaico".into(),
        Action::MediaPlayPause => "Play or pause media".into(),
        Action::MediaNext => "Next track".into(),
        Action::MediaPrevious => "Previous track".into(),
    }
}

#[cfg(test)]
mod tests {
    use mosaico_core::config::keybinding;

    use super::*;

    #[test]
    fn every_default_action_has_a_group_and_a_distinct_label() {
        let actions: Vec<_> = keybinding::defaults().iter().map(|b| b.action).collect();
        let mut labels: Vec<_> = actions.iter().map(|a| label(*a)).collect();
        labels.sort();
        labels.dedup();

        assert_eq!(labels.len(), actions.len());
        assert!(actions.iter().all(|a| GROUPS.contains(&group(*a))));
    }

    #[test]
    fn every_action_a_key_can_run_has_a_group_a_rank_and_a_distinct_label() {
        let actions = Action::all();
        let mut labels: Vec<_> = actions.iter().map(|a| label(*a)).collect();
        labels.sort();
        labels.dedup();

        assert_eq!(labels.len(), actions.len());
        assert!(actions.iter().all(|a| GROUPS.contains(&group(*a))));
        for group in GROUPS {
            let mut ranks: Vec<_> = (actions.iter())
                .filter(|a| self::group(**a) == group)
                .map(|a| rank(*a))
                .collect();
            let all = ranks.len();
            ranks.sort_unstable();
            ranks.dedup();
            assert_eq!(ranks.len(), all, "{group}");
        }
    }
}
