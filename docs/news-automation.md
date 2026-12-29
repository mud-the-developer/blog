# News automation

The blog publishes weekly news picks and a weekly digest of collected items, and supports keyword-focused manual issues.

## Interactive search-backed issue drafting

The public `/news/search/` page hosts the interactive news desk. It does **not** expose a Google API key to the browser. The browser first posts a query and the user-selected source IDs to:

```text
POST /api/news-search
```

The search route fetches, deduplicates, and ranks candidate cards from the selected sources. X, LinkedIn, GeekNews, and Endigest search the latest published source snapshot, not the live services. The picker and results show the snapshot’s capture time when known. The desk distinguishes zero indexed items from no matches for a query or an unavailable feed. HF Papers tries live search first and labels a snapshot fallback. If Google Scholar cannot supply paper cards, its search link is not a draft source. Clearing all sources does not broaden a search. The user reviews and selects candidates before the browser sends the selected cards to:

```text
POST /api/focused-issue
```

The function uses selected searched candidates first, adds deployed blog assets (`/archive.json` and `/news/data/latest.json`) only as context/fallback, then calls Gemma 4 server-side. The response contains a reviewable markdown draft and ranked source list that the frontend renders as a polished generated-news card. Publishing still requires an explicit repo edit/commit so an unreviewed browser click cannot silently publish. Local `npm run dev` sources `~/.zshrc` before starting Rust preview, so local smoke tests use `GOOGLE_AI_API_KEY`, `GOOGLE_API_KEY`, or `GEMINI_API_KEY` when present; otherwise the local route falls back to deterministic ranked-source text.

## Safety and request budgets

- Pages APIs require a JSON object and cap streamed request bodies at **32 KiB**, even without `Content-Length`. Candidate lists are limited to 12, keywords to six bounded terms, and source IDs are deduplicated before upstream requests.
- Search terms go to the selected live sources and, if expansion is enabled, to the model provider. Repeated identical requests can reuse a response for ten minutes in the same worker. Search responses are not written to the shared edge cache.
- Search-cache lookup happens **before** AI keyword expansion. Each provider attempt has a **15-second** timeout including JSON reading; at most three models are attempted. Network/JSON failures return a source-backed fallback instead of leaking transport details or credentials.
- Cross-site browser requests are rejected. A per-client, per-isolate burst guard allows **20 searches / 6 drafts per minute**, returning 429 and `Retry-After`. This is a local safeguard, **not a distributed or account-wide spending quota**: configure Cloudflare WAF rate limits on both API paths and provider-side budget controls before relying on public AI access at scale. No WAF resources are provisioned by the code change.
- The Rust local preview caps bodies at 32 KiB and has a shared process-wide 20-search/6-draft per-minute budget. It is intended for trusted development networks, not an Internet-facing production API.
- Model/source links and thumbnails accept HTTP(S) or site-relative destinations only. Invalid links remain plain text. New requests cancel preceding UI requests, and request IDs prevent late responses from overwriting current results.
- PDF export uses the browser print dialog; choose **Save as PDF**. The printout separates the generated draft from its selected source cards. Those cards are evidence to review, not verification of the draft's claims.
- Generated Markdown/JSON/cache text is read and written as UTF-8 on all platforms. Raw `mempalace_context` is never included in public hub JSON; local memory may still be sent intentionally to the configured AI provider as editorial context. Use `--no-mempalace` to disable that enrichment.

## Weekly picks

`/news/` shows up to ten new papers or repositories from one week, each explained by one drawing. An issue is dated on the Monday after its week (KST) and keeps its own page at `/news/YYYY-MM-DD/`. The collected digest described below stays at `/news/archive/`, and `/news/` shows it again when the newest picks are more than ten days older than the newest digest.

`scripts/news_picks.py` makes one file, `data/news/picks/YYYY-MM-DD.json`:

1. It collects papers of the last ten days from two arXiv queries and Hugging Face, and repositories created within 14 days. The window ends on Monday at 00:00, also when the run is late.
2. It drops papers and repositories picked before, repositories an earlier retained digest listed, and copies of known projects.
3. It sends at most 40 items to Claude through TimelyAI, which picks some and fills in the labels of a drawing.
4. Code checks the reply: quotes, numbers and names must occur in the source text. A second request looks for claims the source does not support. A pick that fails is left out, never repaired. If only its number fails, the pick stays without one.

