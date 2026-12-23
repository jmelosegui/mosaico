use crate::config::store::test_support::{contents, temp_store};
use crate::config::{BarWidgets, BarZone, ClickBinding, WheelBinding, WidgetKind};

#[test]
fn the_monitors_of_the_bar_are_written_and_none_removes_the_key() {
    // Arrange
    let store = temp_store("bar-monitors");
    std::fs::write(store.bar_path(), "height = 40\n").unwrap();
    let mut doc = store.open_bar_settings().unwrap();

    // Act
    doc.set_monitors(&[1]).unwrap();
    doc.save().unwrap();
    let text = contents(&store.bar_path());
    let loaded = store.load_bar().monitors;
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_monitors(&[]).unwrap();
    doc.save().unwrap();

    // Assert
    assert!(text.contains("monitors = [1]"), "{text}");
    assert_eq!(loaded, [1]);
    assert!(!contents(&store.bar_path()).contains("monitors"));
    assert!(store.load_bar().monitors.is_empty());
}

#[test]
fn click_bindings_are_written_as_what_differs_from_the_defaults() {
    // Arrange
    let store = temp_store("bar-clicks");
    let mut doc = store.open_bar_settings().unwrap();
    let rows = vec![
        ClickBinding::new("layout", "left", "retile"),
        ClickBinding::new("paused", "left", "toggle-pause"),
        ClickBinding::new("workspaces", "middle", "retile"),
    ];

    // Act
    doc.set_clicks(&rows).unwrap();
    doc.save().unwrap();

    // Assert
    let text = contents(&store.bar_path());
    assert!(text.contains("[[mouse.click]]"), "{text}");
    assert!(text.contains("action = \"none\""), "{text}");
    assert_eq!(store.open_bar_settings().unwrap().clicks().unwrap(), rows);
}

#[test]
fn the_default_click_bindings_leave_no_entries_in_the_file() {
    // Arrange
    let store = temp_store("bar-clicks-default");
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_clicks(&[ClickBinding::new("clock", "left", "retile")])
        .unwrap();
    doc.save().unwrap();

    // Act
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_clicks(&ClickBinding::defaults()).unwrap();
    doc.save().unwrap();

    // Assert
    assert!(!contents(&store.bar_path()).contains("click"));
}

#[test]
fn a_widgets_format_icon_and_color_are_written_keeping_its_comments() {
    // Arrange
    let store = temp_store("bar-widget-options");
    std::fs::write(
        store.bar_path(),
        "[[right]]\ntype = \"clock\"\nformat = \"%H:%M\" # no seconds\n",
    )
    .unwrap();
    let mut doc = store.open_bar_settings().unwrap();
    let mut widgets = doc.widgets().unwrap();

    // Act
    let clock = &mut widgets.zone_mut(BarZone::Right)[0];
    assert_eq!(clock.kind, WidgetKind::Clock);
    clock.format = Some("%H".into());
    clock.icon = "X".into();
    clock.color = "red".into();
    doc.set_widgets(&widgets).unwrap();
    doc.save().unwrap();

    // Assert
    let text = contents(&store.bar_path());
    assert!(text.contains("format = \"%H\" # no seconds"), "{text}");
    assert!(text.contains("icon = \"X\""), "{text}");
    assert_eq!(BarWidgets::of(&store.load_bar()), widgets);
}

#[test]
fn wheel_bindings_are_written_as_what_differs_from_the_defaults() {
    // Arrange
    let store = temp_store("bar-wheel");
    let mut doc = store.open_bar_settings().unwrap();
    let rows = vec![
        WheelBinding::new("workspaces", "up", "goto-workspace-prev"),
        WheelBinding::new("workspaces", "down", "retile"),
        WheelBinding::new("layout", "up", "cycle-layout-prev"),
        WheelBinding::new("layout", "down", "cycle-layout"),
        WheelBinding::new("clock", "up", "toggle-pause"),
    ];

    // Act
    doc.set_wheels(&rows).unwrap();
    doc.save().unwrap();

    // Assert -- the media defaults are removed, the rest is listed.
    let text = contents(&store.bar_path());
    assert!(text.contains("[[mouse.wheel]]"), "{text}");
    assert!(text.contains("action = \"none\""), "{text}");
    assert!(!text.contains("[[mouse.click]]"), "{text}");
    assert_eq!(store.open_bar_settings().unwrap().wheels().unwrap(), rows);
    let loaded = store.load_bar();
    assert_eq!(WheelBinding::effective(&loaded.mouse.wheel), rows);
}

#[test]
fn the_default_wheel_bindings_leave_no_entries_in_the_file() {
    // Arrange
    let store = temp_store("bar-wheel-default");
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_wheels(&[WheelBinding::new("clock", "down", "retile")])
        .unwrap();
    doc.save().unwrap();

    // Act
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_wheels(&WheelBinding::defaults()).unwrap();
    doc.save().unwrap();

    // Assert
    assert!(!contents(&store.bar_path()).contains("wheel"));
}

#[test]
fn wheel_entries_already_in_the_file_are_read_and_kept_with_its_comments() {
    // Arrange
    let store = temp_store("bar-wheel-kept");
    std::fs::write(
        store.bar_path(),
        "# mine\n[mouse]\nscroll = \"widgets\"\n\n[[mouse.wheel]]\nwidget = \"clock\"\n\
         direction = \"up\"\naction = \"retile\"\n",
    )
    .unwrap();
    let mut doc = store.open_bar_settings().unwrap();

    // Act
    let read = doc.wheels().unwrap();
    doc.set_wheels(&read).unwrap();
    doc.save().unwrap();

    // Assert
    assert!(read.contains(&WheelBinding::new("clock", "up", "retile")));
    let text = contents(&store.bar_path());
    assert!(text.starts_with("# mine\n"), "{text}");
    assert!(text.contains("action = \"retile\""), "{text}");
}

#[test]
fn changing_the_wheel_keeps_the_click_entries() {
    // Arrange
    let store = temp_store("bar-wheel-and-clicks");
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_clicks(&[ClickBinding::new("clock", "left", "retile")])
        .unwrap();
    doc.save().unwrap();

    // Act
    let mut doc = store.open_bar_settings().unwrap();
    doc.set_wheels(&[WheelBinding::new("clock", "up", "retile")])
        .unwrap();
    doc.save().unwrap();

    // Assert
    let doc = store.open_bar_settings().unwrap();
    assert!(
        doc.clicks()
            .unwrap()
            .contains(&ClickBinding::new("clock", "left", "retile"))
    );
    assert!(
        doc.wheels()
            .unwrap()
            .contains(&WheelBinding::new("clock", "up", "retile"))
    );
}
