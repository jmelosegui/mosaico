//! Upgrading mosaico through winget, for
//! [`RenameInstaller::upgrade_with_manager`](super::RenameInstaller).
//!
//! The MSI is published in the winget catalog as `jmelosegui.mosaico`.
//! Winget stops mosaico, runs the package and starts it again, and winget
//! only replaces the files once the process that started it has exited,
//! so the upgrade runs in a console window of its own. The window closes
//! when winget succeeds and waits for a key when it fails, so the user can
//! read why.
//!
//! Winget does not upgrade to the version that is installed, so a
//! reinstall is a forced `winget install` of that version, which runs the
//! MSI again with the properties that make it write every file again.

use std::io;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

use mosaico_core::{Error, Result};

use crate::error::OrPlatform;

/// The id of the package in the winget catalog.
const PACKAGE_ID: &str = "jmelosegui.mosaico";

/// `CREATE_NEW_CONSOLE`: the process gets a console window of its own.
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

/// `CREATE_NO_WINDOW`: a console program runs without showing a window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Starts `winget upgrade` to `version` in a new console window, or a
/// forced `winget install` of it with `reinstall`, without waiting.
/// `Ok(false)` when winget is not on this machine.
pub(super) fn upgrade(version: &str, reinstall: bool) -> Result<bool> {
    let line = upgrade_command(version, reinstall)?;

    let probe = Command::new("winget")
        .arg("--version")
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match probe {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        probed => {
            probed.or_platform("look for winget")?;
        }
    }

    Command::new("cmd")
        .creation_flags(CREATE_NEW_CONSOLE)
        .raw_arg(format!("/c \"{line}\""))
        .spawn()
        .or_platform("start winget")?;
    Ok(true)
}

/// The command line that upgrades to `version`, or installs it again
/// with `reinstall`, closing its window when it succeeds and keeping it
/// open when it fails.
///
/// The version comes from the network and ends up in a command line, so
/// only digits and dots are accepted.
fn upgrade_command(version: &str, reinstall: bool) -> Result<String> {
    let plain = !version.is_empty() && version.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    if !plain {
        return Err(Error::platform(
            "start winget",
            format!("'{version}' is not a version"),
        ));
    }
    let package = format!("--id {PACKAGE_ID} --exact --source winget --version {version}");
    let agreements = "--accept-source-agreements --accept-package-agreements";
    Ok(if reinstall {
        // The same version is installed already: `--force` makes winget
        // run the MSI anyway, and the properties make it write every file
        // again, as `run_package` does.
        format!(
            "winget install {package} --force \
             --custom \"REINSTALL=ALL REINSTALLMODE=vamus\" {agreements} || pause"
        )
    } else {
        format!("winget upgrade {package} {agreements} || pause")
    })
}

#[cfg(test)]
#[path = "install_winget_tests.rs"]
mod tests;
