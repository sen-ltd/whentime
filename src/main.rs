//! whentime — multi-city current time display.
//!
//! Entry: parse cities, resolve aliases → IANA, sample the wall clock once,
//! build rows, render. Pure formatting lives in `format.rs`; alias lookup in
//! `cities.rs`.

mod cities;
mod format;

use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use chrono::{Local, Offset, TimeZone};
use chrono_tz::Tz;
use clap::Parser;

use crate::cities::lookup;
use crate::format::{build_row, render_table};

/// Show the current local time in one or more cities, with the offset
/// from your own zone (or a chosen base zone).
#[derive(Parser, Debug)]
#[command(
    name = "whentime",
    version,
    about = "Show current local time across multiple cities",
    long_about = "whentime resolves friendly city aliases (tokyo, ny, london) \
                  to IANA timezones and prints a small table of current times \
                  with the offset from your own zone. Pass any IANA name \
                  directly (Asia/Tokyo) to skip the alias table."
)]
struct Cli {
    /// Cities or IANA timezones (tokyo, ny, london, Asia/Tokyo …).
    /// If empty, prints just the local time.
    cities: Vec<String>,

    /// Reference timezone for the "From me" column. Defaults to your own.
    #[arg(long)]
    base: Option<String>,

    /// Force colour on/off. Default = auto (colour on a TTY).
    #[arg(long, value_enum, default_value_t = ColorMode::Auto)]
    color: ColorMode,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
enum ColorMode { Auto, Always, Never }

fn main() -> ExitCode {
    let cli = Cli::parse();

    // Resolve each requested city. Bail with all errors collected so the user
    // can fix every typo at once instead of one round-trip per failure.
    let mut resolved: Vec<(&'static str, Tz)> = Vec::with_capacity(cli.cities.len());
    let mut errors: Vec<String> = Vec::new();
    for input in &cli.cities {
        match lookup(input) {
            Some(pair) => resolved.push(pair),
            None => errors.push(format!("unknown city or IANA timezone: {}", input)),
        }
    }
    if !errors.is_empty() {
        for e in &errors {
            eprintln!("error: {}", e);
        }
        eprintln!(
            "hint: try a city name (tokyo, ny, london), \
             a 3-letter zone (jst, est, gmt), \
             or an IANA name (Asia/Tokyo)."
        );
        return ExitCode::from(2);
    }

    // Sample the moment once — every row computes from the same instant.
    let now_utc = chrono::Utc::now();

    // Determine base zone for the "From me" column.
    let (base_label, base_offset_minutes) = match &cli.base {
        Some(name) => match lookup(name) {
            Some((iana, tz)) => (
                iana.to_string(),
                tz.from_utc_datetime(&now_utc.naive_utc())
                    .offset()
                    .fix()
                    .local_minus_utc()
                    / 60,
            ),
            None => {
                eprintln!("error: unknown --base: {}", name);
                return ExitCode::from(2);
            }
        },
        None => {
            // Local zone resolution: chrono::Local picks up TZ / system tz.
            let local_now = Local::now();
            let off_secs = local_now.offset().local_minus_utc();
            let label = local_now.format("%Z (UTC%:z)").to_string();
            (label, off_secs / 60)
        }
    };

    // If no cities were specified, print just the base zone's clock and exit.
    if resolved.is_empty() {
        let local = Local::now();
        println!(
            "{}  {}  {}",
            local.format("%H:%M:%S"),
            local.format("%a %d %b %Y"),
            base_label
        );
        return ExitCode::SUCCESS;
    }

    let rows: Vec<format::Row> = resolved
        .iter()
        .enumerate()
        .map(|(_, (iana, tz))| {
            let city = friendly_name_for(iana);
            build_row(&city, iana, *tz, now_utc, base_offset_minutes)
        })
        .collect();

    let stdout = io::stdout();
    let use_color = match cli.color {
        ColorMode::Always => true,
        ColorMode::Never => false,
        ColorMode::Auto => stdout.is_terminal() && std::env::var_os("NO_COLOR").is_none(),
    };

    let table = render_table(&rows, use_color);
    let mut handle = stdout.lock();
    let _ = handle.write_all(table.as_bytes());
    ExitCode::SUCCESS
}

/// Pick the city portion of an IANA name (everything after the last `/`,
/// underscores → spaces). Falls back to the whole string for `UTC` etc.
fn friendly_name_for(iana: &str) -> String {
    iana.rsplit('/').next().unwrap_or(iana).replace('_', " ")
}

#[cfg(test)]
mod tests {
    use super::friendly_name_for;

    #[test]
    fn friendly_drops_continent_prefix() {
        assert_eq!(friendly_name_for("Asia/Tokyo"), "Tokyo");
        assert_eq!(friendly_name_for("America/New_York"), "New York");
        assert_eq!(friendly_name_for("America/Argentina/Buenos_Aires"), "Buenos Aires");
        assert_eq!(friendly_name_for("UTC"), "UTC");
    }
}
