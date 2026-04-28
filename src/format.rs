//! Output formatting. Pure functions only — no IO, no clock reads — so the
//! whole rendering layer is testable with synthetic inputs.

use chrono::{DateTime, Datelike, NaiveDate, Offset};
use chrono_tz::Tz;

/// One row of the output table.
pub struct Row {
    pub city: String,
    pub iana: String,
    pub local_clock: String,    // "17:30"
    pub local_date: String,     // "Tue 28 Apr"
    pub utc_offset: String,     // "+09:00"
    pub from_base: String,      // "+0h" or "-13h" or "+5h30m"
}

/// Build a Row for a given timezone, relative to `base_offset_minutes`.
/// `now` is the moment we're sampling — taking it as a parameter keeps
/// this function deterministic for tests.
pub fn build_row(
    city: &str,
    iana: &str,
    tz: Tz,
    now: DateTime<chrono::Utc>,
    base_offset_minutes: i32,
) -> Row {
    let local = now.with_timezone(&tz);
    let local_clock = local.format("%H:%M").to_string();
    let local_date = format_short_date(local.date_naive());

    let offset_seconds = local.offset().fix().local_minus_utc();
    let utc_offset = format_utc_offset(offset_seconds);

    let row_offset_minutes = offset_seconds / 60;
    let delta = row_offset_minutes - base_offset_minutes;
    let from_base = format_relative_offset(delta);

    Row {
        city: city.to_string(),
        iana: iana.to_string(),
        local_clock,
        local_date,
        utc_offset,
        from_base,
    }
}

fn format_utc_offset(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let abs = seconds.unsigned_abs();
    let h = abs / 3600;
    let m = (abs % 3600) / 60;
    format!("{}{:02}:{:02}", sign, h, m)
}

fn format_relative_offset(minutes: i32) -> String {
    if minutes == 0 {
        return "0h".to_string();
    }
    let sign = if minutes < 0 { '-' } else { '+' };
    let abs = minutes.unsigned_abs();
    let h = abs / 60;
    let m = abs % 60;
    if m == 0 {
        format!("{}{}h", sign, h)
    } else {
        format!("{}{}h{}m", sign, h, m)
    }
}

fn format_short_date(d: NaiveDate) -> String {
    let weekday = match d.weekday() {
        chrono::Weekday::Mon => "Mon",
        chrono::Weekday::Tue => "Tue",
        chrono::Weekday::Wed => "Wed",
        chrono::Weekday::Thu => "Thu",
        chrono::Weekday::Fri => "Fri",
        chrono::Weekday::Sat => "Sat",
        chrono::Weekday::Sun => "Sun",
    };
    let month = match d.month() {
        1 => "Jan", 2 => "Feb", 3 => "Mar",  4 => "Apr",
        5 => "May", 6 => "Jun", 7 => "Jul",  8 => "Aug",
        9 => "Sep", 10 => "Oct", 11 => "Nov", 12 => "Dec",
        _ => unreachable!(),
    };
    format!("{} {} {}", weekday, d.day(), month)
}

