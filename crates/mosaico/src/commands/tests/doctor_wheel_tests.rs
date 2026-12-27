use mosaico_core::config::WheelBinding;

use super::*;
use crate::commands::test_support::Harness;

/// What doctor says about the wheel of a `bar.toml` holding `contents`.
fn said(test: &str, contents: &str) -> Vec<String> {
    let h = Harness::new(test);
    std::fs::create_dir_all(h.config.dir()).unwrap();
    std::fs::write(h.config.bar_path(), contents).unwrap();
    let lines = bar_wheel_lines(&h.config);
    let _ = std::fs::remove_dir_all(h.config.dir());
    lines
}

/// The line that the bar has `count` wheel bindings.
fn has(count: usize) -> String {
    format!("  {OK} The bar has {count} wheel binding(s)")
}

/// The line that the bar leaves out the entry with `keys`, for `why`.
fn left_out(keys: &str, why: &str) -> String {
    format!("  {FAIL} bar.toml: [[mouse.wheel]] with {keys} is ignored: {why}")
}

#[test]
fn the_default_bar_has_six_wheel_bindings() {
    // Act
    let lines = wheel_lines(&BarConfig::default());

    // Assert
    assert_eq!(lines, [has(6)]);
}

#[test]
fn the_count_is_of_the_bindings_the_bar_has_not_of_the_entries() {
    // Act
    let added = said(
        "doctor-wheel-added",
        "[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"retile\"\n",
    );
    let empty = said("doctor-wheel-empty", "[mouse]\nwheel = []\n");
    let removed = said(
        "doctor-wheel-removed",
        "[[mouse.wheel]]\nwidget = \"layout\"\ndirection = \"up\"\naction = \"none\"\n",
    );

    // Assert
    assert_eq!(added, [has(7)]);
    assert_eq!(empty, [has(6)]);
    assert_eq!(removed, [has(5)]);
}

#[test]
fn a_bar_that_takes_no_wheel_actions_says_why() {
    // Act
    let bar_off = said("doctor-wheel-off", "enabled = false\n");
    let mouse_off = said("doctor-wheel-mouse-off", "[mouse]\nenabled = false\n");
    let none = said("doctor-wheel-none", "[mouse]\nscroll = \"none\"\n");
    let workspaces = said(
        "doctor-wheel-workspaces",
        "[mouse]\nscroll = \"workspaces\"\n",
    );

    // Assert
    let no_wheel = |why: &str| format!("  {OK} The bar takes no wheel actions: {why}");
    assert_eq!(bar_off, [no_wheel("it is off (enabled = false)")]);
    assert_eq!(mouse_off, [no_wheel("[mouse] enabled = false")]);
    assert_eq!(none, [no_wheel("[mouse] scroll = \"none\"")]);
    assert_eq!(
        workspaces,
        [format!(
            "  {OK} The wheel switches workspaces anywhere on the bar: \
             [mouse] scroll = \"workspaces\", so the [[mouse.wheel]] entries do not apply"
        )]
    );
}

#[test]
fn each_entry_the_bar_leaves_out_is_named_with_why() {
    // Arrange -- the second entry runs.
    let mut bar = BarConfig::default();
    bar.mouse.wheel = vec![
        WheelBinding::new("layout", "down", "close-focused"),
        WheelBinding::new("clock", "up", "retile"),
        WheelBinding::new("radio", "up", "retile"),
        WheelBinding::new("date", "left", "retile"),
        WheelBinding::new("date", "up", "fly"),
    ];

    // Act
    let lines = wheel_lines(&bar);

    // Assert
    let entry = |widget: &str, direction: &str, action: &str| {
        format!("widget = \"{widget}\", direction = \"{direction}\" and action = \"{action}\"")
    };
    let focused = "the action is about the focused window, which can be on another \
                   monitor than the bar; the wheel may only run an action on a monitor or \
                   the whole daemon";
    assert_eq!(
        lines,
        [
            has(7),
            left_out(&entry("layout", "down", "close-focused"), focused),
            left_out(&entry("radio", "up", "retile"), "no widget has that type"),
            left_out(
                &entry("date", "left", "retile"),
                "the direction is not up or down"
            ),
            left_out(&entry("date", "up", "fly"), "unknown action: fly"),
        ]
    );
}

#[test]
fn an_entry_with_a_key_left_out_is_named_with_the_keys_it_has() {
    // Act
    let lines = said(
        "doctor-wheel-key",
        "[[mouse.wheel]]\nwidget = \"date\"\naction = \"retile\"\n",
    );

    // Assert
    let keys = "widget = \"date\" and action = \"retile\"";
    assert_eq!(lines, [has(6), left_out(keys, "it has no direction")]);
}

#[test]
fn a_bar_toml_that_does_not_load_or_is_missing_gets_no_wheel_line() {
    // Arrange
    let h = Harness::new("doctor-wheel-missing");

    // Act
    let invalid = said("doctor-wheel-invalid", "height = = 40\n");
    let missing = bar_wheel_lines(&h.config);

    // Assert
    assert!(invalid.is_empty() && missing.is_empty());
}
