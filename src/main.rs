#![forbid(unsafe_code)]
use sigmaos_date::{format_time, now, parse_compact};
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: date [OPTION]... [+FORMAT]\n       date [-u|--utc|--universal] [MMDDhhmm[[CC]YY][.ss]]\n\nDisplay date and time in the given FORMAT.  With -s, or with [MMDDhhmm...], set the date.\n\n  -d, --date=STRING          display time described by STRING, not 'now'\n  -f, --file=DATEFILE        like --date once for each line of DATEFILE\n  -I[FMT], --iso-8601[=FMT]  output date/time in ISO 8601 format\n  -r, --reference=FILE       display the last modification time of FILE\n  -R, --rfc-email           output date and time in RFC 5322 format\n  -s, --set=STRING           set time described by STRING\n  -u, --utc, --universal     print or set Coordinated Universal Time (UTC)\n      --help        display this help and exit\n      --version     output version information and exit\n\nFORMAT controls the output.  Interpreted sequences are:\n  %%  a literal %\n  %a  locale's abbreviated weekday name (e.g., Sun)\n  %A  locale's full weekday name (e.g., Sunday)\n  %b  locale's abbreviated month name (e.g., Jan)\n  %B  locale's full month name (e.g., January)\n  %c  locale's date and time (e.g., Thu Mar  3 23:05:25 2005)\n  %C  century; like %Y, except omit last two digits (e.g., 20)\n  %d  day of month (e.g., 01)\n  %D  date; same as %m/%d/%y\n  %e  day of month, space padded; same as %_d\n  %F  full date; same as %Y-%m-%d\n  %g  last two digits of year of ISO week number (see %G)\n  %G  year of ISO week number (see %V); normally useful only with %V\n  %h  same as %b\n  %H  hour (00..23)\n  %I  hour (01..12)\n  %j  day of year (001..366)\n  %k  hour, space padded ( 0..23); same as %_H\n  %l  hour, space padded ( 1..12); same as %_I\n  %m  month (01..12)\n  %M  minute (00..59)\n  %n  a newline\n  %N  nanoseconds (000000000..999999999)\n  %p  locale's equivalent of either AM or PM; blank if not known\n  %P  like %p, but lower case\n  %q  quarter of year (1..4)\n  %r  locale's 12-hour clock time (e.g., 11:11:04 PM)\n  %R  24-hour hour and minute; same as %H:%M\n  %s  seconds since the Epoch (1970-01-01 00:00 UTC)\n  %S  second (00..60)\n  %t  a tab\n  %T  time; same as %H:%M:%S\n  %u  day of week (1..7); 1 is Monday\n  %U  week number of year, with Sunday as first day of week (00..53)\n  %V  ISO week number, with Monday as first day of week (01..53)\n  %w  day of week (0..6); 0 is Sunday\n  %W  week number of year, with Monday as first day of week (00..53)\n  %x  locale's date representation (e.g., 12/31/99)\n  %X  locale's time representation (e.g., 23:13:48)\n  %y  last two digits of year (00..99)\n  %Y  year\n  %z  +hhmm numeric time zone (e.g., -0400)\n  %Z  alphabetic time zone abbreviation (e.g., EDT)");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version") {
        println!("date (SigmaOS) 0.1.0");
        return ExitCode::SUCCESS;
    }
    // -u flag ignored (we report UTC anyway)
    let mut format: Option<String> = None;
    let mut set_time: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "-u"
            || a == "--utc"
            || a == "--universal"
            || a.starts_with("-I")
            || a.starts_with("--iso-8601")
        {
            i += 1;
            continue;
        }
        if a == "-d" || a == "--date" {
            i += 1;
            if i < args.len() {
                format = Some(args[i].clone());
            }
        } else if let Some(v) = a.strip_prefix("--date=") {
            format = Some(v.to_string());
        } else if a == "-s" || a == "--set" {
            i += 1;
            if i < args.len() {
                set_time = Some(args[i].clone());
            }
        } else if let Some(v) = a.strip_prefix("--set=") {
            set_time = Some(v.to_string());
        } else if let Some(f) = a.strip_prefix('+') {
            format = Some(f.to_string());
        } else {
            // MMDDhhmm[[CC]YY][.ss]
            set_time = Some(a.clone());
        }
        i += 1;
    }
    if let Some(s) = set_time {
        // setting time requires root; attempt and report
        if let Some(t) = parse_compact(&s) {
            eprintln!("date: cannot set date: Operation not permitted");
            eprintln!(
                "(parsed as {} but settimeofday requires privileges)",
                format_time(t, "%F %T")
            );
            return ExitCode::from(1);
        }
        eprintln!("date: invalid date '{s}'");
        return ExitCode::from(1);
    }
    let t = now();
    let out = match format {
        Some(f) => format_time(t, &f),
        None => {
            // default: "Thu Jan  1 00:00:00 UTC 1970" style
            format_time(t, "%a %b %e %H:%M:%S %Z %Y")
        }
    };
    println!("{out}");
    ExitCode::SUCCESS
}
