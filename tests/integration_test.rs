use pretty_assertions::assert_eq;
use sigmaos_date::{format_time, parse_compact};

#[test]
fn formats_epoch() {
    let s = format_time(0, "%Y-%m-%d %H:%M:%S");
    assert_eq!(s, "1970-01-01 00:00:00");
}

#[test]
fn formats_known() {
    // 2024-02-29 12:30:45 UTC
    let t = 1709214645;
    let s = format_time(t, "%Y-%m-%d %H:%M:%S");
    assert_eq!(s, "2024-02-29 12:30:45");
}

#[test]
fn parses_compact() {
    // 20240101120000
    assert!(parse_compact("20240101120000").is_some());
    assert!(parse_compact("0101120000").is_some());
}
