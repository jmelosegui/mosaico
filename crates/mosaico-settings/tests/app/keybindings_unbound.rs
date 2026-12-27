//! The Keybindings page: actions the file has no binding for, shown on no key.

use eframe::egui::{Key, Modifiers};

use crate::keybindings::{FILE, PROMPT, filter, press, window_on};
use crate::support::*;

const PREV: &str = "Change Cycle layout backwards";
const PLAY: &str = "Change Play or pause media";

/// Scrolls to the button of a row, which can be below the fold, and clicks it.
fn change(h: &mut Harness<'static, SettingsApp>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).scroll_to_me();
    h.run();
    click(h, Role::Button, label);
}

fn added(action: &str, key: &str, modifiers: &str) -> String {
    format!(
        "{FILE}\n[[keybinding]]\naction = \"{action}\"\nkey = \"{key}\"\nmodifiers = [{modifiers}]\n"
    )
}

#[test]
fn an_action_with_no_binding_shows_a_row_on_no_key() {
    let (mut h, path) = window_on("unbound-row");

    h.get_by_role_and_label(Role::Button, PREV).scroll_to_me();
    h.run();
    h.get_by_label("Cycle layout backwards");
    h.get_by_label("cycle-layout-prev");
    h.get_by_role_and_label(Role::Button, "Set Cycle layout backwards");
    h.get_by_role_and_label(Role::Button, PLAY).scroll_to_me();
    h.run();
    h.get_by_label("media-play-pause");
    h.get_by_role_and_label(Role::Button, "Set Play or pause media");
    h.get_by_label("No unsaved changes");
    assert_eq!(std::fs::read_to_string(path).unwrap(), FILE);
}

#[test]
fn a_key_captured_for_it_is_added_to_the_file_on_apply() {
    // Arrange
    let (mut h, path) = window_on("unbound-capture");
    change(&mut h, PREV);
    h.get_by_label(PROMPT);

    // Act
    press(&mut h, Modifiers::ALT, Key::Y);

    // Assert
    h.get_by_label("1 unsaved change");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), FILE);
    click(&mut h, Role::Button, "Apply");
    let expected = added("cycle-layout-prev", "Y", "\"alt\"");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), expected);
    h.get_by_label("Changes saved");
}

#[test]
fn a_media_action_gets_its_key_too() {
    let (mut h, path) = window_on("unbound-media");
    change(&mut h, PLAY);

    press(&mut h, Modifiers::ALT | Modifiers::SHIFT, Key::Y);
    click(&mut h, Role::Button, "Apply");

    let expected = added("media-play-pause", "Y", "\"alt\", \"shift\"");
    assert_eq!(std::fs::read_to_string(path).unwrap(), expected);
}

#[test]
fn a_key_another_binding_has_asks_before_it_is_taken() {
    // Arrange
    let (mut h, path) = window_on("unbound-taken");
    change(&mut h, PREV);

    // Act
    press(&mut h, Modifiers::ALT, Key::J);

    // Assert
    h.get_by_label("Alt J is already bound to");
    h.get_by_label("No unsaved changes");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), FILE);
    click(&mut h, Role::Button, "Replace");
    h.get_by_label("2 unsaved changes");
    click(&mut h, Role::Button, "Apply");
    let saved = std::fs::read_to_string(path).unwrap();
    assert!(saved.contains("action = \"cycle-layout-prev\"\nkey = \"J\""));
    assert!(saved.contains("action = \"focus-down\" # down\n\n"));
}

#[test]
fn cancelling_a_taken_key_adds_nothing() {
    let (mut h, path) = window_on("unbound-taken-cancel");
    change(&mut h, PREV);
    press(&mut h, Modifiers::ALT, Key::J);

    click(&mut h, Role::Button, "Cancel");

    h.get_by_label("No unsaved changes");
    h.get_by_role_and_label(Role::Button, "Set Cycle layout backwards");
    assert_eq!(std::fs::read_to_string(path).unwrap(), FILE);
}

#[test]
fn giving_a_key_and_clearing_it_again_before_apply_writes_nothing() {
    // Arrange
    let (mut h, path) = window_on("unbound-undone");
    change(&mut h, PREV);
    press(&mut h, Modifiers::ALT, Key::Y);
    h.get_by_label("1 unsaved change");

    // Act
    change(&mut h, PREV);
    press(&mut h, Modifiers::NONE, Key::Backspace);

    // Assert
    h.get_by_label("No unsaved changes");
    h.get_by_role_and_label(Role::Button, "Set Cycle layout backwards");
    click(&mut h, Role::Button, "Apply");
    assert_eq!(std::fs::read_to_string(path).unwrap(), FILE);
}

#[test]
fn revert_drops_a_binding_not_applied() {
    // Arrange
    let (mut h, path) = window_on("unbound-revert");
    change(&mut h, PREV);
    press(&mut h, Modifiers::ALT, Key::Y);
    h.get_by_label("1 unsaved change");

    // Act
    click(&mut h, Role::Button, "Revert");

    // Assert
    h.get_by_label("No unsaved changes");
    h.get_by_role_and_label(Role::Button, "Set Cycle layout backwards");
    assert_eq!(std::fs::read_to_string(path).unwrap(), FILE);
}

#[test]
fn the_filter_and_the_search_find_it_by_its_label() {
    let (mut h, _) = window_on("unbound-filter");

    filter(&mut h, "backwards");

    h.get_by_role_and_label(Role::Button, PREV);
    assert!(
        h.query_by_role_and_label(Role::Button, "Change Focus down")
            .is_none()
    );

    let mut h = window_on("unbound-search").0;
    search(&mut h, "next track");
    h.run();
    h.get_by_role_and_label(Role::Button, "Change Next track");
    assert!(
        h.query_by_role_and_label(Role::Button, "Change Focus down")
            .is_none()
    );
}

#[test]
fn a_file_that_binds_the_action_shows_one_row() {
    // Arrange
    let store = folder("unbound-bound");
    let text = added("cycle-layout-prev", "Y", "\"alt\"");
    std::fs::write(store.keybindings_path(), &text).unwrap();
    let mut h = window(store, DaemonState::Stopped, &SignIn::default());

    // Act
    open(&mut h, "Keybindings");

    // Assert
    assert_eq!(h.query_all_by_label("Cycle layout backwards").count(), 1);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, PREV).count(), 1);
    assert!(
        h.query_by_role_and_label(Role::Button, "Set Cycle layout backwards")
            .is_none()
    );
    h.get_by_label("No unsaved changes");
}