A run makes two paid requests and does not retry them. An existing file for the week ends the run before any request. The key comes from `TIMELY_API_KEY` or `~/.config/mud-blog/timely.env` (mode 600).

```bash
python3 scripts/news_picks.py --collect-only --save-candidates /tmp/candidates.json  # free
python3 scripts/news_picks.py --candidates /tmp/candidates.json                       # paid
```

The drawings use a fixed set of parts. `scripts/news-figures/build.py` builds each part from a few solids in one projection and light and writes `templates/news_figures.svg`; `src/news_picks.rs` lays them out, and a page carries only the parts it draws.

- To add a part, write a function in the build script, list it in `PARTS`, run the script, and add the name to `icons!` in Rust and `ICONS` in the news script. Parts with a fixed role inside a drawing (`array`, `check`, `layer`, `switch`) stay out of those two lists.
- To add a drawing, extend `Figure` in Rust. In the news script, extend `FIGURES`, `VARIANTS` if it has a fixed choice, the prompt, and the list of arrow directions in `CHECK_SYSTEM`.
- Add either one to `tests/fixtures/news/every-drawing.json`. The tests use that sheet to check that both sides know it and that the longest labels fit. `cargo run -- news-figures tests/fixtures/news/every-drawing.json` prints it as a page.

### Publishing from a workstation

TimelyAI refuses GitHub's runners, so `scripts/publish-news-picks.sh` runs locally. It works in its own clone under `~/.local/share/mud-blog/news-publisher`, builds the site, and pushes the one new file. If the push fails, the next run reuses the paid result. Run it once by hand, then install the timer:

```bash
scripts/publish-news-picks.sh   # first run: creates the clone and publishes this week's issue
install -Dm644 -t ~/.config/systemd/user ops/news-picks.service ops/news-picks.timer
systemctl --user daemon-reload
systemctl --user enable --now news-picks.timer
loginctl enable-linger          # also run while logged out
```

Check it with `systemctl --user status news-picks` and stop it with `systemctl --user disable --now news-picks.timer`. The timer fires on Monday at 04:30 and tries again on Monday at 12:30 and Tuesday at 04:30; a run ends at once when the issue is already published. A computer that was off catches up within the same week. Each attempt that fails after the first request has spent its credits.

## Collected digest

GitHub Actions runs `.github/workflows/update-news-digest.yml` every Sunday at `20 15 * * 0` UTC, which is Monday 00:20 KST. It lists the feed as captured at that time, not everything published during the week. The scheduled run:

1. refreshes the private `blog_news` source when `NEWS_REPO_TOKEN` is available,
2. validates source freshness and coverage,
3. runs `python3 scripts/generate_news_digest.py`,
4. writes `posts/news/<YYYY-MM-DD>-ai-news-digest.md`, updates the monthly archive and `data/news/latest.json`, and publishes both the issue's immutable source snapshot and the rolling `/news/data/latest.json` feed,
5. commits the changed news artifacts to `main`; the Cloudflare Pages workflow then runs from the completed news workflow (`workflow_run`) and deploys after its build/test/lint gates pass. This extra trigger is required because GitHub suppresses normal `push` workflow triggers for commits created with the default `GITHUB_TOKEN`.

The freshness/coverage gate is intentionally kept before generation: source data must be under 36 hours old, must not include GitHub/rate-limit hard errors, and must include at least 8 GitHub items plus 8 paper items.

Each issue links to `/news/data/snapshots/<sha256>.json`, using the hash of the exact public bytes. The link shows when the feed was captured in KST; that can be earlier than the issue date. These snapshots are the published, trimmed feed, not the full vendor candidate pool, model drafts, private memory, or caches. The archive and landing page label their rolling feed **Latest source snapshot**.

The topic radar counts memberships in the issue’s candidate pool, not articles published during a time window. Each candidate can match up to two topics, so summing the displayed topics can count an item twice. In the hub data, `count` is the membership total for that topic. `fresh_count` is the subset whose item did not match a link or canonical item key in available issues dated one to 28 calendar days earlier (KST). It does not measure when the item was published, and zero means no unmatched memberships. The separately charted source mix counts curated items, not topic memberships.

`burst_ratio` is a bounded heuristic: the topic’s share of the current candidate pool divided by a smoothed reference share from those prior issues, or a default share when no history is available. The two pools are not identical samples; this ratio is not an engagement rate, a growth measurement, or a rolling total.

