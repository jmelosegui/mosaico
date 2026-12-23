//! Editing the click and wheel lists in place: what the user wrote around
//! an entry stays with it, and entries the bar leaves out stay in the file.
//! #320

use crate::config::ClickBinding;
use crate::config::store::test_support::{contents, edited_bar as edited, temp_store};

const CLICKS: &str = "# my bar\nheight = 40\n\n[mouse]\nenabled = true\n\n\
# the clock\n[[mouse.click]]\nwidget = \"clock\" # which\nbutton = \"left\"\n\
action = \"retile\" # why\nnote = \"mine\"\n\n\
# the date\n[[mouse.click]]\nwidget = \"date\"\nbutton = \"left\"\naction = \"retile\" # keep\n";

fn click_rows(doc: &crate::config::SettingsDocument) -> Vec<ClickBinding> {
    doc.clicks().unwrap()
}

fn set_click(rows: &mut [ClickBinding], widget: &str, button: &str, action: &str) {
    let row = rows
        .iter_mut()
        .find(|r| r.widget.as_deref() == Some(widget) && r.button.as_deref() == Some(button))
        .unwrap();
    row.action = Some(action.to_string());
}

#[test]
fn changing_a_click_keeps_the_comments_and_unknown_keys_of_every_entry() {
    // Act
    let text = edited("keep-click-change", CLICKS, |doc| {
        let mut rows = click_rows(doc);
        set_click(&mut rows, "clock", "left", "toggle-pause");
        doc.set_clicks(&rows).unwrap();
    });

    // Assert -- only the changed value differs, trailing comment included.
    let expected = CLICKS.replace(
        "action = \"retile\" # why",
        "action = \"toggle-pause\" # why",
    );
    assert_eq!(text, expected);
}

