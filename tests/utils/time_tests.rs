use qdrant_challenge::utils::time::format_duration;
use std::time::Duration;

#[test]
fn test_format_duration_seconds() {
    let duration = Duration::from_secs(45);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "45s");
}

#[test]
fn test_format_duration_minutes_seconds() {
    let duration = Duration::from_secs(75);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1m 15s");
}

#[test]
fn test_format_duration_hours_minutes_seconds() {
    let duration = Duration::from_secs(3725);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1h 2m 5s");
}

#[test]
fn test_format_duration_days_hours_minutes_seconds() {
    let duration = Duration::from_secs(90125);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1d 1h 2m 5s");
}

#[test]
fn test_format_duration_zero() {
    let duration = Duration::from_secs(0);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "0s");
}

#[test]
fn test_format_duration_exact_minute() {
    let duration = Duration::from_secs(60);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1m 0s");
}

#[test]
fn test_format_duration_exact_hour() {
    let duration = Duration::from_secs(3600);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1h 0m 0s");
}

#[test]
fn test_format_duration_exact_day() {
    let duration = Duration::from_secs(86400);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1d 0h 0m 0s");
}

#[test]
fn test_format_duration_multiple_days() {
    let duration = Duration::from_secs(259200);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "3d 0h 0m 0s");
}

#[test]
fn test_format_duration_complex() {
    let duration = Duration::from_secs(273945);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "3d 4h 5m 45s");
}

#[test]
fn test_format_duration_large_values() {
    let duration = Duration::from_secs(999999);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "11d 13h 46m 39s");
}

#[test]
fn test_format_duration_only_minutes() {
    let duration = Duration::from_secs(1800);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "30m 0s");
}

#[test]
fn test_format_duration_only_hours() {
    let duration = Duration::from_secs(7200);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "2h 0m 0s");
}

#[test]
fn test_format_duration_with_milliseconds() {
    let duration = Duration::from_millis(65500);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1m 5s");
}

#[test]
fn test_format_duration_microseconds_ignored() {
    let duration = Duration::from_micros(5_000_000);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "5s");
}

#[test]
fn test_format_duration_very_small() {
    let duration = Duration::from_millis(500);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "0s");
}

#[test]
fn test_format_duration_boundary_cases() {
    let duration = Duration::from_secs(59);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "59s");
    
    let duration = Duration::from_secs(61);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1m 1s");
    
    let duration = Duration::from_secs(3599);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "59m 59s");
    
    let duration = Duration::from_secs(3601);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1h 0m 1s");
}

#[test]
fn test_format_duration_multiple_units() {
    let duration = Duration::from_secs(93784);
    let formatted = format_duration(duration);
    assert_eq!(formatted, "1d 2h 3m 4s");
}