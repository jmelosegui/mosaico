use super::boot_id;

#[test]
fn the_boot_is_read_and_stays_the_same_while_the_system_runs() {
    // Act
    let first = boot_id();
    let second = boot_id();

    // Assert
    assert!(first.is_some(), "BootId could not be read");
    assert_eq!(first, second);
}
