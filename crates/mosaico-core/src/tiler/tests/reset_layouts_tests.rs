//! The `reset-layouts` action: the way back from the layouts picked with
//! `cycle-layout`, or by a script, to the configured ones (#337).

use crate::LayoutKind;
use crate::action::Origin;

use super::*;

/// Workspace 2 is configured with three columns, the others with the
/// default layout.
fn settings() -> Settings {
    let mut settings = Settings::with_gap(8);
    settings
        .workspaces
        .layouts
        .insert(2, LayoutKind::ThreeColumn);
    settings
}

#[test]
fn resetting_puts_a_picked_layout_back_on_the_configured_one() {
    // Arrange
    let mut h = Harness::with_settings(settings(), 1, &[(1, 0), (2, 0), (3, 0)]);
    let configured = (h.rect_of(1), h.rect_of(2), h.rect_of(3));
    h.action(Action::CycleLayout);
    h.action(Action::CycleLayout);
    assert_ne!(h.workspace(0, 0).layout_kind(), LayoutKind::Bsp);

    // Act
    h.action(Action::ResetLayouts);

    // Assert -- on the configured layout, on screen.
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::Bsp);
    assert_eq!((h.rect_of(1), h.rect_of(2), h.rect_of(3)), configured);
}

#[test]
fn resetting_reaches_every_workspace_of_every_monitor() {
    // Arrange -- a layout picked on each monitor, and on a workspace that
    // is then left out of view.
    let mut h = Harness::with_settings(settings(), 2, &[(1, 0), (2, 1)]);
    h.action(Action::CycleLayout);
    h.action(Action::GoToWorkspace(2));
    h.action(Action::CycleLayout);
    h.action(Action::GoToWorkspace(1));
    h.action_from(Action::CycleLayoutPrev, Origin::Bar(1));

    // Act
    h.action(Action::ResetLayouts);

    // Assert
    for mon in 0..2 {
        assert_eq!(h.workspace(mon, 0).layout_kind(), LayoutKind::Bsp);
        assert_eq!(h.workspace(mon, 1).layout_kind(), LayoutKind::ThreeColumn);
    }
}

#[test]
fn resetting_leaves_the_windows_and_the_workspace_on_screen() {
    // Arrange
    let mut h = Harness::with_settings(settings(), 1, &[(1, 0), (2, 0)]);
    h.action(Action::SendToWorkspace(3));
    h.action(Action::GoToWorkspace(3));
    h.action(Action::CycleLayout);

    // Act
    h.action(Action::ResetLayouts);

    // Assert
    assert_eq!(h.tiler.monitors[0].active_workspace, 2);
    assert_eq!(h.workspace(0, 0).windows().len(), 1);
    assert_eq!(h.workspace(0, 2).windows().len(), 1);
}

#[test]
fn resetting_keeps_monocle() {
    // Arrange
    let mut h = Harness::with_settings(settings(), 1, &[(1, 0), (2, 0)]);
    h.action(Action::CycleLayout);
    h.action(Action::ToggleMonocle);

    // Act
    h.action(Action::ResetLayouts);

    // Assert
    assert!(h.workspace(0, 0).monocle());
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::Bsp);
}

#[test]
fn resetting_leaves_nothing_picked_in_the_record() {
    // Arrange
    let mut h = Harness::with_settings(settings(), 1, &[(1, 0), (2, 0)]);
    h.action(Action::CycleLayout);

    // Act
    h.action(Action::ResetLayouts);

    // Assert -- a restart reads no layout but the configured ones.
    let record = h.tiler.session_monitors();
    assert_eq!(record[0].workspaces.iter().find_map(|ws| ws.layout), None);
}

#[test]
fn resetting_reaches_a_monitor_that_comes_back() {
    // Arrange -- a layout picked on the second monitor, which then
    // disconnects.
    let mut h = Harness::with_settings(settings(), 2, &[(1, 0), (2, 1)]);
    h.action_from(Action::CycleLayout, Origin::Bar(1));
    h.step(Input::Displays {
        monitors: displays(1),
        bar: BarReservation::default(),
    });

    // Act
    h.action(Action::ResetLayouts);
    h.step(Input::Displays {
        monitors: displays(2),
        bar: BarReservation::default(),
    });

    // Assert
    assert_eq!(h.workspace(1, 0).layout_kind(), LayoutKind::Bsp);
}
