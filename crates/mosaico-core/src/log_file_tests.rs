use super::*;

fn limit(max_file_mb: u64) -> LogConfig {
    LogConfig {
        max_file_mb,
        ..LogConfig::default()
    }
}

#[test]
fn a_size_limit_too_large_to_count_in_bytes_saturates() {
    // Act -- 2^44 MB is 2^64 bytes, one past what a u64 holds
    let bytes = max_bytes(&limit(1 << 44));

    // Assert -- never wrapped to 0, which would turn rotation off
    assert_eq!(bytes, u64::MAX);
}

#[test]
fn a_size_limit_in_megabytes_is_counted_in_bytes() {
    // Act
    let bytes = max_bytes(&limit(10));

    // Assert
    assert_eq!(bytes, 10 * 1024 * 1024);
}
