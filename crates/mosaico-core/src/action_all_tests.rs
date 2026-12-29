use std::collections::HashSet;

use super::*;
use crate::config::keybinding;

/// A number for each kind of action, from a match with no wildcard: a new
/// variant does not compile here until it is given one, and the test
/// below then fails until [`Action::all`] lists it.
fn kind(action: Action) -> usize {
    match action {
        Action::Focus(_) => 0,
        Action::Move(_) => 1,
        Action::Retile => 2,
        Action::ToggleMonocle => 3,
        Action::CloseFocused => 4,
        Action::GoToWorkspace(_) => 5,
        Action::GoToWorkspaceNext => 6,
        Action::GoToWorkspacePrev => 7,
        Action::SendToWorkspace(_) => 8,
        Action::MinimizeFocused => 9,
        Action::CycleLayout => 10,
        Action::CycleLayoutPrev => 11,
        Action::TogglePause => 12,
        Action::ToggleFloat => 13,
        Action::CycleFloat => 14,
        Action::GrowWidth => 15,
        Action::ShrinkWidth => 16,
        Action::GrowHeight => 17,
        Action::ShrinkHeight => 18,
        Action::MediaPlayPause => 19,
        Action::MediaNext => 20,
        Action::MediaPrevious => 21,
        Action::ResetLayouts => 22,
    }
}

const KINDS: usize = 23;

#[test]
fn every_kind_of_action_is_listed() {
    let all = Action::all();

    let kinds: HashSet<_> = all.iter().map(|a| kind(*a)).collect();

    assert_eq!(kinds, (0..KINDS).collect());
}

#[test]
fn the_directions_and_workspaces_are_each_listed_once() {
    let all = Action::all();
    let count = |kind_of: usize| all.iter().filter(|a| kind(**a) == kind_of).count();

    assert_eq!(count(0), 4);
    assert_eq!(count(1), 4);
    assert_eq!(count(5), usize::from(MAX_WORKSPACES));
    assert_eq!(count(8), usize::from(MAX_WORKSPACES));
    for n in 1..=MAX_WORKSPACES {
        assert!(all.contains(&Action::GoToWorkspace(n)));
        assert!(all.contains(&Action::SendToWorkspace(n)));
    }
}

#[test]
fn no_action_is_listed_twice_and_each_name_reads_back() {
    let all = Action::all();

    let names: HashSet<_> = all.iter().map(ToString::to_string).collect();

    assert_eq!(names.len(), all.len());
    for action in &all {
        let parsed: Action = action.to_string().parse().unwrap();
        assert_eq!(parsed, *action);
    }
}

#[test]
fn the_actions_without_a_default_key_are_listed_too() {
    let all = Action::all();
    let defaults = keybinding::defaults();

    assert!(defaults.iter().all(|d| all.contains(&d.action)));
    for unbound in [
        Action::CycleLayoutPrev,
        Action::GoToWorkspaceNext,
        Action::GoToWorkspacePrev,
        Action::MediaPlayPause,
        Action::MediaNext,
        Action::MediaPrevious,
    ] {
        assert!(all.contains(&unbound), "{unbound}");
        assert!(!defaults.iter().any(|d| d.action == unbound), "{unbound}");
    }
}
