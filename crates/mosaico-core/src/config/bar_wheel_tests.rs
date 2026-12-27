use crate::config::BarConfig;

use super::*;

#[test]
fn the_wheel_is_bound_on_the_workspaces_media_and_layout_widgets_by_default() {
    // Act
    let config: BarConfig = toml::from_str("[mouse]\nenabled = true\n").unwrap();

    // Assert
    assert_eq!(
        config.mouse.wheel,
        [
            WheelBinding::new("workspaces", "up", "goto-workspace-prev"),
            WheelBinding::new("workspaces", "down", "goto-workspace-next"),
            WheelBinding::new("media", "up", "media-previous"),
            WheelBinding::new("media", "down", "media-next"),
            WheelBinding::new("layout", "up", "cycle-layout-prev"),
            WheelBinding::new("layout", "down", "cycle-layout"),
        ]
    );
    assert_eq!(config.mouse.wheel, WheelBinding::defaults());
}

#[test]
fn scroll_takes_widgets_as_a_value_and_it_is_the_default() {
    // Act
    let widgets: BarConfig = toml::from_str("[mouse]\nscroll = \"widgets\"\n").unwrap();
    let workspaces: BarConfig = toml::from_str("[mouse]\nscroll = \"workspaces\"\n").unwrap();
    let none: BarConfig = toml::from_str("[mouse]\nscroll = \"none\"\n").unwrap();
    let unset: BarConfig = toml::from_str("[mouse]\nenabled = true\n").unwrap();

    // Assert
    assert_eq!(widgets.mouse.scroll, BarScroll::Widgets);
    assert_eq!(workspaces.mouse.scroll, BarScroll::Workspaces);
    assert_eq!(none.mouse.scroll, BarScroll::None);
    assert_eq!(unset.mouse.scroll, BarScroll::Widgets);
    assert_eq!(BarScroll::default(), BarScroll::Widgets);
}

#[test]
fn a_file_written_from_the_old_template_loads_and_keeps_its_scroll() {
    // Arrange -- the old template has `scroll = "workspaces"` and no wheel
    // entries.
    let old = "[mouse]\nenabled = true\nscroll = \"workspaces\"\n";

    // Act
    let config: BarConfig = toml::from_str(old).unwrap();

    // Assert
    assert_eq!(config.mouse.scroll, BarScroll::Workspaces);
    assert_eq!(config.mouse.wheel, WheelBinding::defaults());
    assert_eq!(config.mouse.click, ClickBinding::defaults());
}

#[test]
fn the_new_default_scroll_is_written_as_widgets() {
    // Act
    let text = toml::to_string(&BarMouseConfig::default()).unwrap();

    // Assert
    assert!(text.contains("scroll = \"widgets\""), "{text}");
}

#[test]
fn the_wheel_entries_are_read_as_the_file_writes_them() {
    // Act
    let config: BarConfig = toml::from_str(
        r#"
        [[mouse.wheel]]
        widget = "clock"
        direction = "up"
        action = "retile"
    "#,
    )
    .unwrap();

    // Assert -- the entries take the place of the list of defaults, which
    // the bar merges them over.
    assert_eq!(
        config.mouse.wheel,
        [WheelBinding::new("clock", "up", "retile")]
    );
    assert_eq!(config.mouse.scroll, BarScroll::Widgets);
}

#[test]
fn a_wheel_entry_whose_value_is_not_text_makes_the_file_invalid() {
    // Act
    let result: Result<BarConfig, _> =
        toml::from_str("[[mouse.wheel]]\nwidget = \"clock\"\ndirection = 1\n");

    // Assert
    assert!(result.is_err());
}

#[test]
fn a_key_an_entry_leaves_out_is_missing_and_an_empty_one_is_kept() {
    // Act
    let config: BarConfig =
        toml::from_str("[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"\"\n").unwrap();

    // Assert -- and the entry writes back as it was read.
    let entry = &config.mouse.wheel[0];
    assert_eq!(entry.direction.as_deref(), Some(""));
    assert_eq!(entry.action, None);
    let text = toml::to_string(&config.mouse).unwrap();
    let again: BarMouseConfig = toml::from_str(&text).unwrap();
    assert_eq!(again, config.mouse);
}

#[test]
fn the_mouse_section_with_wheel_entries_round_trips_through_toml() {
    // Arrange
    let mut config = BarConfig::default();
    config.mouse.scroll = BarScroll::Widgets;
    config.mouse.wheel = vec![
        WheelBinding::new("layout", "down", "retile"),
        WheelBinding::new("clock", "up", WheelBinding::NONE),
    ];

    // Act
    let text = toml::to_string(&config).unwrap();
    let parsed: BarConfig = toml::from_str(&text).unwrap();

    // Assert
    assert_eq!(parsed.mouse, config.mouse);
}

#[test]
fn bindings_in_effect_apply_the_entries_over_the_defaults_and_none_removes_one() {
    // Arrange
    let entries = [
        WheelBinding::new("layout", "down", "retile"),
        WheelBinding::new("layout", "up", WheelBinding::NONE),
        WheelBinding::new("clock", "up", "toggle-pause"),
    ];

    // Act
    let rows = WheelBinding::effective(&entries);

    // Assert
    assert_eq!(
        rows,
        [
            WheelBinding::new("workspaces", "up", "goto-workspace-prev"),
            WheelBinding::new("workspaces", "down", "goto-workspace-next"),
            WheelBinding::new("media", "up", "media-previous"),
            WheelBinding::new("media", "down", "media-next"),
            WheelBinding::new("layout", "down", "retile"),
            WheelBinding::new("clock", "up", "toggle-pause"),
        ]
    );
}

#[test]
fn an_entry_that_leaves_a_key_out_is_skipped_by_the_bindings_in_effect() {
    // Arrange
    let entries = [WheelBinding {
        widget: Some("layout".into()),
        direction: Some("down".into()),
        action: None,
    }];

    // Act
    let rows = WheelBinding::effective(&entries);

    // Assert
    assert_eq!(rows, WheelBinding::defaults());
}

#[test]
fn the_entries_for_rows_are_what_differs_from_the_defaults_and_round_trip() {
    // Arrange
    let mut rows = WheelBinding::defaults();
    rows.push(WheelBinding::new("layout", "down", "retile"));
    rows.retain(|r| r.widget.as_deref() != Some("media"));

    // Act
    let entries = WheelBinding::entries_for(&rows);

    // Assert -- the layout row that replaces a default, and a removal for
    // each media default the rows lack.
    assert_eq!(
        entries,
        [
            WheelBinding::new("media", "up", WheelBinding::NONE),
            WheelBinding::new("media", "down", WheelBinding::NONE),
            WheelBinding::new("layout", "down", "retile"),
        ]
    );
    assert_eq!(WheelBinding::effective(&entries).len(), 4);
    assert!(WheelBinding::entries_for(&WheelBinding::defaults()).is_empty());
}

#[test]
fn of_two_rows_for_one_widget_and_direction_the_later_counts() {
    // Arrange
    let mut rows = WheelBinding::defaults();
    rows.push(WheelBinding::new("workspaces", "up", "retile"));

    // Act
    let entries = WheelBinding::entries_for(&rows);

    // Assert
    assert_eq!(entries, [WheelBinding::new("workspaces", "up", "retile")]);
}
