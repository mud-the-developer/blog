# Jinhyuk Kim — Personal Site & Research Blog (v3)

Static-first personal site, research showcase, CV, CFP radar, and weekly AI news built with Rust.

## Stack

- **Rust + Tokio + Axum + Askama** static site generator and local preview server (`mud-blog`).
- **Text layout:** the browser balances short titles and summaries. Long news search and draft headlines load `@chenglou/pretext` only for short final lines, keeping the original text and line count.
- **Markdown content** under `posts/` (`projects/`, `cfp/`, `news/`), plus LaTeX CV assets in `cv/`. See the [CV template and font licenses](cv/README.md#cv-licenses-and-attribution).
- **Cloudflare Pages + Functions** deployment with edge news search / focused brief APIs.
- Restrained editorial glass UI: full-width `1240px` layouts, light/dark themes, zero neon/aurora blobs.

## Routes

- `/` — Personal overview, research clusters, selected work, and recent writing.
- `/projects/` — Interactive systems & research projects index.
- `/cv/` — Structured CV page and printable PDF (`/cv/jinhyuk-kim-cv.pdf`).
- `/writing/` — Engineering and paper notes in publication order; project case studies and automated feeds have separate directories.
- `/cfp/` — Automated wireless/networking Call-for-Papers radar + `.ics` calendar feed.
- `/news/` & `/news/search/` — Weekly news picks, the collected digest (rolling 60-day archive), and focused-issue search lab.
- `/posts/<slug>/` — Individual Markdown posts and digests.

## Commands

```bash
npm run build         # cargo run -- build -> dist/
npm test              # cargo test + python/node unit tests
npm run lint          # cargo fmt + clippy + state check + eslint + biome
npm run test:browser  # Playwright end-to-end & visual checks
npm run dev           # serves 0.0.0.0:4173
```

## Automation

- **Weekly news picks** (`scripts/publish-news-picks.sh`, on a workstation timer): publishes up to ten papers and repositories, each with a drawing. See [news automation](docs/news-automation.md).
- **Weekly AI News Digest** (`.github/workflows/update-news-digest.yml`): generates dated briefs, refreshes the archive and latest feeds, and keeps a 60-day rolling window. Each issue links to an immutable public source snapshot.
- **Daily CFP Radar** (`.github/workflows/update-cfp-radar.yml`): validates and refreshes tracked wireless/networking conference deadlines (`config/cfp_sources.json`), updates `posts/cfp/cfp-radar.md`, JSON feeds, and `static/cfp/radar.ics`. See [CFP automation](docs/cfp-automation.md).
  The [standalone CFP Radar package](cfp-radar/) includes the collector, calendar exporter and browser filters. Its [MIT License](cfp-radar/LICENSE) covers that package only, not the rest of this site, its watchlist, snapshots or third-party excerpts.
- **Cloudflare Pages Deploy** (`.github/workflows/deploy-cloudflare-pages.yml`): runs build/test/lint, publishes `dist/`, and smoke-tests live v3 routes.

## Content

Add posts as Markdown files under `posts/<folder>/` with frontmatter:

```md
---
title: Example
date: 2026-11-25
tags: [research, systems]
accent: '#b87945'
---

Body...
```

See the [content guide](docs/content-guide.md#project-discovery-and-result-artifacts) for project facets, primary action links and the measurement source. The [MWC’26 figure kit](static/media/mwc26-kit/v3/README.md) explains how to reproduce the two prints and calculate relative changes from the published aggregates.

## Copyright and reuse

© Jinhyuk Kim. Unless a separate license applies, I reserve the rights to my code, writing, images, site design and personal CV content. You can link to the site and view or fork this repository under GitHub’s terms. Please ask before reusing my work beyond what those terms or the law allow.

The [CFP Radar license](cfp-radar/LICENSE) applies only to that package's code. The [CV credits](cv/README.md#cv-licenses-and-attribution) cover the template and its adaptations, class file and fonts, not the personal details in the résumé. Third-party material remains subject to its owners’ terms.

### CFP Radar data

The CFP data this site publishes is licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/): [`/cfp/data/latest.json`](https://mud-blog.pages.dev/cfp/data/latest.json), the calendar feeds [`/cfp/radar.ics`](https://mud-blog.pages.dev/cfp/radar.ics) and `/cfp/data/radar.ics`, and the watchlist in [`config/cfp_sources.json`](config/cfp_sources.json). Excluded: text quoted from official calls (in the `publicNote`, `deadlineSignals` and `structuredDeadlineSignals` fields, and such text inside calendar descriptions) and third-party metrics. That material remains subject to its owners’ terms.

- Attribution: `CFP Radar (https://mud-blog.pages.dev/cfp/), CC BY 4.0`. A name is not required; the link is enough.
- The data is provided as is, without warranty. Confirm every deadline on the official call.
- The collector runs once a day. Poll at most hourly and use `generatedAt` to detect a new snapshot. The JSON shape is not versioned and may change.
- Report data problems or request venues through [GitHub issues](https://github.com/mud-the-developer/blog/issues).
