//! City alias → IANA timezone map.
//!
//! Aliases are lowercase, ASCII, with `-`/`_` interchangeable on input.
//! The IANA tz strings are exact (case-sensitive) and validated against
//! `chrono_tz::Tz` at lookup time.
//!
//! This is intentionally a flat table rather than a fuzzy matcher. Real
//! timezone DBs have ~600 zones; people only ever ask about ~60 cities.

use chrono_tz::Tz;

/// Match a user-supplied alias against (a) the alias table here, then
/// (b) parsing the input as a literal IANA tz like `Asia/Tokyo` or `UTC`.
pub fn lookup(input: &str) -> Option<(&'static str, Tz)> {
    let normalized = input.trim().to_ascii_lowercase().replace('_', "-");

    for (aliases, tz_name) in ALIASES {
        for &alias in *aliases {
            if alias == normalized {
                let tz = tz_name.parse::<Tz>().ok()?;
                return Some((tz_name, tz));
            }
        }
    }

    // Fall through: try the input as a literal IANA name (case preserved).
    let trimmed = input.trim();
    if let Ok(tz) = trimmed.parse::<Tz>() {
        // Static-leak the input via a known IANA list lookup; cheap because
        // the user's set is small. We can't return a borrowed slice from a
        // local, so we look up a matching static name.
        for (_, tz_name) in ALIASES {
            if tz_name.eq_ignore_ascii_case(trimmed) {
                return Some((tz_name, tz));
            }
        }
        // Not in our table but parsed cleanly: leak the input as static
        // (low-frequency operation; the leaked memory cost is bounded by
        // the number of unknown zones the user types per process — finite).
        let leaked: &'static str = Box::leak(trimmed.to_string().into_boxed_str());
        return Some((leaked, tz));
    }

    None
}

/// Lookup table. Each row: `(&[aliases…], canonical_iana_tz)`.
/// Aliases are lowercase with `-` for separators (input is normalised).
#[allow(clippy::type_complexity)]
static ALIASES: &[(&[&str], &str)] = &[
    // Asia
    (&["tokyo", "jst", "tyo", "japan"], "Asia/Tokyo"),
    (&["seoul", "kst", "korea"], "Asia/Seoul"),
    (&["beijing", "shanghai", "cst-china", "china"], "Asia/Shanghai"),
    (&["hk", "hong-kong", "hongkong"], "Asia/Hong_Kong"),
    (&["taipei", "taiwan"], "Asia/Taipei"),
    (&["singapore", "sgp", "sg"], "Asia/Singapore"),
    (&["bangkok", "bkk"], "Asia/Bangkok"),
    (&["jakarta", "wib"], "Asia/Jakarta"),
    (&["manila", "philippines"], "Asia/Manila"),
    (&["kuala-lumpur", "kl"], "Asia/Kuala_Lumpur"),
    (&["delhi", "mumbai", "kolkata", "ist", "india"], "Asia/Kolkata"),
    (&["dhaka", "bangladesh"], "Asia/Dhaka"),
    (&["karachi", "islamabad", "pakistan"], "Asia/Karachi"),
    (&["dubai", "uae", "abu-dhabi"], "Asia/Dubai"),
    (&["tehran", "iran"], "Asia/Tehran"),
    (&["jerusalem", "tel-aviv", "israel"], "Asia/Jerusalem"),
    (&["istanbul", "turkey"], "Europe/Istanbul"),

    // Europe
    (&["london", "gmt", "uk"], "Europe/London"),
    (&["dublin", "ireland"], "Europe/Dublin"),
    (&["paris", "france"], "Europe/Paris"),
    (&["berlin", "germany"], "Europe/Berlin"),
    (&["frankfurt"], "Europe/Berlin"),
    (&["amsterdam", "netherlands"], "Europe/Amsterdam"),
    (&["brussels", "belgium"], "Europe/Brussels"),
    (&["zurich", "switzerland"], "Europe/Zurich"),
    (&["madrid", "spain"], "Europe/Madrid"),
    (&["barcelona"], "Europe/Madrid"),
    (&["rome", "milan", "italy"], "Europe/Rome"),
    (&["vienna", "austria"], "Europe/Vienna"),
    (&["stockholm", "sweden"], "Europe/Stockholm"),
    (&["oslo", "norway"], "Europe/Oslo"),
    (&["copenhagen", "denmark"], "Europe/Copenhagen"),
    (&["helsinki", "finland"], "Europe/Helsinki"),
    (&["warsaw", "poland"], "Europe/Warsaw"),
    (&["moscow", "msk", "russia"], "Europe/Moscow"),

    // Americas
    (&["nyc", "ny", "new-york", "manhattan", "est", "edt"], "America/New_York"),
    (&["dc", "washington"], "America/New_York"),
    (&["chicago", "cdt", "cst-us"], "America/Chicago"),
    (&["denver", "mdt"], "America/Denver"),
    (&["la", "los-angeles", "sf", "san-francisco", "pst", "pdt", "seattle"], "America/Los_Angeles"),
    (&["phoenix"], "America/Phoenix"),
    (&["honolulu", "hawaii", "hst"], "Pacific/Honolulu"),
    (&["anchorage", "alaska"], "America/Anchorage"),
    (&["toronto", "montreal", "ottawa"], "America/Toronto"),
    (&["vancouver"], "America/Vancouver"),
    (&["mexico-city", "mexico", "cdmx"], "America/Mexico_City"),
    (&["sao-paulo", "rio", "brt", "brazil"], "America/Sao_Paulo"),
    (&["buenos-aires", "argentina"], "America/Argentina/Buenos_Aires"),
    (&["lima", "peru"], "America/Lima"),
    (&["bogota", "colombia"], "America/Bogota"),
    (&["santiago", "chile"], "America/Santiago"),

    // Oceania
    (&["sydney", "aest", "aedt"], "Australia/Sydney"),
    (&["melbourne"], "Australia/Melbourne"),
    (&["brisbane"], "Australia/Brisbane"),
    (&["perth"], "Australia/Perth"),
    (&["auckland", "nzdt", "nz", "wellington", "new-zealand"], "Pacific/Auckland"),

    // Africa
    (&["cairo", "egypt"], "Africa/Cairo"),
    (&["johannesburg", "joburg", "south-africa"], "Africa/Johannesburg"),
    (&["lagos", "nigeria"], "Africa/Lagos"),
    (&["nairobi", "kenya"], "Africa/Nairobi"),
    (&["casablanca", "morocco"], "Africa/Casablanca"),

    // Special
    (&["utc", "zulu", "z"], "UTC"),
    (&["gmt-utc"], "UTC"),
];
