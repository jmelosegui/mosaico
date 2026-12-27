//! The names the config gives the rows and the columns.

use super::*;
use crate::layout::LayoutKind;

#[test]
fn rows_and_columns_are_layouts_by_their_names() {
    // Arrange
    let toml_str = r#"
[layout]
default = "rows"

[workspaces.layouts]
2 = "columns"
"#;

    // Act
    let config: Config = toml::from_str(toml_str).unwrap();

    // Assert
    assert_eq!(config.layout.default, LayoutKind::Rows);
    assert_eq!(
        config.workspaces.layouts.get(&2).copied(),
        Some(LayoutKind::Columns)
    );
}

#[test]
fn the_generated_config_lists_rows_and_columns_among_the_layouts() {
    // Arrange / Act
    let generated = super::template::generate_config();

    // Assert
    assert!(generated.contains(r#""bsp", "vertical-stack", "three-column", "columns", "rows""#));
}
