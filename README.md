# whentime

A small Rust CLI that shows the current local time across a list of cities, with the offset from your own zone.

```text
$ whentime tokyo london ny utc
City      IANA               Time  Date           UTC  From me
──────────────────────────────────────────────────────────────
Tokyo     Asia/Tokyo        07:36  Wed 29 Apr  +09:00      +9h
London    Europe/London     23:36  Tue 28 Apr  +01:00      +1h
New York  America/New_York  18:36  Tue 28 Apr  -04:00      -4h
UTC       UTC               22:36  Tue 28 Apr  +00:00       0h
```

## What it does

- Resolves friendly aliases (`tokyo`, `ny`, `london`, `dubai`, …) to IANA timezones (`Asia/Tokyo`, `America/New_York`, …) using a flat lookup table that covers the ~60 cities people actually ask about.
- Accepts IANA names directly: `whentime Asia/Tokyo Europe/London`.
- Honours DST automatically — London prints `+00:00` in January and `+01:00` in July without you having to think about it.
- Shows a relative offset from your own zone (`From me` column). Override with `--base TZ` to anchor on something else.

## Build & run

```sh
# Native: cargo build --release
cargo install --path .

# Docker:
docker build -t whentime .
docker run --rm whentime tokyo london ny
```

## CLI flags

```text
USAGE:
    whentime [OPTIONS] [CITIES]...

ARGS:
    [CITIES]...
        Cities or IANA timezones (tokyo, ny, london, Asia/Tokyo …).
        If empty, prints just the local time.

OPTIONS:
    --base <BASE>
        Reference timezone for the "From me" column. Defaults to your own.

    --color <auto|always|never>
        Force colour on/off. Default = auto (colour on a TTY).
```

## Tests

```sh
cargo test --release
```

21 tests:

- 10 unit tests in `src/format.rs`: UTC offset formatting (`+09:00`, `-03:30` for half-hour zones), relative offset formatting (`+5h30m`, `-14h`), DST transitions (London BST vs GMT round-trip), table column alignment.
- 11 black-box CLI tests in `tests/cli.rs` (via `assert_cmd`): no-args path, alias resolution, direct IANA name pass-through, multiple-typo error reporting (collected, not one-at-a-time), case-insensitive aliases, the `--base` flag, the special `utc` zone, and exit codes.

## Why bother — what's interesting under the hood

`chrono-tz` ships the IANA zoneinfo database compiled in. That's the authoritative source for timezone behaviour going back decades, including DST cutover dates, leap second handling (where applicable), and the half-hour zones (India, Sri Lanka) and quarter-hour zones (Nepal, Chatham Islands) most engineers don't think about.

A naïve "subtract my offset from UTC" loses all of that. `chrono-tz` does the real work — `now.with_timezone(&Asia::Tokyo)` returns a `DateTime<Tz>` that carries the proper offset for that exact instant, not a static "UTC+9".

The aliases are intentionally a flat table rather than a fuzzy matcher. Real timezone DBs have ~600 zones; people in practice ask about ~60 cities. Sticking to a small curated set means typos fail closed (`mars` → exit 2) instead of finding some surprising false match.

## License

MIT

<!-- sen-publish:links -->
## Links

- 📝 記事: https://qiita.com/sen-ltd/items/9091379a622a8b7bfd78
- 📝 dev.to: https://dev.to/sendotltd/a-150-line-whentime-tokyo-london-ny-cli-in-rust-and-why-you-need-iana-tzdata-not-utc-n-2l6c
<!-- /sen-publish:links -->
