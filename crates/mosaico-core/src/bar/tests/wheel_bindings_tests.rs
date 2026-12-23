//! What the wheel runs on each kind of widget by default, with the mouse
//! off, and with `[[mouse.wheel]]` entries over the defaults.

use crate::Action;
use crate::config::{BarConfig, BarMouseConfig, BarScroll, WheelBinding, WidgetKind};

use super::{WheelDirection, WheelProblem, WidgetClicks, WidgetWheel};

/// The `[mouse]` section of a `bar.toml` holding `toml`.
fn mouse(toml: &str) -> BarMouseConfig {
    let config: BarConfig = toml::from_str(toml).expect("a valid bar.toml");
    config.mouse
}

/// The `[mouse]` section with `entries` as its `[[mouse.wheel]]`.
fn with(entries: &[WheelBinding]) -> BarMouseConfig {
    BarMouseConfig {
        wheel: entries.to_vec(),
        ..BarMouseConfig::default()
    }
}

/// Why the bar leaves out each of the entries of `mouse` it leaves out.
fn problems(mouse: &BarMouseConfig) -> Vec<WheelProblem> {
    let rejected = WidgetWheel::rejected(mouse);
    rejected.into_iter().map(|r| r.problem).collect()
}

#[test]
fn by_default_the_workspaces_widget_steps_through_the_workspaces() {
    // Act
    let wheel = WidgetWheel::new(&BarMouseConfig::default());

    // Assert
    let workspaces = |direction| wheel.action(WidgetKind::Workspaces, direction);
    assert_eq!(
        workspaces(WheelDirection::Up),
        Some(Action::GoToWorkspacePrev)
    );
    assert_eq!(
        workspaces(WheelDirection::Down),
        Some(Action::GoToWorkspaceNext)
    );
}

#[test]
fn by_default_the_media_widget_skips_tracks_and_the_layout_widget_cycles_layouts() {
    // Act
    let wheel = WidgetWheel::new(&BarMouseConfig::default());

    // Assert
    let action = |kind, direction| wheel.action(kind, direction);
    assert_eq!(
        action(WidgetKind::Media, WheelDirection::Up),
        Some(Action::MediaPrevious)
    );
    assert_eq!(
        action(WidgetKind::Media, WheelDirection::Down),
        Some(Action::MediaNext)
    );
    assert_eq!(
        action(WidgetKind::Layout, WheelDirection::Up),
        Some(Action::CycleLayoutPrev)
    );
    assert_eq!(
        action(WidgetKind::Layout, WheelDirection::Down),
        Some(Action::CycleLayout)
    );
}

#[test]
fn by_default_no_other_widget_takes_the_wheel() {
    // Act
    let wheel = WidgetWheel::new(&BarMouseConfig::default());

    // Assert
    let bound: Vec<WidgetKind> = WidgetKind::ALL
        .into_iter()
        .filter(|&kind| {
            [WheelDirection::Up, WheelDirection::Down]
                .into_iter()
                .any(|direction| wheel.action(kind, direction).is_some())
        })
        .collect();
    assert_eq!(
        bound,
        [
            WidgetKind::Workspaces,
            WidgetKind::Layout,
            WidgetKind::Media
        ]
    );
    assert_eq!(wheel.len(), 6);
}

#[test]
fn the_defaults_are_all_bindings_a_bar_can_run() {
    // Act
    let rejected = WidgetWheel::rejected(&BarMouseConfig::default());

    // Assert
    assert_eq!(rejected, []);
}

#[test]
fn a_file_without_wheel_entries_has_the_defaults() {
    // Act
    let mouse = mouse("[mouse]\nenabled = true\n");

    // Assert
    let defaults = WidgetWheel::new(&BarMouseConfig::default());
    assert_eq!(WidgetWheel::new(&mouse), defaults);
}

