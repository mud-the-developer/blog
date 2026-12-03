# Content Guide: Projects, Writing, CV, and Feeds

This site is statically built with Rust (`Tokio + Askama`) from Markdown posts under `posts/`, your LaTeX CV under `cv/`, and cached Scholar metrics under `data/scholar/publications.json`.

## 1. Adding a New Project

Create a Markdown file in `posts/projects/<your-slug>.md` with this frontmatter:

```markdown
---
title: Project Title
slug: project-slug
date: 2026-11-26
period: Sep. 2026 – Present
role: Author · RAMO Lab / Personal
category: project
status: active
featured: true
themes: [ai-ran, hybrid-llm]
stack: [Rust, PyTorch, O-RAN]
repo: https://github.com/mud-the-developer/your-repo
demo_url: https://example.com
demo_label: Browse the examples
paper_url: https://arxiv.org/abs/xxxx.xxxxx
tags: [project, systems]
lang: en
description: Concise one-line technical summary shown on cards and social previews.
publish: true
---

## Overview

Write the project overview, architecture, experiments, code blocks, or math here.
```

Then run `npm run build` (or push to `main` when ready) — the project automatically appears on:
- `/projects/` full project directory
- `/` homepage Selected Work grid (when `featured: true`)
- `/posts/<slug>/` full case-study page with TOC, syntax highlighting, code copy buttons, MathML equations, and prev/next navigation
- Command palette (`Cmd/Ctrl+K`), `/rss.xml`, and `/sitemap.xml` (with `<lastmod>`)

Use `publish: false` in a post’s frontmatter to exclude it from the site, feeds, sitemap, navigation and search. Omitting `publish` keeps the post public. This controls the generated site only: a draft committed to the public Git repository is still public there.

### Project discovery and result artifacts

Use `demo_url` and `demo_label` for one action beyond reading the case study: a named release, public test record, live tool or results section. Without a label the link is named “Project resource” plus the project title. Omit a URL if there is no corresponding resource. The directory maps `demo` to Research, `project` to Tools and `system` to Automation; new category names become filters automatically. Search uses card text, tags and themes from frontmatter. `/projects/?category=tools&q=wayland` opens a filtered view, while no-script visitors get the entire linked directory.

`static/media/mwc26-kit/measurements.json` supplies the MWC’26 feature, tables and figure kit. Keep operands and reported percentages as decimal strings to retain displayed precision. Keep the article’s `Experimental Highlights` heading and `<!-- mwc26-results -->` marker: Rust inserts the six comparisons there. Both the research article and mudplot use `<!-- mwc26-downloads -->` for resource links and run instructions. The kit recreates figures and checks arithmetic, not the beamforming experiment. See the [kit README](../static/media/mwc26-kit/README.md) to edit the inputs or rebuild its ZIP.

Implementation precedents, not dependencies:

