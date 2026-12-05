//! Turning the log on again after its file could not be opened at
//! startup (#273).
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
        .join(format!("init-retry-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn a_log_that_could_not_be_opened_at_startup_opens_when_the_config_is_reloaded() {
    // Arrange -- the daemon starts with logging on, but a directory
    // stands where the log file goes, so the file cannot be opened
    let dir = log_dir();
    let blocker = dir.join("mosaico.log");
    std::fs::create_dir_all(&blocker).expect("create the blocking directory");
    let config = LogConfig {
        enabled: true,
        ..LogConfig::default()
    };
    log::init_in(&config, &dir);
    std::fs::remove_dir(&blocker).expect("remove the blocking directory");

    // Act -- the user saves the same config again
    log::reconfigure(&config);
    log_info!("after the reload");

    // Assert
    let log = std::fs::read_to_string(&blocker).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(log.contains("after the reload"), "{log}");
}
