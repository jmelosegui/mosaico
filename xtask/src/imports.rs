//! `cargo xtask imports`: checks that the release binaries import only
//! libraries that ship with Windows, so they start on a machine where
//! nothing else was installed.
//!
//! A binary that imports the Visual C++ runtime installs fine and then
//! fails to start wherever the redistributable is missing.

use std::fs;
use std::path::Path;

use crate::{cargo, size};

mod image;

pub use image::imported_libraries;

/// The binaries a release ships.
const BINARIES: [&str; 2] = ["mosaico", "mosaico-settings"];

/// Libraries every supported Windows has, in lower case and without the
/// extension. API sets (`api-ms-win-...`) are matched by prefix.
const SHIPPED: [&str; 31] = [
    "advapi32",
    "bcrypt",
    "bcryptprimitives",
    "combase",
    "comctl32",
    "comdlg32",
    "crypt32",
    "d3d11",
    "dbghelp",
    "dcomp",
    "dwmapi",
    "dxgi",
    "gdi32",
    "imm32",
    "kernel32",
    "ntdll",
    "ole32",
    "oleaut32",
    "opengl32",
    "propsys",
    "secur32",
    "shcore",
    "shell32",
    "shlwapi",
    "uiautomationcore",
    "user32",
    "userenv",
    "uxtheme",
    "version",
    "winhttp",
    "ws2_32",
];

/// Builds the release binaries, unless `build` is false, and checks the
/// libraries each one imports. Returns whether every binary could be
/// read and imports only libraries that ship with Windows.
pub fn run(root: &Path, build: bool) -> bool {
    if build && !built(root) {
        return false;
    }
    let mut passed = true;
    for name in BINARIES {
        passed &= check(&size::release_binary(root, name));
    }
    passed
}

fn built(root: &Path) -> bool {
    match cargo(root).args(["build", "--release", "--quiet"]).status() {
        Ok(status) => status.success(),
        Err(e) => {
            eprintln!("could not build the release binaries: {e}");
            false
        }
    }
}

/// Prints the verdict for one binary and returns whether it passed.
fn check(binary: &Path) -> bool {
    let file = binary.file_name().map_or_default(|n| n.to_string_lossy());
    let bytes = match fs::read(binary) {
        Ok(bytes) => bytes,
        Err(e) => {
            println!("{file}: not checked, could not read it: {e}");
            return false;
        }
    };
    let Some(libraries) = imported_libraries(&bytes) else {
        println!("{file}: not a Windows program, nothing to check");
        return true;
    };
    let missing = not_shipped(&libraries);
    if missing.is_empty() {
        println!(
            "{file}: imports {} libraries, all ship with Windows",
            libraries.len()
        );
        return true;
    }
    println!(
        "{file}: imports libraries that do not ship with Windows: {}",
        missing.join(", ")
    );
    println!("  It will not start on a machine where they were never installed.");
    println!(
        "  If one does ship with every supported Windows, add it to SHIPPED in xtask/src/imports.rs."
    );
    false
}

/// The libraries among `libraries` that a clean Windows does not have.
pub fn not_shipped(libraries: &[String]) -> Vec<String> {
    libraries
        .iter()
        .filter(|library| !ships_with_windows(library))
        .cloned()
        .collect()
}

fn ships_with_windows(library: &str) -> bool {
    let name = library.to_ascii_lowercase();
    let name = name.strip_suffix(".dll").unwrap_or(&name);
    name.starts_with("api-ms-win-") || SHIPPED.contains(&name)
}

#[cfg(test)]
#[path = "imports_tests.rs"]
mod tests;