#[test]
fn changing_a_click_leaves_the_other_entries_as_they_are() {
    // Act
    let text = edited("keep-click-other", CLICKS, |doc| {
        let mut rows = click_rows(doc);
        set_click(&mut rows, "date", "left", "cycle-layout");
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    let expected = CLICKS.replace(
        "action = \"retile\" # keep",
        "action = \"cycle-layout\" # keep",
    );
    assert_eq!(text, expected);
}

#[test]
fn adding_a_click_appends_and_keeps_everything_else_byte_for_byte() {
    // Act
    let text = edited("keep-click-add", CLICKS, |doc| {
        let mut rows = click_rows(doc);
        rows.push(ClickBinding::new("workspaces", "middle", "retile"));
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert!(text.starts_with(CLICKS), "{text}");
    let tail = &text[CLICKS.len()..];
    assert!(tail.contains("widget = \"workspaces\""), "{text}");
    assert!(tail.contains("button = \"middle\""), "{text}");
}

#[test]
fn removing_a_click_that_is_not_a_default_removes_only_its_entry() {
    // Act
    let text = edited("keep-click-remove", CLICKS, |doc| {
        let mut rows = click_rows(doc);
        rows.retain(|r| r.widget.as_deref() != Some("date"));
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    let at = CLICKS.find("\n# the date").unwrap();
    assert_eq!(text, CLICKS[..at]);
}

#[test]
fn removing_a_default_click_adds_a_none_entry_and_keeps_the_rest() {
    // Act
    let text = edited("keep-click-remove-default", CLICKS, |doc| {
        let mut rows = click_rows(doc);
        rows.retain(|r| r.widget.as_deref() != Some("paused"));
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert!(text.starts_with(CLICKS), "{text}");
    let tail = &text[CLICKS.len()..];
    assert!(tail.contains("widget = \"paused\""), "{text}");
    assert!(tail.contains("action = \"none\""), "{text}");
}

#[test]
fn putting_a_click_back_to_its_default_removes_its_entry_only() {
    // Arrange
    let text = "[[mouse.click]]\nwidget = \"layout\"\nbutton = \"left\"\naction = \"retile\"\n\n\
                # keep\n[[mouse.click]]\nwidget = \"date\"\nbutton = \"left\"\naction = \"retile\"\n";

    // Act
    let text = edited("keep-click-default", text, |doc| {
        let mut rows = click_rows(doc);
        set_click(&mut rows, "layout", "left", "cycle-layout");
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert!(!text.contains("widget = \"layout\""), "{text}");
    assert!(
        text.contains("# keep\n[[mouse.click]]\nwidget = \"date\""),
        "{text}"
    );
    assert!(text.contains("action = \"retile\"\n"), "{text}");
}

const LEFT_OUT: &str = "[[mouse.click]]\nwidget = \"clock\" # no button\naction = \"retile\"\n\n\
# not on a monitor\n[[mouse.click]]\nwidget = \"date\"\nbutton = \"left\"\naction = \"toggle-float\"\n\n\
[[mouse.click]]\nwidget = \"date\"\nbutton = \"right\"\naction = \"frobnicate\"\n\n\
[[mouse.click]]\nwidget = \"nothing\"\nbutton = \"left\"\naction = \"retile\"\n";

#[test]
fn entries_the_bar_leaves_out_survive_the_edit_of_another_click() {
    // Act
    let text = edited("keep-click-left-out", LEFT_OUT, |doc| {
        let mut rows = click_rows(doc);
        set_click(&mut rows, "media", "left", "retile");
        rows.push(ClickBinding::new("workspaces", "left", "retile"));
        doc.set_clicks(&rows).unwrap();
    });

    // Assert
    assert!(text.starts_with(LEFT_OUT), "{text}");
    assert!(text.contains("widget = \"media\""), "{text}");
}

#[test]
fn entries_the_bar_leaves_out_survive_removing_every_click_row() {
    // Act
    let text = edited("keep-click-left-out-all", LEFT_OUT, |doc| {
        doc.set_clicks(&[]).unwrap();
    });

    // Assert
    assert!(text.starts_with(LEFT_OUT), "{text}");
}

#[test]
fn a_later_entry_the_bar_leaves_out_does_not_shadow_an_earlier_valid_one() {
    // Arrange
    let file = "[[mouse.click]]\nwidget = \"clock\"\nbutton = \"left\"\naction = \"retile\"\n\n\
                [[mouse.click]]\nwidget = \"clock\"\nbutton = \"left\"\naction = \"toggle-float\"\n";

    // Act
    let store = temp_store("keep-click-shadow");
    std::fs::write(store.bar_path(), file).unwrap();
    let mut doc = store.open_bar_settings().unwrap();
    let mut rows = doc.clicks().unwrap();
    let shown = rows.contains(&ClickBinding::new("clock", "left", "retile"));
    rows.push(ClickBinding::new("date", "left", "retile"));
    doc.set_clicks(&rows).unwrap();
    doc.save().unwrap();

    // Assert
    assert!(shown, "{rows:?}");
    let text = contents(&store.bar_path());
    assert!(text.starts_with(file), "{text}");
    let again = store.open_bar_settings().unwrap().clicks().unwrap();
    assert!(again.contains(&ClickBinding::new("clock", "left", "retile")));
}

#[test]
fn an_entry_with_a_name_the_bar_does_not_know_is_not_a_row() {
    // Arrange
    let file = "[[mouse.click]]\nwidget = \"nothing\"\nbutton = \"left\"\naction = \"retile\"\n";

    // Act
    let store = temp_store("keep-click-unknown-row");
    std::fs::write(store.bar_path(), file).unwrap();
    let rows = store.open_bar_settings().unwrap().clicks().unwrap();

    // Assert
    assert_eq!(rows, ClickBinding::defaults());
}

#[test]
fn reading_the_click_rows_and_writing_them_back_leaves_the_file_as_it_is() {
    // Arrange -- comments, a duplicate, a none on a binding with no default,
    // an entry with no button, and entries the bar leaves out.
    let file = format!(
        "{CLICKS}\n[[mouse.click]]\nwidget = \"clock\"\nbutton = \"left\"\naction = \"cycle-layout\"\n\n\
         [[mouse.click]]\nwidget = \"clock\"\nbutton = \"middle\"\naction = \"none\" # nothing\n\n{LEFT_OUT}"
    );

    // Act
    let store = temp_store("keep-click-round-trip");
    std::fs::write(store.bar_path(), &file).unwrap();
    let mut doc = store.open_bar_settings().unwrap();
    let rows = doc.clicks().unwrap();
    doc.set_clicks(&rows).unwrap();

    // Assert
    assert!(!doc.is_dirty());
    doc.save().unwrap();
    assert_eq!(contents(&store.bar_path()), file);
}

#[test]
fn the_default_click_rows_write_nothing_to_a_file_with_no_entries() {
    // Act
    let text = edited("keep-click-defaults", "height = 40\n", |doc| {
        doc.set_clicks(&ClickBinding::defaults()).unwrap();
    });

    // Assert
    assert_eq!(text, "height = 40\n");
}
