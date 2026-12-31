//! Self-update command: downloads and installs the newest version.
//!
//! The newest version is the one the platform's package catalog has, or
//! the latest GitHub release when the platform has no catalog. The
//! command stops the daemon if running, downloads that version's release
//! archive, has the platform replace the settings app and the running
//! binary with the ones in it, and restarts the daemon if it was running
//! before the update. A mosaico installed by the platform's installer
//! package is updated by the platform's package manager, or by running
//! the release's package, instead, see `update_package.rs`.

use std::fmt::Display;

use mosaico_core::update;

use super::context::{Context, Exit, complain, say};

/// Runs the full update cycle.
pub fn execute(cx: &mut Context, force: bool) -> Exit {
    // 1. Check for update.
    let _ = write!(cx.out, "Checking for updates...");
    let tag = match update::available_tag(cx.http, cx.installer) {
        Ok(t) => t,
        Err(_) => {
            say!(cx, " failed.");
            let source = match cx.installer.catalog_listing() {
                Some(_) => "the package catalog on GitHub",
                None => "GitHub",
            };
            complain!(cx, "Error: could not reach {source} to check for updates.");
            return Exit::Failure;
        }
    };

    let local = env!("CARGO_PKG_VERSION");
    let is_update = update::is_newer_tag(&tag, local);

    if !is_update && !force {
        say!(cx, "");
        say!(cx, "You are already on the latest version (v{local}).");
        return Exit::Success;
    }

    // A forced reinstall puts the running version back, also when the
    // newest available one is older: the catalog can be behind a release.
    let running = format!("v{local}");
    let listed = is_update || tag == running;
    let tag = if is_update { tag } else { running };

    if is_update {
        say!(cx, " v{local} -> {tag}.");
    } else {
        say!(cx, " reinstalling v{local}.");
    }

    // 2. A mosaico the platform's installer package installed is updated
    // by that package, which stops and restarts the daemon itself.
    if let Ok(exe) = (cx.current_exe)()
        && update::is_packaged(cx.installer, cx.files, &exe)
    {
        return super::update_package::execute(cx, &tag, !is_update, listed);
    }

    // 3. Make sure this platform can install it before stopping anything.
    if let Err(e) = cx.installer.asset_name() {
        return fail(cx, e, false);
    }

    // 4. Stop daemon if running.
    let daemon_was_running = cx.daemon.is_running();
    if daemon_was_running {
        say!(cx, "Stopping daemon...");
        super::stop::execute(cx);
    }

    // 5. Download this platform's release and take the binaries out of it.
    say!(cx, "Downloading {tag}...");
    let binaries = match update::download_binaries(cx.http, cx.installer, &tag) {
        Ok(binaries) => binaries,
        Err(e) => return fail(cx, e, daemon_was_running),
    };

    // 6. Replace the settings app, then the running binary, so a failure
    // leaves the old mosaico in place.
    let current_exe = match (cx.current_exe)() {
        Ok(p) => p,
        Err(e) => {
            let reason = format!("cannot determine current exe path: {e}");
            return fail(cx, reason, daemon_was_running);
        }
    };
    let settings_exe = current_exe.with_file_name(cx.installer.settings_name());

    say!(cx, "Installing to {}...", current_exe.display());
    let installed = cx
        .installer
        .replace(&settings_exe, &binaries.settings)
        .and_then(|()| cx.installer.replace(&current_exe, &binaries.mosaico));
    if let Err(e) = installed {
        return fail(cx, e, daemon_was_running);
    }

    if is_update {
        say!(cx, "Updated successfully: v{local} -> {tag}.");
    } else {
        say!(cx, "Reinstalled v{local}.");
    }

    // 7. Restart daemon if it was running, as the version just installed.
    if daemon_was_running {
        say!(cx, "Restarting daemon...");
        let installed = tag.strip_prefix('v').unwrap_or(&tag);
        return super::start::announced_as(cx, installed);
    }
    Exit::Success
}

/// Reports why the update failed and, when the daemon was stopped for
/// it, how to get it back.
fn fail(cx: &mut Context, reason: impl Display, daemon_was_running: bool) -> Exit {
    complain!(cx, "Error: {reason}");
    if daemon_was_running {
        complain!(cx, "The daemon was stopped before the update failed.");
        complain!(
            cx,
            "Run 'mosaico start' to restart with the current version."
        );
    }
    Exit::Failure
}

#[cfg(test)]
#[path = "tests/update_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/update_restart_tests.rs"]
mod restart_tests;

#[cfg(test)]
#[path = "tests/update_catalog_tests.rs"]
mod catalog_tests;
