# Daily CFP dashboard

The blog builds against the [standalone CFP Radar package](../cfp-radar/) in this checkout. Use the blog commands below for publication, not the standalone executable. The blog keeps its own source list, calendar identity, post introduction and publication paths. Its minimum of 48 sources and 4 tracks applies even to offline rendering.

The package directory is a complete copy of the independent repository's tracked files. To sync a release, export the reviewed revision with `git -C ../cfp-radar archive HEAD` into an empty directory, compare it with `cfp-radar/` and apply the full difference, including removed files. Do not import the independent checkout's `.git`, `target/` or `output/`. Keep the package lockfile for standalone users and update the workspace lockfile for the blog. Run the workspace tests and `npm run cfp:validate` before publishing.

## Published views

- `/cfp/` is the only dashboard. `static/_redirects` sends the former `/posts/cfp-radar/` address there.
- A call leaves the page and public JSON once its deadline is more than 90 days old. `data/cfp/latest.json` keeps every entry because the next collection reads each venue's last known edition from it. Do not trim that file.
- `posts/cfp/cfp-radar.md` is replaced on every successful daily update. There are no dated CFP posts or weekly archive links. Git history retains previous revisions.
- `/cfp/data/latest.json` holds the published part of that snapshot. Source, fetch and track counts describe the whole watchlist; the other counts describe the listed calls. It holds collection time, venue edition, detected date, verification state, fetch status, original verification time, and the evidence URL. When available, `deadlineCutoff` is the verified RFC 3339 instant with the official local offset; `configuredDeadline` stays the official calendar date. When available, `template` holds the LaTeX template that the official pages link to and the page with that link. [HomeTeX](https://github.com/mud-the-developer/hometex) reads this file, so changing or removing a field can break its venue list.
- Reuse terms for the published data are in the [README](../README.md#cfp-radar-data).
- Use `publicNote` only for text meant for publication. It replaces `note` in the source list and JSON snapshots. Legacy `note` values are ignored, not promoted. Keep personal notes outside the repository: the source list itself is public.
- `/cfp/radar.ics` and `/cfp/data/radar.ics` are identical public mirrors of `data/cfp/radar.ics`. They list confirmed open deadlines. Calendar identity uses venue, edition, and call type (plus journal topic), not a changeable source URL or deadline.

```bash
npm run cfp:daily       # collect, validate, build
npm run cfp:validate    # read-only checks
cargo run -- cfp render # re-render the existing snapshot; no network/AI calls
```

For a reviewed correction, update the canonical `data/cfp/latest.json` first, preserving the original collection timestamp and unchanged records' evidence and verification times. Then run `cfp render` to regenerate the Markdown, public JSON, and all three calendar copies offline. An offline correction does not refresh the snapshot.

## Daily automation and health

`Update CFP Radar` runs every day at **15:30 UTC / 00:30 KST**. GitHub can delay scheduled jobs. Collection uses a Windows runner and Bash because ICC's server omits its GlobalSign intermediate certificate; Windows native TLS can complete the certificate chain without disabling verification. Deployment and its build/test/lint checks remain on Linux.

The collector validates before writing or publishing:

- At least **60%** of configured sources must fetch successfully.
- A drop of more than **20 percentage points** from the preceding collection rejects the update and preserves the previous snapshot. Exactly 20 points is allowed; the comparison uses integer ratios.
- Previously verified dates are usable for at most **7 days**. After that, the value and original evidence remain for inspection, but are marked stale and excluded from confirmed-open counts and calendars.
- Failed sources and stale records produce GitHub warning annotations and a visible dashboard warning. A green workflow is not a claim that every source fetched successfully.
- Dates, counters, source identity, official domains, submission evidence, and calendar/note consistency are checked. `cfp validate` never silently repairs artifacts.

A successful collection replaces the daily artifacts and triggers the existing Cloudflare Pages deployment workflow. The scheduler remains enabled on the default branch.

## Extraction and source identity

The HTML parser reads submission dates in their own table row, paragraph, list item, definition entry, or conference date block before falling back to text evidence. Paragraphs inside a record do not discard the enclosing label/date pair; containers of multiple nested records are skipped instead. Organizer milestones such as “workshop proposal submission” and “call for papers due” are not author submission deadlines, including when their dates are extended. Adjacent abstract, camera-ready, acceptance, or event dates must not be substituted. Deleted/struck-out dates and scripts are ignored. Journal topic/link/date triples stay together; explicitly extended/final dates take precedence over an earlier date in the same cell. Ambiguous multiple-date cells are not guessed.

The paper cutoff is timed only when the submission record itself identifies both a clock and a supported timezone (currently Anywhere on Earth, UTC−12). Do not borrow a clock from another record, a schedule-wide note, or flattened page text. The two [CoNEXT 2027](https://conferences2.sigcomm.org/co-next/2027/partials/cfp.html) paper-submission rows give dates only: December 4, 2026 and June 4, 2027. Collections use the nearest open planning day, so the next collection after December 4 ends in KST selects the June round.

The reviewed snapshot records these official paper cutoffs:

| Call | Official date and time | UTC | KST |
| --- | --- | --- | --- |
| [MobiSys 2027](https://www.sigmobile.org/mobisys/2027/) | 2026-12-04 23:59 AoE | 2026-12-05 11:59 | 2026-12-05 20:59 |
| [ISIT 2027](https://2027.ieee-isit.org/call-papers) | 2027-01-10 23:59 AoE | 2027-01-11 11:59 | 2027-01-11 20:59 |
| [ICML 2027](https://icml.cc/Conferences/2027/CallForPapers) | 2027-01-22 11:59 PM AoE | 2027-01-23 11:59 | 2027-01-23 20:59 |

[SEC 2027](https://acm-ieee-sec.org/2027/call_for_papers.php) lists paper submission as TBD and December 7–10, 2027 as tentative conference dates. It stays on the watchlist, not in the deadline radar or calendars.

[DySPAN 2027](https://dyspan2027.ieee-dyspan.org/call-papers) lists Ottawa, Canada, and May 17–20, 2027 as the event location and dates. Its December 7, 2026 submission is date-only. `eventMetadataEdition` ties those details to the confirmed 2027 edition. A temporary fetch failure keeps the same location and dates if the fresh cache confirms them for that edition. A different edition, missing confirmation or stale cache does not inherit them.

The collector follows at most two official venue links (catalog → venue → CFP) before accepting an event-catalog date. Once all deadlines are settled, it looks for a link to a LaTeX template for every conference or workshop call that is not over: on the pages it has read and, if there is none, on at most two author pages of the same site. Those extra pages never affect dates or the fetch status. After a failed fetch the previous template stays with the same call. Main papers and workshops remain separate. Candidate next editions must identify the edition (`2027` or `'27`) and a plausible submission date. If a venue renamed its call page, the collector starts from the new site's front page and accepts only the call it links to on the same host. A conference or workshop with no newer call more than 300 days after its last deadline is named in the workflow warnings and on the page. ICC uses its live symposium CFP; its ComSoc catalog template is only for discovering future editions.

If the front page gives a submission date for the edition and the call page on the same host dates no paper submission at all, the collector keeps the front page. A pending or struck-out date on the call page still wins, and so does a failed identity check. For conferences, submission labels that belong to a workshop are ignored. Artifact deadlines and rounds for revised papers never count.

To add a venue, put it in `config/cfp_sources.json` and its host in `cfp-radar/config/trusted-domains.txt`. Use `=host` for a shared host such as `github.io` or a university. Then compare the collected date with the official page by hand: a page can also list journal, tutorial or poster deadlines. If the collector cannot read the page, `deadline` holds the date a person read there; it is shown as unverified and stays out of the radar and calendars. Leave event dates and place open for a site that keeps its address every year.

Cache matching uses venue, edition, and call type, with journal topic identity as well. The source URL can change without discarding a confirmed date. Expiring date verification does not erase the discovered edition or official URL: repeated fetch failures retain that identity and the original evidence without making the stale deadline current again. `evidenceUrl` and `lastVerifiedAt` identify where and when the cached fact was checked; another edition or workshop cannot reuse it. A successful page that no longer contains valid dated submission evidence does not automatically keep a previous verified date.

On a failed fetch, a fresh cache can advance to the next paper-submission round without changing `lastVerifiedAt` or `evidenceUrl`. A cutoff requires a clock and timezone attached to that round’s date in the same submission record. `structuredDeadlineSignals` records that the cited evidence came from an HTML record rather than flattened text. An extension never inherits the old date’s clock. Old snapshots without record boundaries can still advance on a standalone date-only submission row, but cannot establish or restore an exact time. A schedule-wide clock is not a submission cutoff.

HTTPS uses Rust TLS first and native TLS on connection failure; both verify certificates and official-domain redirects. HTTP 403/418 responses remain failures, not an excuse to disable verification. Optional Google Search assistance remains quota/target bounded and must return official-venue evidence matching its date.

## Display and mobile

The latest page recalculates dates, visible rows, and open/fresh/cached counts on entry, every minute, and when returning to the tab. Expired rows leave current lists; later rows fill the nearest-deadline and three-row previews. A snapshot older than **36 hours** shows a warning. Browser updates do not claim that sources have been fetched again. Calendar-add links are hidden for expired, stale, or unverified calls; the official CFP link stays available for rechecking.

Mobile displays **Venue and Deadline together without horizontal scrolling**. Full names, topics, field, event date, location, and official/calendar links are accessible through native keyboard/touch disclosure controls. Desktop retains the extra columns. Source-policy and evidence sections remain available, but there is no CFP archive or historical call table.

Timed entries show the official clock and its KST equivalent. Their calendar markers start at the exact instant in UTC, and the dashboard closes the call at that instant. Date-only entries remain all-day planning leads and use the KST date for status. Not every site or PDF can be parsed; check the linked official call before submitting. Future annual URL changes can still require source-config maintenance.
