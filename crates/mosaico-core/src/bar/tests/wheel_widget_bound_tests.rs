//! A report of the wheel worth more notches than any wheel turns at once.

use crate::Action;
use crate::action::Origin;
use crate::bar::WheelSteps;
use crate::bar::fakes::FakeRenderer;

use super::support::{bar_on, turn_at};
use super::wheel_widget_support::{LAYOUT, MEDIA, drawn};

#[test]
fn a_report_of_more_notches_than_a_wheel_turns_asks_for_the_most_a_report_may() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    let most = WheelSteps::MOST as usize;

    // Act
    let down = turn_at(&mut manager, first, LAYOUT, &[1.0e9]);
    let up = turn_at(&mut manager, first, MEDIA, &[-1.0e9]);

    // Assert
    assert_eq!(down, vec![(Action::CycleLayout, Origin::Bar(0)); most]);
    assert_eq!(up, vec![(Action::MediaPrevious, Origin::Bar(0)); most]);
}

#[test]
fn a_report_past_what_a_step_count_holds_asks_for_the_most_a_report_may() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    let most = WheelSteps::MOST as usize;

    // Act
    let up = turn_at(&mut manager, first, MEDIA, &[f32::MIN]);
    let down = turn_at(&mut manager, first, LAYOUT, &[f32::MAX]);

    // Assert
    assert_eq!(up.len(), most);
    assert_eq!(down.len(), most);
}

#[test]
fn what_a_report_turns_past_the_most_is_dropped_not_kept_for_the_next() {
    // Arrange
    let mut wheel = WheelSteps::default();

    // Act
    let first = wheel.turn(1.0e9);
    let next = wheel.turn(1.0);

    // Assert
    assert_eq!(first, WheelSteps::MOST);
    assert_eq!(next, 1);
}

#[test]
fn a_turn_back_past_the_most_is_bounded_the_same_way() {
    // Arrange
    let mut wheel = WheelSteps::default();

    // Act
    let steps = wheel.turn(f32::MIN);

    // Assert
    assert_eq!(steps, -WheelSteps::MOST);
}

#[test]
fn a_fraction_past_the_most_is_dropped_too() {
    // Arrange
    let mut wheel = WheelSteps::default();
    let most = WheelSteps::MOST as f32;

    // Act
    let first = wheel.turn(most + 0.5);
    let next = wheel.turn(0.5);

    // Assert
    assert_eq!(first, WheelSteps::MOST);
    assert_eq!(next, 0);
}
