use std::path::PathBuf;

use mosaico_core::ipc::Command;

use crate::commands::context::Exit;
use crate::commands::test_support::{EXE, Harness, PACKAGE};
use crate::commands::update::execute;

/// The version the tests run as.
const LOCAL: &str = env!("CARGO_PKG_VERSION");

/// A harness for `test` in which mosaico runs from the folder the
/// installer package installed it into and the latest release is `tag`,
/// with its package attached.
fn packaged(test: &str, tag: &str) -> Harness {
    let h = Harness::new(test);
    let folder = PathBuf::from(EXE).parent().unwrap().to_path_buf();
    *h.world.installer.package_folder.borrow_mut() = Some(folder);
    h.world.releases.publish(tag);
    h.world.releases.attach(PACKAGE, b"new package".to_vec());
    h
}

#[test]
fn a_packaged_mosaico_is_updated_by_running_the_new_package() {
    // Arrange
    let mut h = packaged("update-package", "v99.0.0");
    h.world.daemon_up(4321);

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert -- the package's hooks stop and restart the daemon.
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert_eq!(
        *h.world.installer.packages_run.borrow(),
        [(b"new package".to_vec(), false)]
    );
    assert_eq!(*h.world.installer.replaced.borrow(), []);
    assert_eq!(*h.world.sent.borrow(), Vec::<Command>::new());
    assert_eq!(
        h.out(),
        format!(
            "Checking for updates... v{LOCAL} -> v99.0.0.\n\
             Downloading the installer for v99.0.0...\n\
             The installer is running: it stops mosaico, installs v99.0.0 and starts \
             mosaico again if it was running.\n"
        )
    );
}

#[test]
fn forcing_the_installed_version_reinstalls_its_package() {
    // Arrange
    let mut h = packaged("update-package-force", &format!("v{LOCAL}"));

    // Act
    let exit = h.run(|cx| execute(cx, true));

    // Assert
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert_eq!(
        *h.world.installer.packages_run.borrow(),
        [(b"new package".to_vec(), true)]
    );
}

#[test]
fn a_release_without_a_package_fails_without_touching_mosaico() {
    // Arrange
    let mut h = Harness::new("update-package-missing");
    let folder = PathBuf::from(EXE).parent().unwrap().to_path_buf();
    *h.world.installer.package_folder.borrow_mut() = Some(folder);
    h.world.releases.publish("v99.0.0");
    h.world.daemon_up(4321);

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Failure);
    assert!(h.err().contains("404"), "{}", h.err());
    assert_eq!(*h.world.installer.packages_run.borrow(), []);
    assert!(h.world.daemon_running.get());
}

#[test]
fn a_package_that_cannot_start_fails_the_update() {
    // Arrange
    let mut h = packaged("update-package-start", "v99.0.0");
    *h.world.installer.package_error.borrow_mut() = Some("denied".into());

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Failure);
    assert!(h.err().contains("denied"), "{}", h.err());
}

#[test]
fn a_copy_outside_the_package_folder_updates_itself() {
    // Arrange
    let mut h = packaged("update-package-copy", "v99.0.0");
    *h.world.installer.package_folder.borrow_mut() = Some(PathBuf::from(r"C:\elsewhere"));

    // Act -- the release has no archive, so replacing fails, but only
    // after it was tried.
    h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(*h.world.installer.packages_run.borrow(), []);
    assert!(h.out().contains("Downloading v99.0.0...\n"), "{}", h.out());
}

/// Where the fake platform's package catalog lists its versions.
const CATALOG: &str = "/repos/test/catalog";

/// A packaged mosaico whose catalog has `versions` while the latest
/// GitHub release is `v100.0.0`, with its own package attached.
fn cataloged(test: &str, versions: &[&str]) -> Harness {
    let h = packaged(test, "v100.0.0");
    h.world.releases.attach(PACKAGE, b"latest package".to_vec());
    *h.world.installer.catalog.borrow_mut() = Some(CATALOG);
    h.world.releases.list_catalog(CATALOG, versions);
    h
}

