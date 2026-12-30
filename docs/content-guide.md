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

`static/media/mwc26-kit/v3/measurements.json` supplies the MWC’26 feature, tables and current `kit-v3.zip`. Serve the four v3 source files under `/assets/media/mwc26-kit/v3/`. The original standalone URLs must still return the files from `kit-v2.zip`, even with a `?v=2` query. Keep both historical ZIPs (`kit.zip` and `kit-v2.zip`) intact. Store the slide’s literal percentage and its basis separately. Label a percentage of baseline as such in the table itself; calculate relative change from the displayed operands. The [kit](../static/media/mwc26-kit/v3/README.md) reproduces the figures and table, not the experiment. Both the research article and mudplot use `<!-- mwc26-downloads -->` for the same files and run instructions.

Keep the `Experimental Highlights` heading and `<!-- mwc26-results -->` in the research article: the project directory links to that section.

Implementation precedents, not dependencies:

- [Bootstrap Icons’ gallery search](https://github.com/twbs/icons/blob/ce0e49dd063243118a115f17ad1fe1fe7576d552/docs/assets/js/search.js) indexes rendered metadata and restores the query from the URL. Here native substring matching and browser history are enough.
- [Sphinx-Gallery’s example generator](https://github.com/sphinx-gallery/sphinx-gallery/blob/dbbd67623a36ccba192d10ba6eab992f321a1f29/sphinx_gallery/gen_rst.py) puts downloadable source and a ZIP beside the output, so the reader can take the example they just inspected.
- [GOV.UK Frontend’s table template](https://github.com/alphagov/govuk-frontend/blob/186a1fc79cd8de364de3509ff5cac95de935f4c5/packages/govuk-frontend/src/govuk/components/table/template.njk) uses native captions and scoped row/column headers. Keep those relationships when styling the comparisons for narrow screens.

### One project, one demonstration

Choose the medium by what the reader can actually do. If the browser can produce the project's output, let the reader do that operation. If the interesting work requires hardware, a desktop, an agent, or an experimental testbed, follow one documented run in a film. A download or source citation is evidence, not a reason to embed another player. Use English on screen, including sample documents and posters.

Open a case study with a static plate that shows its result or a limit of its evidence. Put the takeaway in the image alternative and the source in a short caption. The plate is not a second demonstration. Follow the [drawing and export guide](../scripts/project-plates/README.md) for the light and dark PNGs; both must remain legible on a 320px screen.

The MWC plates compare steering decisions, not recorded positions. The 2025 drawing holds phone positions fixed to show inter-cell interference. The 2026 drawing shows two possible aims at one site during a reporting gap. Identify them as schematics in the captions. Keep the measured values and sources separate: the 2026 demo calls its baseline “conventional.”

| Project | Medium | What the reader gets |
| --- | --- | --- |
| [Matter Design](../posts/projects/matter-design.md) | Interactive | Vary the tint of nine finishes between two renders of the current material board. The labels and line behind the samples stay in place. |
| [Paseo Tools](../posts/projects/paseo-tools.md) | Interactive | Recalculate two usage windows from three public test logins. Explain manual Codex resets with the published four-login screenshot and the actual confirmation wording. Never connect to an account, spend a reset or grant an approval here. |
| [Rusty Note](../posts/projects/rusty-note.md) | Interactive | Edit one rendered task and download a Markdown copy. Unedited blocks and CRLF bytes survive; this does not simulate native conflict detection. |
| [AI News Digest](../posts/projects/ai-news-digest-system.md) | Interactive | Select papers from a dated candidate snapshot, not necessarily from the finished issue. The download includes the selected titles, links and provenance. Going back must keep its count and button in sync with the restored checkboxes. |
| [CFP Radar](../posts/projects/cfp-radar-system.md) | Interactive | Compare an official submission record with the current published JSON and iCalendar. Distinguish an all-day marker, an exact cutoff and no event. Keep historical evidence dated. |
| [HWP Editor](../posts/projects/hwp-editor-public.md) | [Film](https://mud-blog.pages.dev/posts/hwp-editor-public/#edit-the-form) | An agent changes a body phrase without rebuilding the form. The embedded text preview still shows the original. Compare the two real files; the request and margin mark are illustrations. |
| [mudplot](../posts/projects/mudplot.md) | Film | Compare two exports from the same data and scale: plain gray versus stripes and dots. Keep both visible. Narrow screens get the same crop from each plate. |
| [MWC’25](../posts/projects/mwc25-drl-beamforming.md) | Film | A learned association hands off one UE; both sites adjust beams. Attribute simulated average power to the recorded VIAVI console, not physical base stations or the animated handover. |
| [MWC’26](../posts/projects/mwc26-ai-ran-beamforming.md) | Film | Contrast steering at the last report with steering at a one-step forecast. Label the schematic separately from the case study’s VIAVI simulation aggregates. |
| [Rusty Island](../posts/projects/niri-desktop-suite.md) | Film | Hover over the notch, then expand two sample Build notifications. The pixels come from the Rust renderer, not a desktop recording. The plate distinguishes the Windows main branch from the Linux development branch. |
| [LicheeRV Nano FIDO2](../posts/projects/licheerv-nano-fido2.md) | Film | Follow registration, assertion, and another assertion after service restart on a physical USB key. Show the reported counter change, not a simulated WebAuthn login. |

In an interactive article, keep reference content and usable source links in the HTML. Load only its own module. A failed fetch must not be presented as evidence of a missing record. A browser download creates a new file; it does not save changes to a visitor’s open document.

Rusty Note’s `static/media/rusty-note-example/saved.md` is a CRLF reference, not hand-written expected output. To replace it, initialize the upstream v1.1.0 `inline_session::Note` with the page’s original Markdown, activate the task’s parsed source range, use `sync_styled` with a single plain run and call `save_original`. Keep the original backup identical to the page input. The browser test compares the downloaded copy with that file for the documented task text.

### Rendering and evidence

```bash
npm --prefix video run render:mudplot              # both sizes and themes
npm --prefix video run render:all -- dark compact  # just the square dark versions
```

The wide MP4 is 1920×1080; the square MP4 is 960×960. Pick the poster frame in `video/render.mjs` from the final result: someone who never starts the film should still see what changed. In `static/media/`, append `-compact` for square and then `-dark` for dark; posters end in `-poster.png`. In the square version, put the explanation above the example and keep its type at least 36 units on the 640-unit canvas. At a 320px viewport, check the poster first, then start playback and make sure the native controls do not cover the result.

Rendering uses pinned Inter and JetBrains Mono faces. Finished movies do not load fonts or execute JavaScript.

Use [`posts/projects/mudplot.md`](../posts/projects/mudplot.md) as the figure template. With JavaScript enabled, only the matching poster loads at first. Selecting the poster or **Play video** downloads and starts the film. Changing the screen size or theme keeps the playhead and paused or playing state. Without JavaScript, the native `<source media>` list selects the layout and system appearance. To replace just one film, increment `data-cut` on its `<noscript>` (default `3`) and use the same `?cut=` value on all four native sources. Render only that film; keep all other revisions unchanged.

For Rusty Island, regenerate the three native frames on Linux with Noto Sans installed: `cargo run --locked --manifest-path video/rusty-island-fixture/Cargo.toml -- video/public/rusty-island`. The fixture pins the upstream revision and uses two notifications already in the history, not an arrival banner. Run `python scripts/project-plates/render.py niri-desktop-suite` and `npm --prefix video run render:niri` to rebuild only this plate and film. Keep the old article address, anchors and directly linked `niri-desktop-suite` media; the current film uses `rusty-island` filenames.

The player downloads the selected MP4 into a browser Blob so it remains seekable even if the host ignores byte ranges. If the download fails, readers can retry or open the MP4 directly. Keep `blob:` in the site’s `media-src` policy.

The HWP Editor directory action opens the inline film at `/posts/hwp-editor-public/#edit-the-form`. Label it as the earlier single-phrase edit, not the new report writer. Render the nine-second comparison with `npm --prefix video run render:hwp`. Its four `hwp-form-comparison` movies and posters use the shared player and match the reader’s theme and screen size. The poster at frame 240 shows the original beside the working copy.

The old `/projects/hwp-editor/film/` page forwards to the article. Its direct `proof-*` URLs and the older flat `hwp-editor-public` media URLs remain available for published links. The [standalone film’s source](../video/hwp-proof/composition/index.html) is kept as an archive.

For the HWP example, use the [document tool revision](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/native/HWPReview.Native/Bridge/omp-hwpx-edit.mjs) linked in the article, not the older rc.5 installer. In a virtual environment with its Python requirements, run `python video/export-hwp-example.py /path/to/hwp-editor-public`. It runs the public offline command, checks the retained original and every ZIP member, and writes the downloadable pair to `static/media/hwp-agent/`. It does not run a model or check Hancom pagination.

Project rows and selected work show a [small preview of the article plate](../scripts/project-plates/README.md#rebuild-the-plates) when both light and dark exports are available. Without the pair, the project keeps its text and links.

The featured comparison above the directory uses smaller copies of the mudplot film’s posters. After rendering a new cut, run `python scripts/project-plates/render.py --previews-only mudplot` and bump all four `?cut=` values in `templates/projects.html`. `#inspect-the-print` points to the single native film; `#rebuild-the-print-proofs` keeps the paper PDFs and figure kit. Run `python video/export-mudplot-print.py` with the [kit dependencies](../static/media/mwc26-kit/v3/requirements.txt) and Poppler to regenerate the PDF plates, or `python video/export-mudplot-print.py --dark-from-plates` with Pillow to regenerate only their dark display versions. The dark mapping changes the paper and ink tones without redrawing any bar, hatch or dot. Do not recolor the downloadable print PDFs.

## 2. Writing Notes, Code & Math

- **Writing archive (`/writing/`)**: Put engineering essays in `posts/blog/*.md` and paper notes in `posts/papers/*.md`. Each published note appears once, newest first, and links to its own sources. Keep project case studies in `/projects/`, daily deadline updates in `/cfp/` and weekly news in `/news/`; the home page links to the five latest independent notes.
- **Syntax highlighting**: Fenced code blocks (`rust`, `python`, `js`/`ts`, `bash`, `powershell`, `go`, `cpp`, `json`, `yaml`, `toml`, `latex`, `html`, `css`) are highlighted at build time with a copy button and zero client-side highlighter payload.
- **LaTeX math**: Inline (`$...$`) and display (`$$...$$`) equations are rendered to static MathML Core at build time (zero CDN dependencies, CSP-safe).
- **RSS feeds**: `/rss.xml` syndicates projects, writing, and CFP updates; `/news/rss.xml` syndicates the weekly news picks and digest.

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
