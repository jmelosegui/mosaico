//! Changing the configured layout of a workspace while the tiler runs
//! (#337).
//!
//! The configuration is the explicit choice, and a layout picked with
//! `cycle-layout` is a choice for the moment: a change to the configured
//! layout of a workspace takes effect at once and replaces the picked one,
//! while a reload that leaves it as it was leaves the picked one alone.

use crate::LayoutKind;
use crate::config::Config;

use super::*;

/// A configuration with the gap the harness starts with, and `layouts` as
/// the configured layout of the workspaces they number from 1.
fn configured(layouts: &[(u8, LayoutKind)]) -> Config {
    let mut config = Config::with_gap(8);
    config.workspaces.layouts = layouts.iter().copied().collect();
    config
}

fn reload(h: &mut Harness, config: Config) {
    h.step(Input::Config(Box::new(config)));
}

#[test]
fn a_changed_configured_layout_replaces_a_picked_one() {
    // Arrange -- the user picks another layout for workspace 1.
    let mut h = Harness::new(1, &[(1, 0), (2, 0), (3, 0)]);
    h.action(Action::CycleLayout);
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::VerticalStack);

    // Act -- then sets its layout in the configuration.
    reload(&mut h, configured(&[(1, LayoutKind::Rows)]));

    // Assert -- the workspace is on the configured layout, on screen.
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::Rows);
    let (top, middle, bottom) = (h.rect_of(1), h.rect_of(2), h.rect_of(3));
    assert!(top.y < middle.y && middle.y < bottom.y, "top to bottom");
    assert_eq!((top.x, top.width), (middle.x, middle.width), "full width");
    assert_eq!((top.x, top.width), (bottom.x, bottom.width), "full width");
}

#[test]
fn a_changed_configured_layout_applies_on_every_monitor() {
    // Arrange -- workspace 2 is out of view on both monitors.
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);

    // Act
    reload(&mut h, configured(&[(2, LayoutKind::Columns)]));

    // Assert
    assert_eq!(h.workspace(0, 1).layout_kind(), LayoutKind::Columns);
    assert_eq!(h.workspace(1, 1).layout_kind(), LayoutKind::Columns);
}

#[test]
fn a_changed_default_layout_applies_to_the_workspaces_without_their_own() {
    // Arrange -- workspace 2 has its own configured layout.
    let mut settings = Settings::with_gap(8);
    settings
        .workspaces
        .layouts
        .insert(2, LayoutKind::ThreeColumn);
    let mut h = Harness::with_settings(settings, 1, &[(1, 0), (2, 0)]);

    // Act
    let mut config = configured(&[(2, LayoutKind::ThreeColumn)]);
    config.layout.default = LayoutKind::Rows;
    reload(&mut h, config);

    // Assert
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::Rows);
    assert_eq!(h.workspace(0, 1).layout_kind(), LayoutKind::ThreeColumn);
    assert!(h.rect_of(1).y < h.rect_of(2).y, "top to bottom");
}

#[test]
fn a_reload_that_leaves_the_configured_layout_keeps_the_picked_one() {
    // Arrange
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.action(Action::CycleLayout);

    // Act -- something else in the configuration changes.
    reload(&mut h, Config::with_gap(20));

    // Assert
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::VerticalStack);
}

#[test]
fn a_changed_configured_layout_leaves_the_picks_of_other_workspaces() {
    // Arrange -- the user picks another layout for workspace 1.
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.action(Action::CycleLayout);

    // Act -- then sets the layout of workspace 2 in the configuration.
    reload(&mut h, configured(&[(2, LayoutKind::Rows)]));

    // Assert
    assert_eq!(h.workspace(0, 0).layout_kind(), LayoutKind::VerticalStack);
    assert_eq!(h.workspace(0, 1).layout_kind(), LayoutKind::Rows);
}

#[test]
fn a_changed_configured_layout_is_not_recorded_as_picked() {
    // Arrange -- the user picks another layout for workspace 1.
    let mut h = Harness::new(1, &[(1, 0), (2, 0)]);
    h.action(Action::CycleLayout);

    // Act -- then sets its layout in the configuration.
    reload(&mut h, configured(&[(1, LayoutKind::Rows)]));

    // Assert -- the record a restart reads holds no layout for it.
    let record = h.tiler.session_monitors();
    let picked = record[0].workspaces.iter().find_map(|ws| ws.layout);
    assert_eq!(picked, None);
}

#[test]
fn a_changed_configured_layout_applies_to_a_monitor_that_comes_back() {
    // Arrange -- the second monitor is disconnected.
    let mut h = Harness::new(2, &[(1, 0), (2, 1)]);
    h.step(Input::Displays {
        monitors: displays(1),
        bar: BarReservation::default(),
    });

    // Act -- the configured layout changes while it is away.
    reload(&mut h, configured(&[(1, LayoutKind::Rows)]));
    h.step(Input::Displays {
        monitors: displays(2),
        bar: BarReservation::default(),
    });

    // Assert
    assert_eq!(h.workspace(1, 0).layout_kind(), LayoutKind::Rows);
}
