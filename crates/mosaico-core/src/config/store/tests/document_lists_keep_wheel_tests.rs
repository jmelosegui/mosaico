//! Editing the wheel list in place: what the user wrote around an entry
//! stays with it, and entries the bar leaves out stay in the file. #320

use crate::config::WheelBinding;
use crate::config::store::test_support::{contents, edited_bar as edited, temp_store};

const WHEELS: &str = "# my bar\nheight = 40\n\n[mouse]\nenabled = true\n\n\
# the clock\n[[mouse.wheel]]\nwidget = \"clock\" # which\ndirection = \"up\"\n\
action = \"retile\" # why\nnote = \"mine\"\n\n\
# the date\n[[mouse.wheel]]\nwidget = \"date\"\ndirection = \"up\"\naction = \"retile\" # keep\n";

fn wheel_rows(doc: &crate::config::SettingsDocument) -> Vec<WheelBinding> {
    doc.wheels().unwrap()
}

fn set_wheel(rows: &mut [WheelBinding], widget: &str, direction: &str, action: &str) {
    let row = rows
        .iter_mut()
        .find(|r| r.widget.as_deref() == Some(widget) && r.direction.as_deref() == Some(direction))
        .unwrap();
    row.action = Some(action.to_string());
}

#[test]
fn changing_a_wheel_binding_keeps_the_comments_and_unknown_keys_of_every_entry() {
    // Act
    let text = edited("keep-wheel-change", WHEELS, |doc| {
        let mut rows = wheel_rows(doc);
        set_wheel(&mut rows, "clock", "up", "toggle-pause");
        doc.set_wheels(&rows).unwrap();
    });

    // Assert
    let expected = WHEELS.replace(
        "action = \"retile\" # why",
        "action = \"toggle-pause\" # why",
    );
    assert_eq!(text, expected);
}

#[test]
fn adding_a_wheel_binding_appends_and_keeps_everything_else_byte_for_byte() {
    // Act
    let text = edited("keep-wheel-add", WHEELS, |doc| {
        let mut rows = wheel_rows(doc);
        rows.push(WheelBinding::new("workspaces", "up", "retile"));
        doc.set_wheels(&rows).unwrap();
    });

    // Assert
    assert!(text.starts_with(WHEELS), "{text}");
    assert!(
        text[WHEELS.len()..].contains("widget = \"workspaces\""),
        "{text}"
    );
}

#[test]
fn removing_wheel_bindings_removes_only_the_entry_or_adds_a_none_for_a_default() {
    // Act
    let removed = edited("keep-wheel-remove", WHEELS, |doc| {
        let mut rows = wheel_rows(doc);
        rows.retain(|r| r.widget.as_deref() != Some("date"));
        doc.set_wheels(&rows).unwrap();
    });
    let default = edited("keep-wheel-remove-default", WHEELS, |doc| {
        let mut rows = wheel_rows(doc);
        rows.retain(|r| r.widget.as_deref() != Some("media"));
        doc.set_wheels(&rows).unwrap();
    });

    // Assert
    let at = WHEELS.find("\n# the date").unwrap();
    assert_eq!(removed, WHEELS[..at]);
    assert!(default.starts_with(WHEELS), "{default}");
    assert!(
        default[WHEELS.len()..].contains("action = \"none\""),
        "{default}"
    );
}

const WHEELS_LEFT_OUT: &str = "[[mouse.wheel]]\nwidget = \"clock\" # no direction\naction = \"retile\"\n\n\
# not on a monitor\n[[mouse.wheel]]\nwidget = \"date\"\ndirection = \"up\"\naction = \"toggle-float\"\n\n\
[[mouse.wheel]]\nwidget = \"date\"\ndirection = \"down\"\naction = \"frobnicate\"\n";

#[test]
fn wheel_entries_the_bar_leaves_out_survive_the_edit_of_another_binding() {
    // Act
    let text = edited("keep-wheel-left-out", WHEELS_LEFT_OUT, |doc| {
        let mut rows = wheel_rows(doc);
        set_wheel(&mut rows, "media", "up", "retile");
        doc.set_wheels(&rows).unwrap();
    });

    // Assert
    assert!(text.starts_with(WHEELS_LEFT_OUT), "{text}");
    assert!(text.contains("widget = \"media\""), "{text}");
}

#[test]
fn a_later_wheel_entry_the_bar_leaves_out_does_not_shadow_an_earlier_valid_one() {
    // Arrange
    let file = "[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"retile\"\n\n\
                [[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"toggle-float\"\n";

    // Act
    let store = temp_store("keep-wheel-shadow");
    std::fs::write(store.bar_path(), file).unwrap();
    let mut doc = store.open_bar_settings().unwrap();
    let mut rows = doc.wheels().unwrap();
    let shown = rows.contains(&WheelBinding::new("clock", "up", "retile"));
    rows.push(WheelBinding::new("date", "up", "retile"));
    doc.set_wheels(&rows).unwrap();
    doc.save().unwrap();

    // Assert
    assert!(shown, "{rows:?}");
    let text = contents(&store.bar_path());
    assert!(text.starts_with(file), "{text}");
}

#[test]
fn reading_the_wheel_rows_and_writing_them_back_leaves_the_file_as_it_is() {
    // Arrange
    let file = format!(
        "{WHEELS}\n[[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"up\"\naction = \"cycle-layout\"\n\n\
         [[mouse.wheel]]\nwidget = \"clock\"\ndirection = \"down\"\naction = \"none\" # nothing\n\n{WHEELS_LEFT_OUT}"
    );

    // Act
    let store = temp_store("keep-wheel-round-trip");
    std::fs::write(store.bar_path(), &file).unwrap();
    let mut doc = store.open_bar_settings().unwrap();
    let rows = doc.wheels().unwrap();
    doc.set_wheels(&rows).unwrap();

    // Assert
    assert!(!doc.is_dirty());
    doc.save().unwrap();
    assert_eq!(contents(&store.bar_path()), file);
}