// #350
#[test]
fn a_packaged_mosaico_is_upgraded_by_the_package_manager_to_the_catalogs_version() {
    // Arrange
    let mut h = cataloged("update-manager", &["0.1.0", "99.0.0"]);
    *h.world.installer.manager.borrow_mut() = Some(Ok(()));

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert_eq!(
        *h.world.installer.upgrades.borrow(),
        [("99.0.0".to_string(), false)]
    );
    assert_eq!(*h.world.installer.packages_run.borrow(), []);
    assert_eq!(*h.world.installer.replaced.borrow(), []);
    assert_eq!(
        h.out(),
        format!(
            "Checking for updates... v{LOCAL} -> v99.0.0.\n\
             The package manager is upgrading mosaico to v99.0.0 in its own window: \
             it stops mosaico and starts it again if it was running.\n"
        )
    );
}

#[test]
fn without_a_package_manager_the_catalogs_package_is_downloaded_and_run() {
    // Arrange
    let mut h = cataloged("update-no-manager", &["99.0.0"]);
    h.world
        .releases
        .attach_to("v99.0.0", PACKAGE, b"catalog package".to_vec());

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert_eq!(
        *h.world.installer.packages_run.borrow(),
        [(b"catalog package".to_vec(), false)]
    );
    assert!(
        h.out().contains("Downloading the installer for v99.0.0..."),
        "{}",
        h.out()
    );
}

#[test]
fn a_package_manager_that_cannot_start_fails_the_update() {
    // Arrange
    let mut h = cataloged("update-manager-fails", &["99.0.0"]);
    *h.world.installer.manager.borrow_mut() = Some(Err("access denied".into()));

    // Act
    let exit = h.run(|cx| execute(cx, false));

    // Assert
    assert_eq!(exit, Exit::Failure);
    assert!(h.err().contains("access denied"), "{}", h.err());
    assert_eq!(*h.world.installer.packages_run.borrow(), []);
}

#[test]
fn forcing_the_newest_version_reinstalls_it_with_the_package_manager() {
    // Arrange
    let version = format!("v{LOCAL}");
    let mut h = cataloged("update-manager-force", &[LOCAL]);
    h.world
        .releases
        .attach_to(&version, PACKAGE, b"same version package".to_vec());
    *h.world.installer.manager.borrow_mut() = Some(Ok(()));

    // Act
    let exit = h.run(|cx| execute(cx, true));

    // Assert
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert_eq!(
        *h.world.installer.upgrades.borrow(),
        [(LOCAL.to_string(), true)]
    );
    assert_eq!(*h.world.installer.packages_run.borrow(), []);
    assert!(
        h.out().ends_with(&format!(
            "The package manager is reinstalling mosaico v{LOCAL} in its own window: \
             it stops mosaico and starts it again if it was running.\n"
        )),
        "{}",
        h.out()
    );
}

#[test]
fn forcing_a_packaged_mosaico_ahead_of_the_catalog_runs_its_own_package() {
    // Arrange -- the catalog is behind the version that is installed, so
    // the package manager has no such version to install again.
    let mut h = cataloged("update-manager-behind", &["0.1.0"]);
    h.world
        .releases
        .attach_to("v0.1.0", PACKAGE, b"old package".to_vec());
    h.world
        .releases
        .attach_to(&format!("v{LOCAL}"), PACKAGE, b"own package".to_vec());
    *h.world.installer.manager.borrow_mut() = Some(Ok(()));

    // Act
    let exit = h.run(|cx| execute(cx, true));

    // Assert
    assert_eq!(exit, Exit::Success, "{}", h.err());
    assert_eq!(*h.world.installer.upgrades.borrow(), []);
    assert_eq!(
        *h.world.installer.packages_run.borrow(),
        [(b"own package".to_vec(), true)]
    );
}