- [Bootstrap Icons’ gallery search](https://github.com/twbs/icons/blob/ce0e49dd063243118a115f17ad1fe1fe7576d552/docs/assets/js/search.js) indexes rendered metadata and restores the query from the URL. Here native substring matching and browser history are enough.
- [Sphinx-Gallery’s example generator](https://github.com/sphinx-gallery/sphinx-gallery/blob/dbbd67623a36ccba192d10ba6eab992f321a1f29/sphinx_gallery/gen_rst.py) puts downloadable source and a ZIP beside the output, so the reader can take the example they just inspected.
- [GOV.UK Frontend’s table template](https://github.com/alphagov/govuk-frontend/blob/186a1fc79cd8de364de3509ff5cac95de935f4c5/packages/govuk-frontend/src/govuk/components/table/template.njk) uses native captions and scoped row/column headers. Keep those relationships when styling the comparisons for narrow screens.

### Project demo videos

Make each film a self-contained project summary. Name the tool or experiment, follow one worked example, and hold the outcome long enough to read. The viewer should understand the result with the sound off and without reading the article. Use the caption next to the player for the source or a qualification, not as a substitute for the explanation.

```bash
npm --prefix video run render:mudplot              # both sizes and themes
npm --prefix video run render:all -- dark compact  # just the square dark versions
```

The wide MP4 is 1920×1080; the square MP4 is 960×960. Each has a PNG poster taken at the frame chosen in `video/render.mjs`. In `static/media/`, append `-compact` for square and then `-dark` for dark; posters end in `-poster.png`. In the square version, put the explanation above the example and keep its type at least 36 units on the 640-unit canvas. Check at a 320px viewport with the native controls visible: the play button, time and seek bar must not cover the result.

Use English for all on-screen text, including sample documents, interface labels, captions and posters. Rendering uses the pinned Inter and JetBrains Mono faces. The finished videos do not load fonts.

Use [`posts/projects/mudplot.md`](../posts/projects/mudplot.md) as the figure template. With JavaScript enabled, the player loads only the matching movie and poster and keeps the playhead when the screen or theme changes. Without JavaScript, the native `<source media>` list selects the layout and system appearance. To replace just one film, increment `data-cut` on its `<noscript>` (default `3`) and use the same `?cut=` value on all four native sources. Render only that film; keep all other revisions unchanged.

The player downloads the selected MP4 into a browser Blob so it remains seekable even if the host ignores byte ranges. When the browser signals a data-saving preference, the matching poster appears first; selecting **Play video** starts the download. Without JavaScript the native player remains available. Keep `blob:` in the site’s `media-src` policy.

The [HWP form study](../posts/projects/hwp-editor-public.md) starts with only a poster. **Edit the sample form** loads a self-hosted [Remotion Player](https://www.remotion.dev/docs/player/player); **Play video** loads the MP4 instead. Both use `HwpEditorDemo.tsx`. Keep the sample’s grid, type and signature line fixed, put the before/after text outside the paper, and check that a wide entry cannot replay across a cell border. This illustrates a bounded edit, not arbitrary HWPX parsing or a guarantee about pagination. `npm --prefix video run render:hwp` rebuilds the player bundle, films and posters together; keep their cut revision in sync.

Choose a poster that makes sense before playback. The mudplot poster also appears in the project directory and the MWC’26 article; bump both references when replacing the film. Keep its grayscale and patterned PDF proofs in the same frame and registered to the same scale. In the two MWC films, label the radio paths as schematic and keep the VIAVI measurements separate from the illustration.

The mudplot article’s `<!-- mudplot-print-inspector -->` marker inserts the split print at `#inspect-the-print`; the original PDFs and kit remain at `#rebuild-the-print-proofs`. The site build requires both PNGs in `video/public/mudplot-print/` and copies them unchanged to `assets/proofs/mudplot/`. It does not render the PDFs or the plates. The inspector shows both registered plates without JavaScript; its optional controls change the split and crop the same plate pixels to show the ink.

To regenerate the plates, install the [kit’s renderer dependencies](../static/media/mwc26-kit/requirements.txt) and Poppler’s `pdftocairo`, then run `python video/export-mudplot-print.py`. The wrapper reads the kit data, writes the downloadable PDFs to `static/media/` and rasterizes them into `video/public/mudplot-print/`. Normal site builds and film renders use these checked-in plates and do not need Python. If the figure geometry changes, check that the inspector crop still frames the upper pair of bars and that the whole-sheet split still crosses all four.

## 2. Writing Notes, Code & Math

- **Writing archive (`/writing/`)**: Put engineering essays in `posts/blog/*.md` and paper notes in `posts/papers/*.md`. Each published note appears once, newest first, and links to its own sources. Keep project case studies in `/projects/` and daily updates in `/cfp/` or `/news/`; the home page links to the five latest independent notes.
- **Syntax highlighting**: Fenced code blocks (`rust`, `python`, `js`/`ts`, `bash`, `powershell`, `go`, `cpp`, `json`, `yaml`, `toml`, `latex`, `html`, `css`) are highlighted at build time with a copy button and zero client-side highlighter payload.
- **LaTeX math**: Inline (`$...$`) and display (`$$...$$`) equations are rendered to static MathML Core at build time (zero CDN dependencies, CSP-safe).
- **RSS feeds**: `/rss.xml` syndicates projects, writing, and CFP updates; `/news/rss.xml` syndicates daily AI news briefs.

## 3. Updating Your CV & Scholar Metrics

Your LaTeX CV source lives in `cv/`:

- `cv/resume.tex` — header metadata (name, title, affiliation, email, links)
- `cv/resume/summary.tex` — research summary
- `cv/resume/education.tex` — degrees
- `cv/resume/experience.tex` — lab, visiting research, and internship roles
- `cv/resume/publications.tex` — published papers (commented `%` entries stay hidden)
- `cv/resume/programs.tex` — demonstrations and programs
- `cv/figures/` — organization emblems

Google Scholar citation counts are read offline from `data/scholar/publications.json`, synced from the companion `vercel_google_scholar_publications` cache:

```bash
npm run scholar:sync  # refreshes data/scholar/publications.json (keeps existing cache on network failure)
npm run cv:pdf        # compiles cv/resume.pdf via tectonic (or xelatex if configured)
npm run build         # re-parses cv/resume/*.tex + Scholar cache into /cv/, /, and /cv/jinhyuk-kim-cv.pdf
```

For a publication, link its title in `cv/resume/publications.tex` to the DOI. Record shared credit there, using `\cvEqualContribution` for the author note. Verify bibliographic fields against the publisher, place the `.bib` in `static/media/`, and associate it with the DOI in `src/cv.rs`. The copy button and download use exactly those bytes; Scholar supplies citation counts, not bibliographic metadata. Rebuild `cv/resume.pdf` when the LaTeX changes.
