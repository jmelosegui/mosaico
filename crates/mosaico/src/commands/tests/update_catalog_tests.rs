use std::path::PathBuf;

use super::tests::{released, zip_of};
use super::*;
use crate::commands::test_support::{ASSET, BINARY, EXE, SETTINGS};

/// The version the tests run as.
const LOCAL: &str = env!("CARGO_PKG_VERSION");

// #350
#[test]
fn a_portable_copy_replaces_itself_with_the_version_the_catalog_names() {
    // Arrange -- the catalog has 99.0.0 while GitHub's latest is 100.0.0.
    let mut h = released("update-catalog", "v100.0.0");
    *h.world.installer.catalog.borrow_mut() = Some("/repos/test/catalog");
    h.world
        .releases
        .list_catalog("/repos/test/catalog", &["0.1.0", "99.0.0"]);
    let archive = zip_of(&[(BINARY, b"catalog binary"), (SETTINGS, b"catalog settings")]);
    h.world.releases.attach_to("v99.0.0", ASSET, archive);

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert!(
        h.out().contains(&format!("v{LOCAL} -> v99.0.0.")),
        "{}",
        h.out()
    );
    let settings = PathBuf::from(EXE).with_file_name(SETTINGS);
    assert_eq!(
        *h.world.installer.replaced.borrow(),
        [
            (settings, b"catalog settings".to_vec()),
            (PathBuf::from(EXE), b"catalog binary".to_vec()),
        ]
    );
}

#[test]
fn an_unreachable_catalog_fails_the_update() {
    // Arrange -- GitHub has a release, but the catalog cannot be listed.
    let mut h = released("update-catalog-offline", "v99.0.0");
    *h.world.installer.catalog.borrow_mut() = Some("/repos/test/catalog");

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Failure);
    assert_eq!(
        h.err(),
        "Error: could not reach the package catalog on GitHub to check for updates.\n"
    );
}