#[test]
fn the_bindings_only_apply_with_scroll_widgets() {
    // Act
    let workspaces = WidgetWheel::new(&mouse("[mouse]\nscroll = \"workspaces\"\n"));
    let none = WidgetWheel::new(&mouse("[mouse]\nscroll = \"none\"\n"));
    let widgets = WidgetWheel::new(&mouse("[mouse]\nscroll = \"widgets\"\n"));

    // Assert
    assert!(workspaces.is_empty());
    assert!(none.is_empty());
    assert!(!widgets.is_empty());
    assert_eq!(mouse("").scroll, BarScroll::Widgets);
}

#[test]
fn with_the_mouse_off_the_wheel_runs_nothing() {
    // Act
    let wheel = WidgetWheel::new(&mouse("[mouse]\nenabled = false\n"));

    // Assert
    assert!(wheel.is_empty());
    assert_eq!(wheel.action(WidgetKind::Layout, WheelDirection::Down), None);
}

#[test]
fn an_entry_for_the_same_widget_and_direction_replaces_the_default() {
    // Arrange
    let mouse = mouse(
        r#"
        [[mouse.wheel]]
        widget = "layout"
        direction = "down"
        action = "retile"
    "#,
    );

    // Act
    let wheel = WidgetWheel::new(&mouse);

    // Assert -- the other defaults stay.
    let layout = |direction| wheel.action(WidgetKind::Layout, direction);
    assert_eq!(layout(WheelDirection::Down), Some(Action::Retile));
    assert_eq!(layout(WheelDirection::Up), Some(Action::CycleLayoutPrev));
    assert_eq!(
        wheel.action(WidgetKind::Media, WheelDirection::Down),
        Some(Action::MediaNext)
    );
}

#[test]
fn an_entry_for_another_widget_adds_a_binding() {
    // Arrange
    let mouse = with(&[WheelBinding::new("clock", "up", "toggle-pause")]);

    // Act
    let wheel = WidgetWheel::new(&mouse);

    // Assert
    assert_eq!(
        wheel.action(WidgetKind::Clock, WheelDirection::Up),
        Some(Action::TogglePause)
    );
    assert_eq!(wheel.action(WidgetKind::Clock, WheelDirection::Down), None);
    assert_eq!(wheel.len(), 7);
}

#[test]
fn an_entry_with_the_action_none_removes_a_binding() {
    // Arrange
    let mouse = with(&[WheelBinding::new("layout", "up", WheelBinding::NONE)]);

    // Act
    let wheel = WidgetWheel::new(&mouse);

    // Assert
    assert_eq!(wheel.action(WidgetKind::Layout, WheelDirection::Up), None);
    assert_eq!(
        wheel.action(WidgetKind::Layout, WheelDirection::Down),
        Some(Action::CycleLayout)
    );
    assert_eq!(WidgetWheel::rejected(&mouse), []);
}

#[test]
fn of_two_entries_for_one_widget_and_direction_the_later_wins() {
    // Arrange
    let mouse = with(&[
        WheelBinding::new("clock", "down", "retile"),
        WheelBinding::new("clock", "down", "toggle-pause"),
    ]);

    // Act
    let wheel = WidgetWheel::new(&mouse);

    // Assert
    assert_eq!(
        wheel.action(WidgetKind::Clock, WheelDirection::Down),
        Some(Action::TogglePause)
    );
}

#[test]
fn a_direction_is_up_or_down_and_nothing_else() {
    // Act / Assert
    assert_eq!("up".parse(), Ok(WheelDirection::Up));
    assert_eq!("down".parse(), Ok(WheelDirection::Down));
    assert!("left".parse::<WheelDirection>().is_err());
    assert!("".parse::<WheelDirection>().is_err());
    assert!("Up".parse::<WheelDirection>().is_err());
}

#[test]
fn the_actions_offered_for_the_wheel_are_those_offered_for_a_click() {
    // Act
    let actions = WidgetWheel::actions();

    // Assert
    assert_eq!(actions, WidgetClicks::actions());
    assert!(actions.contains(&Action::CycleLayoutPrev));
    for action in actions {
        let binding = WheelBinding::new("layout", "down", &action.to_string());
        assert!(WidgetWheel::rejected(&with(&[binding])).is_empty());
    }
}

