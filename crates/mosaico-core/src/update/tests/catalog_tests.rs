use std::path::Path;
use std::time::Duration;

use crate::Error;
use crate::http::fake::FakeHttp;

use super::*;

/// Where the platform's catalog lists its versions.
const LISTING: &str = "/repos/test/catalog/contents/mosaico";

/// A platform with a package catalog, or without one.
struct Platform {
    catalog: Option<&'static str>,
}

impl Installer for Platform {
    fn asset_name(&self) -> Result<&str> {
        unreachable!("looking up a version downloads nothing")
    }

    fn binary_name(&self) -> &str {
        unreachable!("looking up a version downloads nothing")
    }

    fn settings_name(&self) -> &str {
        unreachable!("looking up a version downloads nothing")
    }

    fn replace(&self, _exe: &Path, _binary: &[u8]) -> Result<()> {
        unreachable!("looking up a version installs nothing")
    }

    fn remove_leftovers(&self, _exe: &Path) -> Result<()> {
        unreachable!("looking up a version installs nothing")
    }

    fn catalog_listing(&self) -> Option<&str> {
        self.catalog
    }
}

/// A platform whose catalog is listed at [`LISTING`].
fn with_catalog() -> Platform {
    Platform {
        catalog: Some(LISTING),
    }
}

/// The catalog answering with `json`.
fn catalog(json: &str) -> FakeHttp {
    FakeHttp::default().answer("api.github.com", LISTING, json)
}

/// A listing with its folders out of order, as the catalog may sort them.
const LISTING_JSON: &str = r#"[
    {"name": "0.13.1", "path": "manifests/m/mosaico/0.13.1", "type": "dir"},
    {"name": "0.15.2", "path": "manifests/m/mosaico/0.15.2", "type": "dir"},
    {"name": "0.9.0", "path": "manifests/m/mosaico/0.9.0", "type": "dir"}
]"#;

// #350
#[test]
fn the_highest_version_of_the_catalog_is_the_available_tag() {
    // Arrange
    let http = catalog(LISTING_JSON);

    // Act
    let tag = available_tag(&http, &with_catalog()).unwrap();

    // Assert
    assert_eq!(tag, "v0.15.2");
    assert_eq!(
        http.requests(),
        [(
            format!("https://api.github.com{LISTING}"),
            Duration::from_secs(5)
        )]
    );
}

#[test]
fn version_parts_of_the_catalog_compare_as_numbers() {
    // Arrange
    let http = catalog(r#"[{"name":"0.15.9","type":"dir"},{"name":"0.15.10","type":"dir"}]"#);

    // Act
    let tag = available_tag(&http, &with_catalog()).unwrap();

    // Assert
    assert_eq!(tag, "v0.15.10");
}

#[test]
fn entries_of_the_catalog_that_are_not_versions_are_ignored() {
    // Arrange
    let http = catalog(
        r#"[{"name":"0.1.0","type":"dir"},{"name":"9.9.9.yaml","type":"file"},
            {"name":"README.md","type":"file"}]"#,
    );

    // Act
    let tag = available_tag(&http, &with_catalog()).unwrap();

    // Assert
    assert_eq!(tag, "v0.1.0");
}

#[test]
fn a_catalog_listing_no_version_is_a_network_error() {
    // Arrange
    let http = catalog(r#"[{"name":"README.md","type":"file"}]"#);

    // Act
    let error = available_tag(&http, &with_catalog()).unwrap_err();

    // Assert
    assert!(matches!(error, Error::Network(_)), "{error:?}");
    assert!(
        error
            .to_string()
            .contains(&format!("https://api.github.com{LISTING} named no version")),
        "{error}"
    );
}

#[test]
fn an_unreachable_catalog_is_a_network_error() {
    // Arrange
    let http = FakeHttp::default();

    // Act
    let error = available_tag(&http, &with_catalog()).unwrap_err();

    // Assert
    assert!(matches!(error, Error::Network(_)), "{error:?}");
}

#[test]
fn a_platform_without_a_catalog_asks_the_latest_release() {
    // Arrange
    let http = FakeHttp::default().answer(
        "api.github.com",
        "/repos/jmelosegui/mosaico/releases/latest",
        r#"{"tag_name":"v0.2.0"}"#,
    );

    // Act
    let tag = available_tag(&http, &Platform { catalog: None }).unwrap();

    // Assert
    assert_eq!(tag, "v0.2.0");
}

#[test]
fn a_newer_available_version_is_reported_with_its_tag() {
    // Arrange
    let http = catalog(LISTING_JSON);

    // Act
    let newer = newer_available(&http, &with_catalog(), "0.15.1").unwrap();

    // Assert
    assert_eq!(newer, Some("v0.15.2".to_string()));
}

#[test]
fn the_running_or_a_newer_version_is_not_newer_than_the_catalog() {
    // Arrange
    let http = catalog(LISTING_JSON);

    // Act
    let running = newer_available(&http, &with_catalog(), "0.15.2").unwrap();
    let ahead = newer_available(&http, &with_catalog(), "0.16.0").unwrap();

    // Assert
    assert_eq!(running, None);
    assert_eq!(ahead, None);
}

#[test]
fn a_failed_catalog_lookup_is_not_taken_for_being_up_to_date() {
    // Arrange
    let http = FakeHttp::default();

    // Act
    let newer = newer_available(&http, &with_catalog(), "0.1.0");

    // Assert
    assert!(newer.is_err(), "{newer:?}");
}
