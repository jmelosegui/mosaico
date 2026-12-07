//! The wheel over a bar, as the manager turns its notches into workspace
//! switches on the bar's monitor.

use crate::Action;
use crate::action::Origin;
use crate::bar::fakes::FakeRenderer;
use crate::config::BarConfig;

use super::super::tests::bar;
use super::support::{bar_on, drawn_with, showing, turn};

#[test]
fn the_wheel_steps_from_the_workspace_the_bar_shows() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 3]), &renderer);
    let second = bar_on(&renderer, 1);

    // Act
    let switches = turn(&mut manager, second, &[-1.0]);

    // Assert -- up goes to the workspace before, on monitor 1.
    assert_eq!(switches, [(Action::GoToWorkspace(3), Origin::Bar(1))]);
}

#[test]
fn turning_past_the_last_workspace_without_wrap_switches_nothing() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[7, 7]), &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let switches = turn(&mut manager, first, &[1.0]);

    // Assert
    assert!(switches.is_empty());
}

#[test]
fn with_wrap_turning_past_the_last_workspace_goes_to_the_first() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut states = showing(&[7, 7]);
    states[0].wrap = true;
    let mut manager = drawn_with(BarConfig::default(), &states, &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let switches = turn(&mut manager, first, &[1.0]);

    // Assert
    assert_eq!(switches, [(Action::GoToWorkspace(1), Origin::Bar(0))]);
}

#[test]
fn a_touchpads_fractions_switch_on_the_one_that_makes_a_notch() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[2, 0]), &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let early = turn(&mut manager, first, &[0.3, 0.4]);
    let switches = turn(&mut manager, first, &[0.5]);

    // Assert -- 1.2 notches is one step.
    assert!(early.is_empty());
    assert_eq!(switches, [(Action::GoToWorkspace(4), Origin::Bar(0))]);
}

#[test]
fn the_fraction_left_over_by_a_switch_counts_toward_the_next() {
    // Arrange -- 1.2 notches switched to 2, which the bar now shows.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    turn(&mut manager, first, &[0.6, 0.6]);
    manager.update(&showing(&[1, 0]));

    // Act
    let switches = turn(&mut manager, first, &[0.8]);

    // Assert
    assert_eq!(switches, [(Action::GoToWorkspace(3), Origin::Bar(0))]);
}

#[test]
fn a_turn_back_switches_back() {
    // Arrange -- a notch down switched to 4, which the bar now shows.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[2, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    turn(&mut manager, first, &[1.0]);
    manager.update(&showing(&[3, 0]));

    // Act
    let switches = turn(&mut manager, first, &[-1.0]);

    // Assert
    assert_eq!(switches, [(Action::GoToWorkspace(3), Origin::Bar(0))]);
}

#[test]
fn each_bar_adds_up_its_own_fractions() {
    // Arrange -- half a notch over each bar.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let (first, second) = (bar_on(&renderer, 0), bar_on(&renderer, 1));
    turn(&mut manager, first, &[0.5]);
    turn(&mut manager, second, &[0.5]);

    // Act
    let switches = turn(&mut manager, second, &[0.5]);

    // Assert
    assert_eq!(switches, [(Action::GoToWorkspace(2), Origin::Bar(1))]);
}

#[test]
fn with_scroll_none_the_wheel_does_nothing() {
    // Arrange
    let renderer = FakeRenderer::default();
    let config = bar("[mouse]\nscroll = \"none\"");
    let mut manager = drawn_with(config, &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let switches = turn(&mut manager, first, &[1.0]);

    // Assert
    assert!(switches.is_empty());
}