#[test]
fn an_entry_naming_a_widget_that_does_not_exist_is_left_out() {
    // Arrange
    let mouse = with(&[
        WheelBinding::new("volume", "up", "retile"),
        WheelBinding::new("clock", "up", "retile"),
    ]);

    // Act
    let wheel = WidgetWheel::new(&mouse);

    // Assert -- the entry after it still applies.
    assert_eq!(problems(&mouse), [WheelProblem::UnknownWidget]);
    assert_eq!(
        wheel.action(WidgetKind::Clock, WheelDirection::Up),
        Some(Action::Retile)
    );
}

#[test]
fn an_entry_naming_an_unknown_direction_or_action_is_left_out() {
    // Arrange
    let mouse = with(&[
        WheelBinding::new("clock", "left", "retile"),
        WheelBinding::new("clock", "up", "fly"),
        WheelBinding::new("clock", "down", "goto-workspace-9"),
    ]);

    // Act
    let problems = problems(&mouse);

    // Assert
    assert_eq!(
        problems,
        [
            WheelProblem::UnknownDirection,
            WheelProblem::UnknownAction("unknown action: fly".into()),
            WheelProblem::UnknownAction("workspace must be 1-8, got 9".into()),
        ]
    );
    assert_eq!(WidgetWheel::new(&mouse).len(), 6);
}

#[test]
fn an_entry_with_a_key_missing_or_empty_is_left_out_and_the_file_still_loads() {
    // Arrange
    let toml = "[[mouse.wheel]]\nwidget = \"clock\"\naction = \"retile\"\n\n\
                [[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"\"\naction = \"retile\"\n";

    // Act
    let config: BarConfig = toml::from_str(toml).unwrap();

    // Assert
    assert_eq!(
        problems(&config.mouse),
        [
            WheelProblem::Missing(vec!["direction"]),
            WheelProblem::Empty("direction"),
        ]
    );
}

#[test]
fn an_action_about_the_focused_window_is_rejected_and_the_default_stays() {
    // Arrange -- each would act on a window of another monitor when the
    // wheel turns over the bar of one.
    let names = [
        "close-focused",
        "minimize-focused",
        "send-to-workspace-2",
        "focus-left",
        "move-right",
    ];

    // Act / Assert
    for name in names {
        let mouse = with(&[WheelBinding::new("layout", "down", name)]);
        assert_eq!(problems(&mouse), [WheelProblem::FocusedWindow], "{name}");
        let layout = WidgetWheel::new(&mouse).action(WidgetKind::Layout, WheelDirection::Down);
        assert_eq!(layout, Some(Action::CycleLayout), "{name}");
    }
}

#[test]
fn a_rejected_entry_reads_as_the_file_writes_it_with_the_reason() {
    // Arrange
    let mouse = with(&[WheelBinding::new("layout", "down", "close-focused")]);

    // Act
    let text = WidgetWheel::rejected(&mouse)[0].to_string();

    // Assert
    assert!(
        text.starts_with(
            "[[mouse.wheel]] with widget = \"layout\", direction = \"down\" and \
             action = \"close-focused\" is ignored: the action is about the focused window"
        ),
        "{text}"
    );
}

#[test]
fn the_entries_left_out_come_in_the_order_the_file_lists_them_even_with_scroll_none() {
    // Arrange
    let mouse = BarMouseConfig {
        scroll: BarScroll::None,
        wheel: vec![
            WheelBinding::new("clock", "up", "close-focused"),
            WheelBinding::new("date", "up", "retile"),
            WheelBinding::new("radio", "up", "retile"),
        ],
        ..BarMouseConfig::default()
    };

    // Act
    let rejected = WidgetWheel::rejected(&mouse);

    // Assert
    let widgets: Vec<&str> = rejected
        .iter()
        .filter_map(|r| r.binding.widget.as_deref())
        .collect();
    assert_eq!(widgets, ["clock", "radio"]);
}
