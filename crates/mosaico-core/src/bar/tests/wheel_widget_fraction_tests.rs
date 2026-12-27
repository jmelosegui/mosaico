//! The fraction of a notch the wheel turned over a widget adds up there,
//! and is dropped when the wheel leaves the widget.

use std::time::Instant;

use crate::Action;
use crate::action::Origin;
use crate::bar::fakes::FakeRenderer;
use crate::bar::{Button, PointerEvent};

use super::support::{bar_on, click, label, press, turn_at};
use super::wheel_widget_support::{CLOCK, INSIDE_WORKSPACES, LAYOUT, MEDIA, OTHER_CLOCK, drawn};

const RETILE: &str =
    "[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"down\"\naction = \"retile\"\n";

fn on(monitor: usize, action: Action) -> (Action, Origin) {
    (action, Origin::Bar(monitor))
}

#[test]
fn fractions_over_one_widget_add_up_to_a_step() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let early = turn_at(&mut manager, first, LAYOUT, &[0.3, 0.4]);
    let asked = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert -- 1.2 notches is one step, and 0.2 is left over.
    assert_eq!(early, []);
    assert_eq!(asked, [on(0, Action::CycleLayout)]);
    assert_eq!(
        turn_at(&mut manager, first, LAYOUT, &[0.8]),
        [on(0, Action::CycleLayout)]
    );
}

#[test]
fn the_fraction_is_dropped_on_moving_to_another_widget() {
    // Arrange -- half a notch over the layout widget.
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Act -- half over the media widget does not make a step with it, and
    // going back to the layout widget finds nothing left of its half.
    let media = turn_at(&mut manager, first, MEDIA, &[0.5]);
    let layout = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(media, []);
    assert_eq!(layout, []);
}

#[test]
fn two_widgets_of_one_kind_at_different_places_do_not_share_a_fraction() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn(RETILE, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, CLOCK, &[0.5]);

    // Act
    let other = turn_at(&mut manager, first, OTHER_CLOCK, &[0.5]);
    let again = turn_at(&mut manager, first, OTHER_CLOCK, &[0.5]);

    // Assert -- the second half made nothing with the first clock's half,
    // and two halves over the second clock make a step.
    assert_eq!(other, []);
    assert_eq!(again, [on(0, Action::Retile)]);
}

#[test]
fn the_labels_and_the_container_around_them_are_one_widget() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, label(1), &[0.5]);
    turn_at(&mut manager, first, label(5), &[0.25]);

    // Act -- over the edge of the widget, off any label.
    let asked = turn_at(&mut manager, first, INSIDE_WORKSPACES, &[0.25]);

    // Assert
    assert_eq!(asked, [on(0, Action::GoToWorkspace(2))]);
}

#[test]
fn the_fraction_is_dropped_when_the_wheel_goes_over_no_widget() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Act -- over the empty bar, then back over the widget.
    turn_at(&mut manager, first, 1000, &[0.1]);
    let asked = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(asked, []);
}

#[test]
fn the_fraction_is_dropped_when_the_pointer_leaves_the_bar() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Act
    manager.pointer(first, PointerEvent::Leave, Instant::now());
    let asked = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(asked, []);
}

#[test]
fn the_fraction_is_dropped_by_a_press_on_the_bar() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Act -- a press of the middle button on the widget asks for nothing
    // until it is released, but the fraction goes at once.
    manager.pointer(first, press(Button::Middle, LAYOUT), Instant::now());
    let asked = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(asked, []);
}

#[test]
fn a_click_on_a_label_drops_the_fraction_left_over_a_widget() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Act
    click(&mut manager, first, label(2), label(2));
    let asked = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(asked, []);
}

#[test]
fn a_turn_the_other_way_drops_the_fraction_left() {
    // Arrange -- half a notch down.
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);
    turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Act -- half back up makes nothing, and neither does half down.
    let up = turn_at(&mut manager, first, LAYOUT, &[-0.5]);
    let down = turn_at(&mut manager, first, LAYOUT, &[0.5]);
    let more = turn_at(&mut manager, first, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(up, []);
    assert_eq!(down, []);
    assert_eq!(more, [on(0, Action::CycleLayout)]);
}

#[test]
fn a_step_in_each_direction_over_one_widget_asks_for_each_action() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, LAYOUT, &[1.0, -1.0]);

    // Assert
    assert_eq!(
        asked,
        [on(0, Action::CycleLayout), on(0, Action::CycleLayoutPrev)]
    );
}

#[test]
fn each_bar_adds_up_its_own_fractions() {
    // Arrange -- half a notch over the layout widget of each bar.
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let (first, second) = (bar_on(&renderer, 0), bar_on(&renderer, 1));
    turn_at(&mut manager, first, LAYOUT, &[0.5]);
    turn_at(&mut manager, second, LAYOUT, &[0.5]);

    // Act
    let asked = turn_at(&mut manager, second, LAYOUT, &[0.5]);

    // Assert
    assert_eq!(asked, [on(1, Action::CycleLayout)]);
}
