//! The `[[mouse.wheel]]` entries a bar cannot run: each is left out on its
//! own, as if the file did not have it, and said why.

use crate::Action;
use crate::config::{BarConfig, BarMouseConfig, BarScroll, WheelBinding, WidgetKind};

use super::{WheelDirection, WheelProblem, WidgetWheel};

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
