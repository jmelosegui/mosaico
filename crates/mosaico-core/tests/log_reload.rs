//! Changing `[logging]` while the daemon runs (#273).
//!
//! The logger is global and can only be set up once, so this file holds
//! a single test and gets a process of its own, where it starts empty.

use std::path::PathBuf;

use mosaico_core::log::{self, LogConfig};
use mosaico_core::{log_debug, log_info};

/// A fresh directory for this test's log.
fn log_dir() -> PathBuf {
    let dir = std::env::temp_dir()
        .join("mosaico-log-tests")
        .join(format!("reload-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn logging(enabled: bool, level: &str) -> LogConfig {
    LogConfig {
        enabled,
        level: level.into(),
        ..LogConfig::default()
    }
}

#[test]
fn a_reloaded_logging_section_applies_without_a_restart() {
    // Arrange -- #273: the daemon starts with logging off
    let dir = log_dir();
    log::init_in(&logging(false, "info"), &dir);
    log_info!("while off");

    // Act -- the user turns logging on at info, then lowers the level to
    // debug, then turns it off again, each time saving the config.
    log::reconfigure(&logging(true, "info"));
    log_debug!("debug at info");
    log_info!("info at info");
    log::reconfigure(&logging(true, "debug"));
    log_debug!("debug at debug");
    log::reconfigure(&logging(false, "debug"));
    log_info!("off again");

    // Assert
    let log = std::fs::read_to_string(dir.join("mosaico.log"))
        .expect("turning logging on creates the log file");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(log.contains("info at info"), "{log}");
    assert!(log.contains("debug at debug"), "{log}");
    assert!(!log.contains("while off"), "{log}");
    assert!(!log.contains("debug at info"), "{log}");
    assert!(!log.contains("off again"), "{log}");
}
