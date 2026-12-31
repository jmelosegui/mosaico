//! GitHub and the platform's installer, faked, for the commands that
//! look up and install releases.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use mosaico_core::http::{self, HttpClient};
use mosaico_core::update::Installer;
use mosaico_core::{Error, Result};

/// The file name of the release archive in the fake world.
pub const ASSET: &str = "mosaico-test-os.zip";

/// The file name of the installer package of the release in the fake
/// world.
pub const PACKAGE: &str = "mosaico-test-os.pkg";

/// The file name of the mosaico executable in that archive.
pub const BINARY: &str = "mosaico-test";

/// The file name of the settings app in that archive and beside the
/// mosaico executable.
pub const SETTINGS: &str = "mosaico-test-settings";

/// GitHub in the fake world. It cannot be reached until a release is
/// published.
#[derive(Default)]
pub struct Releases {
    /// The tag of the latest release.
    latest: RefCell<Option<String>>,
    /// The files attached to the latest release, by name.
    assets: RefCell<HashMap<String, Vec<u8>>>,
    /// The files attached to other releases, by tag and name.
    tagged: RefCell<HashMap<(String, String), Vec<u8>>>,
    /// The package catalog's listing, as its path and the JSON it
    /// answers with.
    catalog: RefCell<Option<(String, String)>>,
    /// How many requests were sent, answered or not.
    pub requests: Cell<usize>,
}

impl Releases {
    /// Publishes a release tagged `tag` as the latest.
    pub fn publish(&self, tag: &str) {
        *self.latest.borrow_mut() = Some(tag.to_string());
    }

    /// Attaches a file named `name` to the latest release.
    pub fn attach(&self, name: &str, content: Vec<u8>) {
        self.assets.borrow_mut().insert(name.to_string(), content);
    }

    /// Attaches a file named `name` to the release tagged `tag`, which
    /// need not be the latest.
    pub fn attach_to(&self, tag: &str, name: &str, content: Vec<u8>) {
        self.tagged
            .borrow_mut()
            .insert((tag.to_string(), name.to_string()), content);
    }

