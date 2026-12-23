//! The wheel over a widget runs what the widget's kind binds it to, on the
//! bar's monitor, once for each whole notch.

use crate::Action;
use crate::action::Origin;
use crate::bar::fakes::FakeRenderer;
use crate::bar::fakes::layout::LABEL;

use super::super::tests::bar;
use super::support::{FIRST_ON_THE_RIGHT, bar_on, drawn_with, label, showing, turn_at};
use super::wheel_widget_support::{CLOCK, INSIDE_WORKSPACES, LAYOUT, MEDIA, drawn, drawn_states};

fn on(monitor: usize, action: Action) -> (Action, Origin) {
    (action, Origin::Bar(monitor))
}

#[test]
fn a_notch_down_over_the_layout_widget_cycles_the_layout_of_the_bars_monitor() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let second = bar_on(&renderer, 1);

    // Act
    let asked = turn_at(&mut manager, second, LAYOUT, &[1.0]);

    // Assert
    assert_eq!(asked, [on(1, Action::CycleLayout)]);
}

#[test]
fn a_notch_up_over_the_layout_widget_cycles_the_layout_back() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, LAYOUT, &[-1.0]);

    // Assert
    assert_eq!(asked, [on(0, Action::CycleLayoutPrev)]);
}

#[test]
fn a_notch_over_the_media_widget_skips_a_track_each_way() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let down = turn_at(&mut manager, first, MEDIA, &[1.0]);
    let up = turn_at(&mut manager, first, MEDIA, &[-1.0]);

    // Assert
    assert_eq!(down, [on(0, Action::MediaNext)]);
    assert_eq!(up, [on(0, Action::MediaPrevious)]);
}

#[test]
fn a_notch_over_a_workspace_label_goes_to_the_workspace_after_or_before() {
    // Arrange -- the bars show workspaces 3 and 6.
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[2, 5], &renderer);
    let second = bar_on(&renderer, 1);

    // Act
    let down = turn_at(&mut manager, second, label(0), &[1.0]);
    let up = turn_at(&mut manager, second, label(7), &[-1.0]);

    // Assert -- one switch to a workspace number, stepping from the
    // workspace the bar shows.
    assert_eq!(down, [on(1, Action::GoToWorkspace(7))]);
    assert_eq!(up, [on(1, Action::GoToWorkspace(5))]);
}

#[test]
fn the_workspaces_widget_takes_the_wheel_between_its_labels_too() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let at_the_edge = turn_at(&mut manager, first, INSIDE_WORKSPACES, &[1.0]);
    let in_a_gap = turn_at(&mut manager, first, label(1) + LABEL / 2 + 2, &[1.0]);

    // Assert
    assert_eq!(at_the_edge, [on(0, Action::GoToWorkspace(2))]);
    assert_eq!(in_a_gap, [on(0, Action::GoToWorkspace(2))]);
}

#[test]
fn the_workspaces_widget_takes_the_wheel_on_the_right_too() {
    // Arrange -- on the right it is a pill, with no labels.
    let renderer = FakeRenderer::default();
    let config = bar("left = []\nright = [{ type = \"workspaces\" }]");
    let mut manager = drawn_with(config, &showing(&[3, 3]), &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, FIRST_ON_THE_RIGHT, &[1.0]);

    // Assert
    assert_eq!(asked, [on(0, Action::GoToWorkspace(5))]);
}

#[test]
fn over_a_widget_with_no_binding_the_wheel_does_nothing() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, CLOCK, &[1.0, -1.0, 3.0]);

    // Assert
    assert_eq!(asked, []);
}

#[test]
fn over_a_widget_with_a_binding_for_one_direction_only_the_other_does_nothing() {
    // Arrange
    let extra = "[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"retile\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let down = turn_at(&mut manager, first, CLOCK, &[1.0]);
    let up = turn_at(&mut manager, first, CLOCK, &[-1.0]);

    // Assert
    assert_eq!(down, []);
    assert_eq!(up, [on(0, Action::Retile)]);
}

#[test]
fn over_the_empty_bar_the_wheel_does_nothing() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act -- 5 is left of the first widget, and 1000 is between the
    // widgets on the left and the one on the right.
    let edge = turn_at(&mut manager, first, 5, &[1.0, -1.0]);
    let middle = turn_at(&mut manager, first, 1000, &[1.0, -1.0]);

    // Assert
    assert_eq!(edge, []);
    assert_eq!(middle, []);
}

#[test]
fn several_notches_in_one_report_ask_for_the_action_once_for_each() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let down = turn_at(&mut manager, first, LAYOUT, &[3.0]);
    let up = turn_at(&mut manager, first, MEDIA, &[-2.0]);

    // Assert
    assert_eq!(down, [on(0, Action::CycleLayout); 3]);
    assert_eq!(up, [on(0, Action::MediaPrevious); 2]);
}

#[test]
fn several_notches_over_the_workspaces_widget_make_one_switch_that_many_steps_on() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("", &[1, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, label(3), &[3.0]);

    // Assert -- from 2 to 5, as the bar-wide wheel does.
    assert_eq!(asked, [on(0, Action::GoToWorkspace(5))]);
}

#[test]
fn the_workspaces_widget_honours_wrap_and_stops_at_the_ends_without_it() {
    // Arrange -- monitor 0 wraps, monitor 1 does not, both on the last.
    let renderer = FakeRenderer::default();
    let mut states = showing(&[7, 7]);
    states[0].wrap = true;
    let mut manager = drawn_states("", &states, &renderer);
    let (first, second) = (bar_on(&renderer, 0), bar_on(&renderer, 1));

    // Act
    let wraps = turn_at(&mut manager, first, label(0), &[1.0]);
    let stops = turn_at(&mut manager, second, label(0), &[1.0]);

    // Assert
    assert_eq!(wraps, [on(0, Action::GoToWorkspace(1))]);
    assert_eq!(stops, []);
}
