# CFP Radar

Track calls for papers from official conference, workshop and journal pages. One command produces a searchable local report, a calendar of verified open deadlines and a snapshot with the supporting evidence. No blog, web server, Node.js, account or API key is required.

## Run it

Use a current stable Rust toolchain (edition 2024, Rust 1.88 or newer) with Cargo. Linux builds need `pkg-config` and OpenSSL development headers for native TLS. Run these commands from the package directory:

```sh
cargo run --locked -- update
cargo run --locked -- validate
```

Open `output/index.html` directly in a browser. Search by venue, topic or location, choose a type, or narrow the list to confirmed deadlines within 30 days. Expand a venue for its official page and, where one was found, its LaTeX template. The report includes its filtering code and works offline. Import `output/radar.ics` into a calendar, or serve it at a stable address for subscribers. An imported copy will not update itself.

`output/latest.json` is the local snapshot and cache. It contains the collection time, original verification time, evidence links and snippets. Keep it between runs. `render` rebuilds the report and calendar from this file without fetching pages or changing its timestamp. `validate` checks freshness, evidence, counts and both generated files without repairing them. Start with `update`, not `render`, on a new checkout.

## Choose venues

Edit [config/sources.json](config/sources.json). Start with one entry or replace the five examples. Each entry needs a unique `acronym`, a `title`, a `track` and an official `url`:

```json
{
  "conferences": [
    {
      "acronym": "ICML",
      "title": "International Conference on Machine Learning",
      "track": "Machine learning",
      "url": "https://icml.cc/Conferences/2027/CallForPapers"
    }
  ]
}
```

`venueType` defaults to `Conference`; use `Workshop` or `Journal special issue` for the other groups. Optional fields include `location`, `conferenceDates`, `edition`, `editionUrlTemplate` (use `{year}`), `publicNote` and `tags`. Give different calls separate acronyms. A manually configured `deadline` alone does not make a date verified.

Use `publicNote` only for text you want published in snapshots, calendars and calendar links. The collector can also generate notes from official calls. It ignores `note` and `privateNote` when collecting, but **the configuration itself is tracked**. Keep personal notes outside tracked files and published directories.

Before sharing older output, run `update` successfully and replace any published copies. `render` and `validate` refuse snapshots with nonempty legacy notes because the report links to the raw JSON. A failed update leaves old output in place. Regeneration cannot remove notes from repository history, earlier downloads or imported calendars.

If a venue uses a new domain, check the organizer and add the narrowest official host to [config/trusted-domains.txt](config/trusted-domains.txt), one lowercase host per line, without a scheme or path. A plain entry also permits subdomains. Prefix a host with `=` to allow only that exact host over HTTPS on the standard port. Rebuild after editing the list; `cargo run` does this automatically. The same policy applies to redirects and evidence links. Do not trust arbitrary domains or use source lists from untrusted publishers.

## Update daily

Build once with `cargo build --release --locked`. For a checkout at `$HOME/cfp-radar`, add this line to your own crontab to refresh at 07:00 in the scheduler's time zone:

```cron
0 7 * * * cd "$HOME/cfp-radar" && ./target/release/cfp-radar update && ./target/release/cfp-radar validate
```

Run only one writer per output directory. If you publish a calendar, set `CFP_CALENDAR_DOMAIN` to a stable host you control for **all** commands, including the scheduled job. The default is `cfp-radar.local`. Changing it changes event identifiers; extending a deadline does not. Rebuild the release binary when updating the software or domain list.

## How to read the results

- The planning day uses Korea Standard Time (UTC+9). `update --date YYYY-MM-DD` overrides that day, not the actual collection time. The report recalculates status against the current clock. Dates without a verified time are all-day reminders. Explicit Anywhere on Earth cutoffs (UTC−12) become timed events.
- The report hides closed calls. `output/latest.json` keeps them because the next update reads each venue's last known edition from it. To publish the data without calls that closed more than 90 days ago, use `cfp_radar::published`.
- A warning names conferences and workshops with no newer call more than 300 days after their last deadline. Check whether the venue moved, then update its `url` or `editionUrlTemplate`.
- If a page fails, the previous verification can remain usable for seven days. The report marks cached dates. A snapshot older than 36 hours fails `render` and `validate`; run `update` again.
- If a publisher blocks collection, follow the official link in the watchlist. An old date without submission evidence is not a verified closing date. A struck-through date alone cannot reopen a call.
- Conference and workshop calls that are not over also link to the LaTeX template that their official pages name. In `output/latest.json`, `template` holds its `url` and the `page` with the link. The collector looks at the pages it reads for the call and, if they have no such link, at up to two author pages on the same site. It accepts HTTPS links to trusted domains, GitHub repositories and the Overleaf gallery, and skips those for other years, other venues on the same host, posters and rebuttals. It does not open or check the template. Calls that only mention a format, such as "IEEE two-column", have no `template`.
- Each official response is limited to 8 MiB. A configured venue has a 16 MiB total across frames, linked calls, retries, edition checks, author pages and optional Google responses. Each Google response is limited to 1 MiB. Exceeding a limit marks the source `response too large` and discards partial results instead of parsing a truncated page. An author page over the limit is only skipped.
- Collection rejects fetch coverage below 60% or a drop of more than 20 percentage points from the previous run before writing new results. With fewer than five sources, a single failure after a perfect run is enough to stop an update. Check the official pages and try again later.
- Not all sites publish machine-readable dates. Always confirm with the organizer. Keep automated requests infrequent and respect each site's access and reuse terms.
- Optional Google search assistance is off by default. Enabling `CFP_AI_FALLBACK_ENABLED=1` with `GOOGLE_AI_API_KEY` can send venue information to Google and incur charges. The prompt excludes notes. The key is sent in a header, and Google requests do not follow redirects. Leave assistance off for normal use.

## License

The [MIT License](LICENSE) covers this package's original code, configuration examples, synthetic test inputs and documentation. Retain the copyright and permission notice with copies or substantial portions. Dependencies retain their own licenses. This grant does not cover third-party pages, collected excerpts or feeds, or the originating blog's content, design and branding. The example links are not a license to republish those sites.
