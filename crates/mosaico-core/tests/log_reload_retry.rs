//! Turning the log on again after its file could not be opened (#273).
//!
//! The logger is global and can only be set up once, so this file holds
//! a single test and gets a process of its own, where it starts empty.

use std::path::PathBuf;

use mosaico_core::log::{self, LogConfig};
use mosaico_core::log_info;

/// A fresh directory for this test's log.
fn log_dir() -> PathBuf {
    let dir = std::env::temp_dir()
        .join("mosaico-log-tests")
        .join(format!("reload-retry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn logging(enabled: bool) -> LogConfig {
    LogConfig {
        enabled,
        ..LogConfig::default()
    }
}

#[test]
fn a_log_that_could_not_be_opened_opens_when_the_config_is_reloaded() {
    // Arrange -- logging is off, and a directory stands where the log
    // file goes, so turning it on cannot open the file
    let dir = log_dir();
    log::init_in(&logging(false), &dir);
    let blocker = dir.join("mosaico.log");
    std::fs::create_dir_all(&blocker).expect("create the blocking directory");
    log::reconfigure(&logging(true));
    std::fs::remove_dir(&blocker).expect("remove the blocking directory");

    // Act -- the user saves the same config again
    log::reconfigure(&logging(true));
    log_info!("after the second reload");

    // Assert
    let log = std::fs::read_to_string(&blocker).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(log.contains("after the second reload"), "{log}");
}
