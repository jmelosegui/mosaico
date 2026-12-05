//! Changing the size limit of the log while the daemon runs (#273).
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
        .join(format!("reload-size-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn logging(max_file_mb: u64) -> LogConfig {
    LogConfig {
        enabled: true,
        max_file_mb,
        ..LogConfig::default()
    }
}

#[test]
fn a_reloaded_size_limit_applies_to_the_open_log() {
    // Arrange -- a limit no line here reaches, then one far too large to
    // count in bytes, which must not stop the log or its rotation
    let dir = log_dir();
    log::init_in(&logging(1024), &dir);
    log::reconfigure(&logging(1 << 44));
    log_info!("with a huge limit");

    // Act -- the user lowers the limit to 1 MB and the log grows past it
    log::reconfigure(&logging(1));
    let filler = "x".repeat(1024);
    for _ in 0..1100 {
        log_info!("{filler}");
    }
    log_info!("after the rotation");

    // Assert
    let rotated = std::fs::read_to_string(dir.join("mosaico.log.1"))
        .expect("the lowered limit rotates the log");
    let log = std::fs::read_to_string(dir.join("mosaico.log")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(rotated.contains("with a huge limit"));
    assert!(log.contains("after the rotation"), "{log}");
}
