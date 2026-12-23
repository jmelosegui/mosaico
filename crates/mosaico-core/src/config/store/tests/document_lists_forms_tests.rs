//! The other shapes a mouse list can have in the file. #320

use crate::config::ClickBinding;
use crate::config::store::test_support::edited_bar as edited;

#[test]
fn an_inline_list_is_edited_in_place() {
    // Arrange
    let file = "[mouse]\nclick = [\n  { widget = \"clock\", button = \"left\", action = \"retile\" }, # mine\n]\n";

    // Act
    let text = edited("forms-inline", file, |doc| {
        let mut rows = doc.clicks().unwrap();
        let clock = rows
            .iter_mut()
            .find(|r| r.widget.as_deref() == Some("clock"));
        clock.unwrap().action = Some("toggle-pause".into());
        rows.push(ClickBinding::new("date", "left", "retile"));
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert!(text.contains("action = \"toggle-pause\" }"), "{text}");
    assert!(text.contains("# mine"), "{text}");
    assert!(text.contains("date"), "{text}");
}

#[test]
fn an_empty_list_takes_new_entries_as_tables() {
    // Act
    let text = edited("forms-empty", "[mouse]\nclick = []\n", |doc| {
        let mut rows = doc.clicks().unwrap();
        rows.push(ClickBinding::new("date", "left", "retile"));
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert!(
        text.contains("[[mouse.click]]\nwidget = \"date\""),
        "{text}"
    );
}

#[test]
fn an_empty_list_with_the_default_rows_is_not_written() {
    // Act
    let text = edited("forms-empty-default", "[mouse]\nclick = []\n", |doc| {
        doc.set_clicks(&ClickBinding::defaults()).unwrap();
    });

    // Assert
    assert_eq!(text, "[mouse]\nclick = []\n");
}

const TWICE: &str = "[[mouse.click]]\nwidget = \"clock\" # first\nbutton = \"left\"\naction = \"retile\"\n\n\
[[mouse.click]]\nwidget = \"clock\"\nbutton = \"left\"\naction = \"toggle-pause\"\n";

#[test]
fn of_two_entries_for_a_binding_the_last_one_changes() {
    // Act
    let text = edited("forms-twice", TWICE, |doc| {
        let mut rows = doc.clicks().unwrap();
        let clock = rows
            .iter_mut()
            .find(|r| r.widget.as_deref() == Some("clock"));
        clock.unwrap().action = Some("cycle-layout".into());
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert_eq!(text, TWICE.replace("\"toggle-pause\"", "\"cycle-layout\""));
}

#[test]
fn removing_a_binding_removes_every_entry_for_it_and_the_list_when_it_is_empty() {
    // Act
    let text = edited("forms-remove-all", TWICE, |doc| {
        doc.set_clicks(&ClickBinding::defaults()).unwrap();
    });

    // Assert
    assert_eq!(text, "");
}
