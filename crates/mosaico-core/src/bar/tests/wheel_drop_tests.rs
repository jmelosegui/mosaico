//! When the fraction of a notch left over on a bar is dropped.

use std::time::Instant;

use crate::Action;
use crate::action::Origin;
use crate::bar::Button;
use crate::bar::fakes::FakeRenderer;
use crate::config::BarConfig;

use super::super::tests::{MOCHA, left, right};
use super::support::{bar_on, click, drawn_with, label, press, showing, turn};

#[test]
fn a_click_on_a_label_drops_the_fraction_left_on_its_bar() {
    // Arrange -- half a notch over monitor 0's bar.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    turn(&mut manager, first, &[0.5]);

    // Act -- a click on 5, which the daemon carries out, then the other
    // half.
    let asked = click(&mut manager, first, label(4), label(4));
    manager.update(&showing(&[4, 0]));
    let switches = turn(&mut manager, first, &[0.5]);

    // Assert -- monitor 0 stays on 5.
    assert_eq!(asked, Some((Action::GoToWorkspace(5), Origin::Bar(0))));
    assert!(switches.is_empty());
}

#[test]
fn any_press_on_a_bar_drops_the_fraction_left_there() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    turn(&mut manager, first, &[0.5]);

    // Act -- a press of the right button, which asks for nothing, then
    // the other half.
    manager.pointer(first, press(Button::Right, label(2)), Instant::now());
    let switches = turn(&mut manager, first, &[0.5]);

    // Assert
    assert!(switches.is_empty());
}

#[test]
fn a_switch_made_some_other_way_drops_the_fraction_left() {
    // Arrange -- half a notch over monitor 0's bar.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    turn(&mut manager, first, &[0.5]);

    // Act -- a key takes monitor 0 to 5, then the other half turns.
    manager.update(&showing(&[4, 0]));
    let switches = turn(&mut manager, first, &[0.5]);

    // Assert
    assert!(switches.is_empty());
}

#[test]
fn turns_after_a_switch_made_some_other_way_step_from_where_it_went() {
    // Arrange -- a key took monitor 0 to 5.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    manager.update(&showing(&[4, 0]));

    // Act
    let switches = turn(&mut manager, first, &[1.0]);

    // Assert
    assert_eq!(switches, [(Action::GoToWorkspace(6), Origin::Bar(0))]);
}

#[test]
fn a_fraction_left_over_does_not_outlive_the_bars() {
    // Arrange -- half a notch over monitor 0's bar.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    turn(&mut manager, bar_on(&renderer, 0), &[0.5]);

    // Act -- the bars are made again, and the other half turns over the
    // new one.
    manager.rebuild_for_monitors(vec![left(), right()], MOCHA);
    manager.update(&showing(&[0, 0]));
    let switches = turn(&mut manager, bar_on(&renderer, 0), &[0.5]);

    // Assert
    assert!(switches.is_empty());
}

#[test]
fn turns_on_bars_made_again_since_are_dropped() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    manager.rebuild_for_monitors(vec![left(), right()], MOCHA);
    let switches = turn(&mut manager, first, &[1.0]);

    // Assert
    assert!(switches.is_empty());
}

#[test]
fn a_switch_away_and_back_made_some_other_way_drops_the_fraction_left() {
    // Arrange -- half a notch over monitor 0's bar.
    let renderer = FakeRenderer::default();
    let mut manager = drawn_with(BarConfig::default(), &showing(&[0, 0]), &renderer);
    let first = bar_on(&renderer, 0);
    turn(&mut manager, first, &[0.5]);

    // Act -- keys take monitor 0 to 5 and back to 1, then the other half
    // turns.
    manager.update(&showing(&[4, 0]));
    manager.update(&showing(&[0, 0]));
    let switches = turn(&mut manager, first, &[0.5]);

    // Assert
    assert!(switches.is_empty());
}
