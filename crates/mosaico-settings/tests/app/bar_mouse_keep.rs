//! The Mouse tab edits the click and wheel lists in place: what the file
//! has around an entry stays, and so do the entries the bar leaves out. #320

use crate::bar::bar_file;
use crate::support::*;

const CLICKS: &str = "# my bar\n[mouse]\nenabled = true\n\n\
# the clock\n[[mouse.click]]\nwidget = \"clock\" # which\nbutton = \"left\"\n\
action = \"retile\" # why\nnote = \"mine\"\n\n\
# no button\n[[mouse.click]]\nwidget = \"clock\"\naction = \"retile\"\n\n\
# not on a monitor\n[[mouse.click]]\nwidget = \"clock\"\nbutton = \"left\"\naction = \"toggle-float\"\n\n\
# the date\n[[mouse.click]]\nwidget = \"date\"\nbutton = \"left\"\naction = \"retile\" # keep\n";

const WHEELS: &str = "# my bar\n[mouse]\nenabled = true\n\n\
# the clock\n[[mouse.wheel]]\nwidget = \"clock\" # which\ndirection = \"up\"\n\
action = \"retile\" # why\nnote = \"mine\"\n\n\
# no direction\n[[mouse.wheel]]\nwidget = \"clock\"\naction = \"retile\"\n\n\
# not on a monitor\n[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"toggle-float\"\n\n\
# the date\n[[mouse.wheel]]\nwidget = \"date\"\ndirection = \"up\"\naction = \"retile\" # keep\n";

/// A window on the Mouse tab for a `bar.toml` holding `text`.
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

/// Clicks `label`, which may be below the fold.
fn press(h: &mut Harness<'static, SettingsApp>, label: &str) {
    h.get_by_role_and_label(Role::Button, label).scroll_to_me();
    h.run();
    click(h, Role::Button, label);
}

#[test]
fn the_rows_are_what_the_bar_takes_and_nothing_is_unsaved() {
    // Arrange
    let (h, _) = mouse_tab("keep-rows", CLICKS);

    // Assert -- the clock row is the valid one, then the date row.
    h.get_by_label("No unsaved changes");
    h.get_by_role_and_label(Role::ComboBox, "Action of click 8");
    assert!(h.query_by_label("Action of click 9").is_none());
}

#[test]
fn adding_a_click_keeps_the_comments_and_the_entries_the_bar_leaves_out() {
    // Arrange
    let (mut h, path) = mouse_tab("keep-click-add", CLICKS);

    // Act
    press(&mut h, "Add click action");
    h.get_by_label("1 unsaved change");
    click(&mut h, Role::Button, "Apply");

    // Assert
    h.get_by_label("Changes saved");
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.starts_with(CLICKS), "{written}");
    assert!(
        written[CLICKS.len()..].contains("widget = \"workspaces\""),
        "{written}"
    );
}

#[test]
fn removing_a_click_removes_only_its_entry() {
    // Arrange
    let (mut h, path) = mouse_tab("keep-click-remove", CLICKS);

    // Act -- the date is the last row.
    press(&mut h, "Remove click action 8");
    click(&mut h, Role::Button, "Apply");

    // Assert
    let written = std::fs::read_to_string(path).unwrap();
    let at = CLICKS.find("\n# the date").unwrap();
    assert_eq!(written, CLICKS[..at]);
}

#[test]
fn removing_a_default_click_adds_a_none_entry_and_keeps_the_rest() {
    // Arrange
    let (mut h, path) = mouse_tab("keep-click-default", CLICKS);

    // Act
    press(&mut h, "Remove click action 3");
    click(&mut h, Role::Button, "Apply");

    // Assert
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.starts_with(CLICKS), "{written}");
    assert!(
        written[CLICKS.len()..].contains("action = \"none\""),
        "{written}"
    );
}

#[test]
fn adding_a_wheel_action_keeps_the_comments_and_the_entries_the_bar_leaves_out() {
    // Arrange
    let (mut h, path) = mouse_tab("keep-wheel-add", WHEELS);
    h.get_by_label("No unsaved changes");

    // Act
    press(&mut h, "Add wheel action");
    click(&mut h, Role::Button, "Apply");

    // Assert
    let written = std::fs::read_to_string(path).unwrap();
    assert!(written.starts_with(WHEELS), "{written}");
    assert!(
        written[WHEELS.len()..].contains("[[mouse.wheel]]"),
        "{written}"
    );
}

#[test]
fn removing_a_wheel_action_removes_only_its_entry() {
    // Arrange
    let (mut h, path) = mouse_tab("keep-wheel-remove", WHEELS);

    // Act -- the date is the last row.
    press(&mut h, "Remove wheel action 8");
    click(&mut h, Role::Button, "Apply");

    // Assert
    let written = std::fs::read_to_string(path).unwrap();
    let at = WHEELS.find("\n# the date").unwrap();
    assert_eq!(written, WHEELS[..at]);
}
