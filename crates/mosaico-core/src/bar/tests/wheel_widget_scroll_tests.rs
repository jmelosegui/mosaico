//! Which turns of the wheel over a bar the widgets take: `scroll`, the
//! mouse being off, a bar the tiler had no state for, and the
//! `[[mouse.wheel]]` entries.

use crate::Action;
use crate::action::Origin;
use crate::bar::BarState;
use crate::bar::fakes::FakeRenderer;

use super::support::{bar_on, drawn_playing, showing, turn_at};
use super::wheel_widget_support::{CLOCK, LAYOUT, MEDIA, drawn, drawn_states, widgets};

fn on(monitor: usize, action: Action) -> (Action, Origin) {
    (action, Origin::Bar(monitor))
}

#[test]
fn with_scroll_workspaces_the_wheel_switches_workspaces_anywhere_on_the_bar() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("[mouse]\nscroll = \"workspaces\"\n", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act -- over the layout widget, a clock, the media widget and the
    // empty bar.
    let asked: Vec<_> = [LAYOUT, CLOCK, MEDIA, 5, 1000]
        .into_iter()
        .map(|x| turn_at(&mut manager, first, x, &[1.0]))
        .collect();

    // Assert
    let switch = vec![on(0, Action::GoToWorkspace(2))];
    assert_eq!(asked, vec![switch; 5]);
}

#[test]
fn with_scroll_workspaces_one_report_of_several_notches_makes_one_switch() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("[mouse]\nscroll = \"workspaces\"\n", &[1, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, LAYOUT, &[3.0]);

    // Assert
    assert_eq!(asked, [on(0, Action::GoToWorkspace(5))]);
}

#[test]
fn with_scroll_workspaces_the_wheel_entries_are_not_used() {
    // Arrange
    let extra = "[mouse]\nscroll = \"workspaces\"\n\n[[mouse.wheel]]\nwidget = \"layout\"\n\
                 direction = \"down\"\naction = \"retile\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, LAYOUT, &[1.0]);

    // Assert
    assert_eq!(asked, [on(0, Action::GoToWorkspace(2))]);
}

#[test]
fn with_scroll_none_the_wheel_does_nothing_over_any_widget() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("[mouse]\nscroll = \"none\"\n", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked: Vec<_> = [LAYOUT, MEDIA, 5]
        .into_iter()
        .map(|x| turn_at(&mut manager, first, x, &[1.0, -1.0]))
        .collect();

    // Assert
    assert_eq!(asked, vec![vec![]; 3]);
}

#[test]
fn with_the_mouse_off_the_wheel_does_nothing() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn("[mouse]\nenabled = false\n", &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, LAYOUT, &[1.0, -1.0]);

    // Assert
    assert_eq!(asked, []);
}

#[test]
fn a_bar_the_tiler_had_no_state_for_asks_for_nothing() {
    // Arrange -- only monitor 0 has a state, so monitor 1's bar has none.
    let renderer = FakeRenderer::default();
    let states = [BarState::default()];
    let mut manager = drawn_states("", &states, &renderer);
    let (first, second) = (bar_on(&renderer, 0), bar_on(&renderer, 1));

    // Act
    let tiled = turn_at(&mut manager, first, LAYOUT, &[1.0]);
    let untiled = turn_at(&mut manager, second, LAYOUT, &[1.0]);

    // Assert
    assert_eq!(tiled, [on(0, Action::CycleLayout)]);
    assert_eq!(untiled, []);
}

#[test]
fn an_entry_replaces_the_default_of_its_widget_and_direction() {
    // Arrange
    let extra = "[[mouse.wheel]]\nwidget = \"layout\"\ndirection = \"down\"\naction = \"retile\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let down = turn_at(&mut manager, first, LAYOUT, &[1.0]);
    let up = turn_at(&mut manager, first, LAYOUT, &[-1.0]);

    // Assert -- the other direction keeps its default.
    assert_eq!(down, [on(0, Action::Retile)]);
    assert_eq!(up, [on(0, Action::CycleLayoutPrev)]);
}

#[test]
fn an_entry_can_bind_a_widget_the_wheel_does_nothing_on_by_default() {
    // Arrange
    let extra =
        "[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"toggle-pause\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, CLOCK, &[-2.0]);

    // Assert
    assert_eq!(asked, [on(0, Action::TogglePause); 2]);
}

#[test]
fn an_entry_with_the_action_none_removes_a_default() {
    // Arrange
    let extra = "[[mouse.wheel]]\nwidget = \"media\"\ndirection = \"up\"\naction = \"none\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let up = turn_at(&mut manager, first, MEDIA, &[-1.0]);
    let down = turn_at(&mut manager, first, MEDIA, &[1.0]);

    // Assert
    assert_eq!(up, []);
    assert_eq!(down, [on(0, Action::MediaNext)]);
}

#[test]
fn an_entry_the_bar_rejects_leaves_the_default_in_place() {
    // Arrange -- close-focused acts on a window, which a bar may not ask for.
    let extra = "[[mouse.wheel]]\nwidget = \"layout\"\ndirection = \"down\"\n\
                 action = \"close-focused\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[0, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let asked = turn_at(&mut manager, first, LAYOUT, &[1.0]);

    // Assert
    assert_eq!(asked, [on(0, Action::CycleLayout)]);
}

#[test]
fn a_workspace_switch_bound_to_another_widget_steps_from_the_workspace_the_bar_shows() {
    // Arrange -- down over the layout widget goes to the workspace after
    // and up goes to the one after too, 3 notches on.
    let extra = "[[mouse.wheel]]\nwidget = \"layout\"\ndirection = \"down\"\n\
                 action = \"goto-workspace-next\"\n\n[[mouse.wheel]]\nwidget = \"layout\"\n\
                 direction = \"up\"\naction = \"goto-workspace-next\"\n";
    let renderer = FakeRenderer::default();
    let mut manager = drawn(extra, &[2, 0], &renderer);
    let first = bar_on(&renderer, 0);

    // Act
    let down = turn_at(&mut manager, first, LAYOUT, &[3.0]);
    let up = turn_at(&mut manager, first, LAYOUT, &[-1.0]);

    // Assert -- one switch from workspace 3 to 6, and then from 3 to 4.
    assert_eq!(down, [on(0, Action::GoToWorkspace(6))]);
    assert_eq!(up, [on(0, Action::GoToWorkspace(4))]);
}

#[test]
fn the_wheel_asks_for_the_actions_of_each_bar_on_its_own_monitor() {
    // Arrange
    let renderer = FakeRenderer::default();
    let mut manager = drawn_playing(widgets(""), &showing(&[0, 0]), &renderer);
    let (first, second) = (bar_on(&renderer, 0), bar_on(&renderer, 1));

    // Act
    let one = turn_at(&mut manager, first, MEDIA, &[1.0]);
    let two = turn_at(&mut manager, second, MEDIA, &[1.0]);

    // Assert
    assert_eq!(one, [on(0, Action::MediaNext)]);
    assert_eq!(two, [on(1, Action::MediaNext)]);
}
