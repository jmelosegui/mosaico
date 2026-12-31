//! Updating a mosaico the platform's installer package installed.
//!
//! The package owns those files, so replacing them by hand would leave
//! the installer recording an older version than the one installed, and
//! the next upgrade or uninstall confused. Instead, `mosaico update` asks
//! the platform's package manager to upgrade to the version its catalog
//! has, or to install the installed version again for `--force`. Without
//! a package manager it downloads the release's package and starts it. The
//! package's own hooks (see `installer_hook.rs`) stop the daemon, replace
//! the files and start the new daemon again if it was running. This
//! process exits right away, so the file it runs from is free by then.

use mosaico_core::update;

use super::context::{Context, Exit, complain, say};

/// Has the package manager install `tag`, or downloads `tag`'s installer
/// package and starts it when there is none, reinstalling when `reinstall`
/// is set, as for `update --force` on the latest version. The package
/// manager is only asked for a version that is `listed` as available.
pub fn execute(cx: &mut Context, tag: &str, reinstall: bool, listed: bool) -> Exit {
    let version = tag.strip_prefix('v').unwrap_or(tag);
    let managed = if listed {
        cx.installer.upgrade_with_manager(version, reinstall)
    } else {
        Ok(false)
    };
    match managed {
        Ok(true) => {
            let doing = if reinstall {
                "reinstalling mosaico"
            } else {
                "upgrading mosaico to"
            };
            say!(
                cx,
                "The package manager is {doing} {tag} in its own window: it stops mosaico and starts it again if it was running."
            );
            return Exit::Success;
        }
        Ok(false) => {}
        Err(e) => {
            complain!(cx, "Error: {e}");
            return Exit::Failure;
        }
    }

    say!(cx, "Downloading the installer for {tag}...");
    let package = match update::download_package(cx.http, cx.installer, tag) {
        Ok(package) => package,
        Err(e) => {
            complain!(cx, "Error: {e}");
            return Exit::Failure;
        }
    };

    if let Err(e) = cx.installer.run_package(&package, reinstall) {
        complain!(cx, "Error: {e}");
        return Exit::Failure;
    }
    say!(
        cx,
        "The installer is running: it stops mosaico, installs {tag} and starts mosaico again if it was running."
    );
    Exit::Success
}

#[cfg(test)]
#[path = "tests/update_package_tests.rs"]
mod tests;