Editorial picks account for relevance, diversity, and prior appearances. Their order is distinct from the raw feed’s rank and score, and neither proves which repository grew fastest or gained the most attention in 24 hours. The overview and hub count the curated repository, paper, and community lists, not the model’s samples or the source snapshot. Model prompts describe the cards as editorial selections and leave counts to the renderer. The generator uses deterministic copy when a model overview (including cached text) contains a recognized selection count, unsupported ranking, or short-window traction claim. Historical wording corrections leave the source snapshots, source links, and capture times unchanged.

Issues older than the 60-calendar-day window are pruned, along with old snapshots no remaining issue links to. The archive and `Recent issues` cards link only to retained, published issues; retention removes expired cards without regenerating earlier issues. The monthly archive is the stable entry point. A snapshot shared by multiple issues stays available while any of them links to it. Regenerating an issue with different bytes creates a different snapshot URL. `--prune-only` applies retention without loading a feed.

The initial archive contains 54 issues (October 3–December 1, 2026) and 53 exact public snapshots recovered from the commits that created the issues. October 26 used the October 25, 02:38 KST capture; the Oct 26 commit `a5165208` retained the same blob and its hub records match that capture. November 29, November 30, and December 1 come from the public commits `bafacad524b6`, `dfbe0c963959`, and `d2f6e319b997`, respectively.

Local equivalent:

```bash
npm run news:daily
# or
python scripts/generate_news_digest.py
```

## Keyword + date issue

Use this when you want a focused issue without replacing the hub or rolling source feed. A past KST date uses the immutable snapshot linked by that day's retained issue; if no such snapshot exists, generation stops rather than borrowing a newer feed. Historical generation cannot necessarily reproduce the original editorial output from the trimmed public snapshot.

```bash
npm run news:keyword -- --date 2026-11-29 --keywords "open RAN, Gemma 4"
# or multiple flags
python scripts/generate_news_digest.py --date 2026-11-29 --keyword "open RAN" --keyword "Gemma 4"
```

This writes:

- `posts/news/2026-11-29-open-ran-gemma-4-<focus-id>-news-digest.md`
- `data/news/2026-11-29-open-ran-gemma-4-<focus-id>-news-digest.json`

The focus ID distinguishes keyword lists that format to the same slug, including `ai`, which would otherwise collide with the regular issue. Keyword and historical runs leave the rolling feed, hub, and monthly archive untouched.

## NVIDIA NIM with Gemini fallback

The generator tries NVIDIA NIM first through its OpenAI-compatible API. If NIM is unavailable, errors, or returns invalid JSON, it tries Gemma/Gemini through the Google Generative Language API.

NIM variables:

- `NVIDIA_API_KEY`
- `NVIDIA_NIM_MODEL` (default: `nvidia/llama-3.3-nemotron-super-49b-v1`)
- `NVIDIA_NIM_BASE_URL` (default: `https://integrate.api.nvidia.com/v1`)

Gemini fallback variables:

- `GOOGLE_AI_API_KEY`
- `GOOGLE_API_KEY`
- `GEMINI_API_KEY`

The CFP deadline analyzer continues to use Gemini when Google Search grounding is required; NIM is not asked to hallucinate web browsing. Its official-source and evidence validation remains unchanged.

Optional variables:
```bash
export ENABLE_GEMMA_BETA_DIGEST=1
export GOOGLE_AI_MODEL=gemma-4-31b-it
export GEMMA_REQUEST_TIMEOUT_SECONDS=45
export GEMMA_REQUEST_ATTEMPTS=2
```

If no key is available, the generator falls back to deterministic editorial text so the automation still produces a post.

## MemPalace context

Local runs enrich the Gemma planning payload from the native MemPalace Chroma store at:

```text
~/.mempalace/palace/chroma.sqlite3
```

The lookup uses the requested keywords as an FTS query and passes up to six matching drawers as editorial context. This context is treated as preference/background only; Gemma is instructed not to invent facts unless supplied news cards support them.

Controls:

```bash
python3 scripts/generate_news_digest.py --keywords "O-RAN" --mempalace-limit 10
python3 scripts/generate_news_digest.py --keywords "O-RAN" --no-mempalace
```

GitHub-hosted scheduled runs usually do not have the local MemPalace directory, so they simply proceed with an empty context list. Local/Hermes runs get the richer context automatically.
