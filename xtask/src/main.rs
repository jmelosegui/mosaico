//! `cargo xtask`: development tasks for Mosaico.
//!
//! - `metrics [--bless]` checks the committed metrics baselines, or
//!   records new ones. See [`xtask::metrics`].
//! - `size` builds the release binaries and reports their sizes.
//!   See [`xtask::size`].
//! - `imports [--no-build]` checks that the release binaries import only
//!   libraries that ship with Windows. See [`xtask::imports`].
//! - `msi [--version X.Y.Z] [--no-build]` builds the Windows installer.
//!   See [`xtask::msi`].

use std::env;
use std::path::Path;
use std::process::ExitCode;

use xtask::{imports, metrics, msi, size};

const USAGE: &str = "usage: cargo xtask metrics [--bless] | cargo xtask size | cargo xtask imports [--no-build] | cargo xtask msi [--version X.Y.Z] [--no-build]";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the workspace root");
    let passed = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["metrics"] => metrics::run(root, false),
        ["metrics", "--bless"] => metrics::run(root, true),
        ["size"] => size::run(root),
        ["imports"] => imports::run(root, true),
        ["imports", "--no-build"] => imports::run(root, false),
        ["msi", rest @ ..] => match msi::Options::parse(rest) {
            Ok(options) => msi::run(root, &options),
            Err(e) => {
                eprintln!("{e}\n{USAGE}");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