    /// Lists `versions` in the package catalog at `path`, the folders
    /// GitHub's contents API shows for it.
    pub fn list_catalog(&self, path: &str, versions: &[&str]) {
        let entries: Vec<String> = versions
            .iter()
            .map(|version| format!(r#"{{"name":"{version}","type":"dir"}}"#))
            .collect();
        let json = format!("[{}]", entries.join(","));
        *self.catalog.borrow_mut() = Some((path.to_string(), json));
    }
}

impl HttpClient for Releases {
    fn get_bytes(&self, host: &str, path: &str, _timeout: Duration) -> Result<Vec<u8>> {
        self.requests.set(self.requests.get() + 1);
        let url = http::url(host, path);
        if let Some((listing, json)) = self.catalog.borrow().as_ref()
            && path == listing
        {
            return Ok(json.clone().into_bytes());
        }
        if let Some(rest) = path.strip_prefix("/jmelosegui/mosaico/releases/download/")
            && let Some((tag, name)) = rest.split_once('/')
            && let Some(content) = self
                .tagged
                .borrow()
                .get(&(tag.to_string(), name.to_string()))
        {
            return Ok(content.clone());
        }
        let Some(tag) = self.latest.borrow().clone() else {
            return Err(Error::http_request(&url, "send the request", "no network"));
        };
        if path.ends_with("/releases/latest") {
            return Ok(format!(r#"{{"tag_name":"{tag}"}}"#).into_bytes());
        }
        let download = format!("/jmelosegui/mosaico/releases/download/{tag}/");
        if let Some(name) = path.strip_prefix(&download)
            && let Some(content) = self.assets.borrow().get(name)
        {
            return Ok(content.clone());
        }
        Err(Error::http_status(&url, 404))
    }
}

/// The platform's installer in the fake world. It records what it would
/// install instead of writing a file.
#[derive(Default)]
pub struct FakeInstaller {
    /// The executables replaced, in order, and what they were replaced
    /// with.
    pub replaced: RefCell<Vec<(PathBuf, Vec<u8>)>>,
    /// Error replacing fails with, if any, and the file name it fails
    /// on; every file when that is `None`.
    pub error: RefCell<Option<(String, Option<&'static str>)>>,
    /// Whether this platform cannot update itself.
    pub unsupported: Cell<bool>,
    /// The folder the installer package installed mosaico into, if it is
    /// installed.
    pub package_folder: RefCell<Option<PathBuf>>,
    /// The packages run, in order, and whether each was run to reinstall.
    pub packages_run: RefCell<Vec<(Vec<u8>, bool)>>,
    /// Error running a package fails with, if any.
    pub package_error: RefCell<Option<String>>,
    /// The executables a process runs from.
    pub running: RefCell<Vec<PathBuf>>,
    /// The executables moved aside because a process ran from them, in
    /// order.
    pub set_aside: RefCell<Vec<PathBuf>>,
    /// The executables whose leftovers were removed, in order.
    pub cleaned: RefCell<Vec<PathBuf>>,
    /// The path of the package catalog's listing, if the platform has a
    /// catalog.
    pub catalog: RefCell<Option<&'static str>>,
    /// What asking the package manager to upgrade answers with: `None`
    /// when there is no package manager, an error message when it cannot
    /// be started.
    pub manager: RefCell<Option<std::result::Result<(), String>>>,
    /// The versions the package manager was asked to upgrade to, in
    /// order.
    pub upgrades: RefCell<Vec<(String, bool)>>,
}

impl FakeInstaller {
    /// Fails as a platform that cannot update itself does, if it is one.
    fn supported(&self) -> Result<()> {
        if self.unsupported.get() {
            return Err(Error::Unsupported("self-update"));
        }
        Ok(())
    }
}

impl Installer for FakeInstaller {
    fn asset_name(&self) -> Result<&str> {
        self.supported()?;
        Ok(ASSET)
    }

    fn binary_name(&self) -> &str {
        BINARY
    }

    fn settings_name(&self) -> &str {
        SETTINGS
    }

    fn replace(&self, exe: &Path, binary: &[u8]) -> Result<()> {
        self.supported()?;
        if let Some((error, on)) = self.error.borrow().clone()
            && on.is_none_or(|name| exe.file_name() == Some(name.as_ref()))
        {
            return Err(Error::platform("write the new executable", error));
        }
        self.replaced
            .borrow_mut()
            .push((exe.to_path_buf(), binary.to_vec()));
        Ok(())
    }

    fn remove_leftovers(&self, exe: &Path) -> Result<()> {
        self.cleaned.borrow_mut().push(exe.to_path_buf());
        Ok(())
    }

    fn package_name(&self) -> Result<&str> {
        self.supported()?;
        Ok(PACKAGE)
    }

    fn package_folder(&self) -> Option<PathBuf> {
        self.package_folder.borrow().clone()
    }

    fn run_package(&self, package: &[u8], reinstall: bool) -> Result<()> {
        if let Some(error) = self.package_error.borrow().clone() {
            return Err(Error::platform("start the installer", error));
        }
        self.packages_run
            .borrow_mut()
            .push((package.to_vec(), reinstall));
        Ok(())
    }

    fn set_aside_if_running(&self, exe: &Path) -> Result<bool> {
        if !self.running.borrow().iter().any(|running| running == exe) {
            return Ok(false);
        }
        self.set_aside.borrow_mut().push(exe.to_path_buf());
        Ok(true)
    }

    fn catalog_listing(&self) -> Option<&str> {
        *self.catalog.borrow()
    }

    fn upgrade_with_manager(&self, version: &str, reinstall: bool) -> Result<bool> {
        match self.manager.borrow().clone() {
            None => Ok(false),
            Some(Err(error)) => Err(Error::platform("start the package manager", error)),
            Some(Ok(())) => {
                self.upgrades
                    .borrow_mut()
                    .push((version.to_string(), reinstall));
                Ok(true)
            }
        }
    }
}
