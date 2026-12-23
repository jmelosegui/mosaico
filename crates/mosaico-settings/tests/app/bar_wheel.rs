//! The wheel actions table of the Bar page's Mouse tab.

use crate::bar::bar_file;
use crate::support::*;

const HINT: &str = "Wheel actions apply when scrolling acts on the widget under the pointer.";
const WIDGETS: &str = "Act on the widget under the pointer";

/// A window on the Mouse tab of the Bar page for a `bar.toml` holding `text`.
fn mouse_tab(test: &str, text: &str) -> (Harness<'static, SettingsApp>, PathBuf) {
    let (store, path) = bar_file(test, text);
    let mut h = window(store, DaemonState::Stopped, &SignIn::default());
    open(&mut h, "Bar");
    h.get_all_by_role_and_label(Role::Tab, "Mouse")
        .last()
        .unwrap()
        .click();
    h.run();
    (h, path)
}

fn is_disabled(h: &Harness<'static, SettingsApp>, role: Role, label: &str) -> bool {
    h.get_by_role_and_label(role, label)
        .accesskit_node()
        .is_disabled()
}

fn show_add(h: &mut Harness<'static, SettingsApp>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).scroll_to_me();
    h.run();
}

#[test]
fn a_wheel_action_can_be_added_and_removed() {
    // Arrange
    let (mut h, path) = mouse_tab("bar-wheel-add", "height = 40\n");
    show_add(&mut h, "Add wheel action");

    // Act
    click(&mut h, Role::Button, "Add wheel action");
    h.get_by_label("1 unsaved change");
    click(&mut h, Role::Button, "Remove wheel action 7");
    assert!(h.query_by_label("1 unsaved change").is_none());
    show_add(&mut h, "Add wheel action");
    click(&mut h, Role::Button, "Add wheel action");
    click(&mut h, Role::Button, "Apply");

    // Assert
    h.get_by_label("Changes saved");
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.contains("[[mouse.wheel]]"), "{written}");
    assert!(written.contains("direction = \"up\""), "{written}");
}

#[test]
fn removing_a_default_wheel_action_writes_none_for_it() {
    // Arrange
    let (mut h, path) = mouse_tab("bar-wheel-remove", "height = 40\n");
    show_add(&mut h, "Add wheel action");

    // Act
    click(&mut h, Role::Button, "Remove wheel action 3");
    click(&mut h, Role::Button, "Apply");

    // Assert
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.contains("widget = \"media\""), "{written}");
    assert!(written.contains("action = \"none\""), "{written}");
}

#[test]
fn the_wheel_table_has_a_direction_where_the_click_table_has_a_button() {
    // Arrange
    let (mut h, _) = mouse_tab("bar-wheel-columns", "height = 40\n");
    show_add(&mut h, "Add wheel action");

    // Assert
    h.get_by_role_and_label(Role::ComboBox, "Direction of wheel action 1");
    h.get_by_role_and_label(Role::ComboBox, "Widget of wheel action 1");
    h.get_by_role_and_label(Role::ComboBox, "Action of wheel action 1");
    h.get_by_role_and_label(Role::ComboBox, "Button of click 1");
    assert!(h.query_by_label("Direction").is_some());
    assert!(h.query_by_label("Button").is_some());
}

#[test]
fn the_wheel_table_is_disabled_unless_scrolling_acts_on_the_widgets() {
    // Arrange -- the file scrolls through the workspaces.
    let (mut h, _) = mouse_tab("bar-wheel-disabled", "[mouse]\nscroll = \"workspaces\"\n");
    show_add(&mut h, "Add wheel action");

    // Assert -- the table and its button are off, with the hint, and the
    // click table is not.
    h.get_by_label(HINT);
    assert!(is_disabled(&h, Role::Button, "Add wheel action"));
    assert!(is_disabled(&h, Role::ComboBox, "Action of wheel action 1"));
    assert!(!is_disabled(&h, Role::Button, "Add click action"));
    assert!(!is_disabled(&h, Role::ComboBox, "Action of click 1"));
}

#[test]
fn the_wheel_table_is_disabled_with_scrolling_off_and_follows_the_edit_not_the_file() {
    // Arrange -- the file acts on the widgets, so the table is on.
    let (mut h, _) = mouse_tab("bar-wheel-edit", "height = 40\n");
    show_add(&mut h, "Add wheel action");
    assert!(!is_disabled(&h, Role::Button, "Add wheel action"));
    assert!(h.query_by_label(HINT).is_none());

    // Act -- the setting is changed, not saved.
    h.get_by_role_and_label(Role::ComboBox, "Scrolling")
        .scroll_to_me();
    h.run();
    click(&mut h, Role::ComboBox, "Scrolling");
    h.get_by_label("Do nothing").click();
    h.run();
    show_add(&mut h, "Add wheel action");

    // Assert
    h.get_by_label(HINT);
    assert!(is_disabled(&h, Role::Button, "Add wheel action"));
}

#[test]
fn the_wheel_table_is_editable_again_when_scrolling_is_switched_back() {
    // Arrange
    let (mut h, _) = mouse_tab("bar-wheel-back", "[mouse]\nscroll = \"none\"\n");
    show_add(&mut h, "Add wheel action");
    assert!(is_disabled(&h, Role::Button, "Add wheel action"));

    // Act
    h.get_by_role_and_label(Role::ComboBox, "Scrolling")
        .scroll_to_me();
    h.run();
    click(&mut h, Role::ComboBox, "Scrolling");
    h.get_by_label(WIDGETS).click();
    h.run();
    show_add(&mut h, "Add wheel action");

    // Assert
    assert!(!is_disabled(&h, Role::Button, "Add wheel action"));
    assert!(!is_disabled(&h, Role::ComboBox, "Action of wheel action 1"));
    assert!(h.query_by_label(HINT).is_none());
}

#[test]
fn wheel_entries_of_the_file_survive_saving_another_change_while_the_table_is_off() {
    // Arrange
    let text = "[mouse]\nscroll = \"workspaces\"\n\n[[mouse.wheel]]\nwidget = \"clock\"\n\
                direction = \"up\"\naction = \"retile\"\n";
    let (mut h, path) = mouse_tab("bar-wheel-kept", text);

    // Act
    click(&mut h, Role::Switch, "Take clicks and the wheel");
    click(&mut h, Role::Button, "Apply");

    // Assert
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.contains("enabled = false"), "{written}");
    assert!(written.contains("widget = \"clock\""), "{written}");
}

#[test]
fn a_search_finds_the_wheel_actions() {
    // Arrange
    let (store, _) = bar_file("bar-wheel-search", "height = 40\n");
    let mut h = window(store, DaemonState::Stopped, &SignIn::default());

    // Act
    search(&mut h, "Wheel actions");
    h.run();

    // Assert
    h.get_by_role_and_label(Role::Button, "Add wheel action");
}
