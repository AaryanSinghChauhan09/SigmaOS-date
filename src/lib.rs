//! date — print or set the system date and time.
#![forbid(unsafe_code)]

use std::time::{SystemTime, UNIX_EPOCH};

/// Get current unix time.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Format unix time with strftime-like format.
/// Supports %Y %m %d %H %M %S %a %A %b %B %e %j %p %I %Z %z %s %F %T %% %n %t
pub fn format_time(t: i64, fmt: &str) -> String {
    let days = t.div_euclid(86400);
    let secs = t.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    let (hh, mm, ss) = (secs / 3600, (secs % 3600) / 60, secs % 60);
    let jan1 = days_from_civil(y, 1, 1);
    let doy = days - jan1 + 1;
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let months_full = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let weekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let weekdays_full = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    // weekday: 1970-01-01 was Thursday(4)
    let wday = ((days + 4).rem_euclid(7)) as usize;
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let Some(&n) = chars.peek() else {
            out.push('%');
            break;
        };
        chars.next();
        match n {
            '%' => out.push('%'),
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'Y' => out.push_str(&format!("{y:04}")),
            'y' => out.push_str(&format!("{:02}", y.rem_euclid(100))),
            'm' => out.push_str(&format!("{m:02}")),
            'd' => out.push_str(&format!("{d:02}")),
            'e' => out.push_str(&format!("{d:2}")),
            'H' => out.push_str(&format!("{hh:02}")),
            'I' => {
                let h12 = if hh % 12 == 0 { 12 } else { hh % 12 };
                out.push_str(&format!("{h12:02}"));
            }
            'M' => out.push_str(&format!("{mm:02}")),
            'S' => out.push_str(&format!("{ss:02}")),
            'a' => out.push_str(weekdays[wday]),
            'A' => out.push_str(weekdays_full[wday]),
            'b' | 'h' => out.push_str(months[(m - 1) as usize]),
            'B' => out.push_str(months_full[(m - 1) as usize]),
            'j' => out.push_str(&format!("{doy:03}")),
            'p' => out.push_str(if hh < 12 { "AM" } else { "PM" }),
            'P' => out.push_str(if hh < 12 { "am" } else { "pm" }),
            's' => out.push_str(&t.to_string()),
            'F' => out.push_str(&format!("{y:04}-{m:02}-{d:02}")),
            'T' => out.push_str(&format!("{hh:02}:{mm:02}:{ss:02}")),
            'D' => out.push_str(&format!("{m:02}/{d:02}/{y:02}")),
            'R' => out.push_str(&format!("{hh:02}:{mm:02}")),
            'Z' => out.push_str("UTC"),
            'z' => out.push_str("+0000"),
            'c' => out.push_str(&format!(
                "{} {} {:2} {:02}:{:02}:{:02} {:04}",
                weekdays[wday],
                months[(m - 1) as usize],
                d,
                hh,
                mm,
                ss,
                y
            )),
            'x' => out.push_str(&format!("{m:02}/{d:02}/{y:04}")),
            'X' => out.push_str(&format!("{hh:02}:{mm:02}:{ss:02}")),
            _ => {
                out.push('%');
                out.push(n);
            }
        }
    }
    out
}

/// Parse "[[CC]YY]MMDDhhmm[.ss]" format used by touch/date -d.
pub fn parse_compact(s: &str) -> Option<i64> {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 || digits.len() > 14 {
        return None;
    }
    // Try to detect: 8=MMDDhhmm? Actually POSIX touch format is [[YY]YY]MMDDhhmm[.ss]
    // For 8 digits: MMDDhhmm; 10: YYMMDDhhmm; 12: YYMMDDhhmmss? Actually .ss separate
    // Handle common cases:
    let (year, month, day, hour, min, sec) = match digits.len() {
        8 => {
            // MMDDhhmm — year = current
            let now_y = civil_from_days(now().div_euclid(86400)).0;
            (
                now_y,
                digits[0..2].parse::<i64>().ok()?,
                digits[2..4].parse::<i64>().ok()?,
                digits[4..6].parse::<i64>().ok()?,
                digits[6..8].parse::<i64>().ok()?,
                0,
            )
        }
        10 => {
            // YYMMDDhhmm
            let yy: i64 = digits[0..2].parse::<i64>().ok()?;
            let y = if yy < 69 { 2000 + yy } else { 1900 + yy };
            (
                y,
                digits[2..4].parse::<i64>().ok()?,
                digits[4..6].parse::<i64>().ok()?,
                digits[6..8].parse::<i64>().ok()?,
                digits[8..10].parse::<i64>().ok()?,
                0,
            )
        }
        12 => {
            // YYMMDDhhmmss
            let yy: i64 = digits[0..2].parse::<i64>().ok()?;
            let y = if yy < 69 { 2000 + yy } else { 1900 + yy };
            (
                y,
                digits[2..4].parse::<i64>().ok()?,
                digits[4..6].parse::<i64>().ok()?,
                digits[6..8].parse::<i64>().ok()?,
                digits[8..10].parse::<i64>().ok()?,
                digits[10..12].parse::<i64>().ok()?,
            )
        }
        14 => {
            // YYYYMMDDhhmmss
            (
                digits[0..4].parse().ok()?,
                digits[4..6].parse::<i64>().ok()?,
                digits[6..8].parse::<i64>().ok()?,
                digits[8..10].parse::<i64>().ok()?,
                digits[10..12].parse::<i64>().ok()?,
                digits[12..14].parse::<i64>().ok()?,
            )
        }
        _ => return None,
    };
    let days = days_from_civil(year, month as u32, day as u32);
    Some(days * 86400 + hour as i64 * 3600 + min as i64 * 60 + sec as i64)
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