/// Render a list of rows as a fixed-width table.
pub fn render_table(rows: &[Row], use_color: bool) -> String {
    let w_city = rows.iter().map(|r| r.city.len()).max().unwrap_or(4).max(4);
    let w_iana = rows.iter().map(|r| r.iana.len()).max().unwrap_or(8).max(8);
    let w_clock = 5;     // HH:MM
    let w_date = rows.iter().map(|r| r.local_date.len()).max().unwrap_or(10).max(10);
    let w_offset = 6;    // +HH:MM
    let w_from = rows.iter().map(|r| r.from_base.len()).max().unwrap_or(7).max(7);

    let mut out = String::new();

    // Header
    let header = format!(
        "{:w_city$}  {:w_iana$}  {:>w_clock$}  {:w_date$}  {:>w_offset$}  {:>w_from$}",
        "City", "IANA", "Time", "Date", "UTC", "From me",
        w_city = w_city, w_iana = w_iana, w_clock = w_clock,
        w_date = w_date, w_offset = w_offset, w_from = w_from
    );
    if use_color {
        out.push_str("\x1b[1m");
        out.push_str(&header);
        out.push_str("\x1b[0m");
    } else {
        out.push_str(&header);
    }
    out.push('\n');

    // Separator
    let total_width = w_city + 2 + w_iana + 2 + w_clock + 2 + w_date + 2 + w_offset + 2 + w_from;
    out.push_str(&"─".repeat(total_width));
    out.push('\n');

    // Rows
    for r in rows {
        let line = format!(
            "{:w_city$}  {:w_iana$}  {:>w_clock$}  {:w_date$}  {:>w_offset$}  {:>w_from$}",
            r.city, r.iana, r.local_clock, r.local_date, r.utc_offset, r.from_base,
            w_city = w_city, w_iana = w_iana, w_clock = w_clock,
            w_date = w_date, w_offset = w_offset, w_from = w_from
        );
        if use_color && r.from_base == "0h" {
            out.push_str("\x1b[36m");
            out.push_str(&line);
            out.push_str("\x1b[0m");
        } else {
            out.push_str(&line);
        }
        out.push('\n');
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fmt_offset_positive() {
        assert_eq!(format_utc_offset(9 * 3600), "+09:00");
        assert_eq!(format_utc_offset(5 * 3600 + 30 * 60), "+05:30"); // India
        assert_eq!(format_utc_offset(0), "+00:00");
    }

    #[test]
    fn fmt_offset_negative() {
        assert_eq!(format_utc_offset(-5 * 3600), "-05:00");
        assert_eq!(format_utc_offset(-3 * 3600 - 30 * 60), "-03:30"); // Newfoundland
    }

    #[test]
    fn fmt_relative_zero() {
        assert_eq!(format_relative_offset(0), "0h");
    }

    #[test]
    fn fmt_relative_whole_hours() {
        assert_eq!(format_relative_offset(60), "+1h");
        assert_eq!(format_relative_offset(-300), "-5h");
        assert_eq!(format_relative_offset(720), "+12h");
    }

    #[test]
    fn fmt_relative_partial_hours() {
        assert_eq!(format_relative_offset(330), "+5h30m");      // India vs UTC
        assert_eq!(format_relative_offset(-225), "-3h45m");     // Chatham
    }

    #[test]
    fn build_row_uses_target_tz_offset() {
        // 2026-01-15 06:00 UTC. Tokyo is UTC+09:00, so local time = 15:00.
        // Base = UTC (offset 0); From me = +9h.
        let now: DateTime<chrono::Utc> = "2026-01-15T06:00:00Z".parse().unwrap();
        let row = build_row("Tokyo", "Asia/Tokyo", chrono_tz::Asia::Tokyo, now, 0);
        assert_eq!(row.local_clock, "15:00");
        assert_eq!(row.utc_offset, "+09:00");
        assert_eq!(row.from_base, "+9h");
    }

    #[test]
    fn build_row_handles_dst_transition() {
        // London is in BST (UTC+1) on July dates, GMT (UTC+0) on January.
        let summer: DateTime<chrono::Utc> = "2026-07-15T06:00:00Z".parse().unwrap();
        let winter: DateTime<chrono::Utc> = "2026-01-15T06:00:00Z".parse().unwrap();
        let r_summer = build_row("London", "Europe/London", chrono_tz::Europe::London, summer, 0);
        let r_winter = build_row("London", "Europe/London", chrono_tz::Europe::London, winter, 0);
        assert_eq!(r_summer.utc_offset, "+01:00");
        assert_eq!(r_winter.utc_offset, "+00:00");
    }

    #[test]
    fn build_row_relative_negative() {
        // 2026-01-15 18:00 UTC, base = Tokyo (+09:00 = +540 min).
        // NYC = UTC-5:00 = -300 min. delta = -300 - 540 = -840 = -14h.
        let now: DateTime<chrono::Utc> = "2026-01-15T18:00:00Z".parse().unwrap();
        let row = build_row("New York", "America/New_York", chrono_tz::America::New_York, now, 540);
        assert_eq!(row.from_base, "-14h");
    }

    #[test]
    fn render_table_aligned() {
        let rows = vec![
            Row {
                city: "Tokyo".into(), iana: "Asia/Tokyo".into(),
                local_clock: "15:00".into(), local_date: "Thu 15 Jan".into(),
                utc_offset: "+09:00".into(), from_base: "0h".into(),
            },
            Row {
                city: "London".into(), iana: "Europe/London".into(),
                local_clock: "06:00".into(), local_date: "Thu 15 Jan".into(),
                utc_offset: "+00:00".into(), from_base: "-9h".into(),
            },
        ];
        let table = render_table(&rows, false);
        assert!(table.contains("Tokyo"));
        assert!(table.contains("London"));
        assert!(table.contains("Asia/Tokyo"));
        // Same number of separator characters as the row width.
        let lines: Vec<&str> = table.lines().collect();
        assert_eq!(lines[1].chars().filter(|&c| c == '─').count(), lines[0].chars().count());
    }
}
