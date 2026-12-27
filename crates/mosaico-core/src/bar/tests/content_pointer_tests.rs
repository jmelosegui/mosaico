//! Which items of a bar take the pointer, for a click or for the wheel,
//! apart from the ones the hand shows over. #322

use crate::bar::{BarContent, BarSide};

use super::support::{AT, bar, content};

/// A `[[mouse.wheel]]` entry binding `direction` on `widget` to `action`.
fn wheel(widget: &str, direction: &str, action: &str) -> String {
    format!(
        "[[mouse.wheel]]\nwidget = \"{widget}\"\ndirection = \"{direction}\"\naction = \"{action}\"\n"
    )
}

/// A `[[mouse.click]]` entry binding `button` on `widget` to `action`.
fn click(widget: &str, button: &str, action: &str) -> String {
    format!(
        "[[mouse.click]]\nwidget = \"{widget}\"\nbutton = \"{button}\"\naction = \"{action}\"\n"
    )
}

/// The bar of a `bar.toml` with one clock on the right, and the left
/// empty, with `toml` after its lists as its `[mouse]` section.
fn clock_bar(mouse: &str) -> BarContent {
    let config = bar(&format!(
        "left = []\nright = [{{ type = \"clock\" }}]\n{mouse}"
    ));
    content(&config)
}

/// Whether the region of the first item of the right side takes the
/// pointer, and whether it is clickable.
fn clock(content: &BarContent) -> (bool, bool) {
    let region = content
        .region(BarSide::Right, 0, AT)
        .expect("the clock has a region");
    (region.takes_pointer, region.clickable)
}

#[test]
fn a_widget_with_only_a_wheel_binding_takes_the_pointer_and_is_not_clickable() {
    // Arrange
    let mouse = wheel("clock", "up", "retile");

    // Act
    let content = clock_bar(&mouse);

    // Assert
    assert_eq!(clock(&content), (true, false));
}

#[test]
fn a_binding_for_one_direction_is_enough() {
    // Act
    let content = clock_bar(&wheel("clock", "down", "cycle-layout"));

    // Assert
    assert_eq!(clock(&content), (true, false));
}

#[test]
fn with_the_wheel_over_the_workspaces_or_off_a_wheel_binding_takes_nothing() {
    // Arrange
    let entry = wheel("clock", "up", "retile");
    let scrolls = ["workspaces", "none"];

    // Act
    let contents: Vec<_> = scrolls
        .iter()
        .map(|scroll| clock_bar(&format!("[mouse]\nscroll = \"{scroll}\"\n{entry}")))
        .collect();
    let off = clock_bar(&format!("[mouse]\nenabled = false\n{entry}"));

    // Assert
    assert!(
        contents
            .iter()
            .all(|content| clock(content) == (false, false))
    );
    assert_eq!(clock(&off), (false, false));
}

#[test]
fn a_widget_with_clicks_takes_the_pointer_and_is_clickable() {
    // Act
    let content = clock_bar(&click("clock", "left", "retile"));

    // Assert
    assert_eq!(clock(&content), (true, true));
}

#[test]
fn a_widget_with_neither_clicks_nor_the_wheel_takes_no_pointer() {
    // Act
    let content = clock_bar("");

    // Assert
    assert_eq!(clock(&content), (false, false));
}

#[test]
fn a_widget_whose_clicks_are_all_removed_keeps_the_pointer_for_its_wheel() {
    // Arrange -- the layout widget has two clicks and a wheel by default.
    let toml = [
        click("layout", "left", "none"),
        click("layout", "right", "none"),
    ]
    .concat();
    let config = bar(&format!(
        "left = [{{ type = \"layout\" }}]\nright = []\n{toml}"
    ));

    // Act
    let content = content(&config);

    // Assert
    let region = content.region(BarSide::Left, 0, AT).expect("a region");
    assert!(region.takes_pointer);
    assert!(!region.clickable);
}

#[test]
fn a_widget_whose_wheel_is_all_removed_keeps_the_pointer_for_its_clicks() {
    // Arrange
    let toml = [
        wheel("layout", "up", "none"),
        wheel("layout", "down", "none"),
    ]
    .concat();
    let config = bar(&format!(
        "left = [{{ type = \"layout\" }}]\nright = []\n{toml}"
    ));

    // Act
    let content = content(&config);

    // Assert
    let region = content.region(BarSide::Left, 0, AT).expect("a region");
    assert!(region.takes_pointer);
    assert!(region.clickable);
}

#[test]
fn the_workspaces_widget_on_the_right_takes_the_wheel_but_no_clicks() {
    // Arrange
    let config = bar("left = []\nright = [{ type = \"workspaces\" }]");

    // Act
    let content = content(&config);

    // Assert
    let region = content.region(BarSide::Right, 0, AT).expect("a region");
    assert!(region.takes_pointer);
    assert!(!region.clickable);
}

#[test]
fn the_workspaces_container_and_its_labels_take_the_pointer() {
    // Arrange
    let config = bar("left = [{ type = \"workspaces\" }]\nright = []");

    // Act
    let content = content(&config);

    // Assert -- the labels are clickable, the container around them is not.
    let container = content.region(BarSide::Left, 0, AT).expect("a region");
    assert!(container.takes_pointer && !container.clickable);
    let label = content.label_region(0, AT);
    assert!(label.takes_pointer && label.clickable);
}

#[test]
fn the_labels_take_the_pointer_when_only_the_wheel_is_bound_on_the_workspaces() {
    // Arrange -- every click is removed, and the wheel stays as it is.
    let toml = [
        click("workspaces", "left", "none"),
        click("workspaces", "right", "none"),
        click("workspaces", "middle", "none"),
    ]
    .concat();
    let config = bar(&format!(
        "left = [{{ type = \"workspaces\" }}]\nright = []\n{toml}"
    ));

    // Act
    let content = content(&config);

    // Assert
    assert!(content.label_region(0, AT).takes_pointer);
    let container = content.region(BarSide::Left, 0, AT).expect("a region");
    assert!(container.takes_pointer);
}

#[test]
fn with_the_mouse_off_the_labels_take_no_pointer() {
    // Arrange
    let config = bar("left = [{ type = \"workspaces\" }]\nright = []\n[mouse]\nenabled = false");

    // Act
    let content = content(&config);

    // Assert
    assert!(!content.label_region(0, AT).takes_pointer);
    let container = content.region(BarSide::Left, 0, AT).expect("a region");
    assert!(!container.takes_pointer);
}
