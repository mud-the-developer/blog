---
title: Call for Papers — Automated Deadline Pipeline
slug: cfp-radar-system
date: 2026-06-10
period: 2026 – Present
role: Blog Automation · Rust + GitHub Actions + Cloudflare Pages
category: system
status: active
featured: true
themes: [ai-ran, systems]
stack: [Rust, Tokio, Askama, iCalendar, Cloudflare Pages]
demo_url: /cfp/
demo_label: Browse CFP deadlines
repo: https://github.com/mud-the-developer/blog
tags: [project, system, rust, cfp, automation]
description: Daily Rust pipeline that tracks official calls for papers across wireless communications, AI/systems, and networking, emitting verified JSON and .ics calendar feeds.
publish: true
---

## Overview

**Call for Papers (CFP)** is an automated static-plus-data pipeline built in Rust that monitors official conference, workshop, and journal special issue calls across wireless communications, AI-RAN, networking, and ML systems.

<figure class="project-action" data-project-action="cfp-radar-system">
  <figcaption><strong>From author deadline to calendar entry</strong></figcaption>
  <p class="action-note">Open a call to see its evidence and what the radar published in the <a href="https://github.com/mud-the-developer/blog/blob/303b04576083020c27f63725f04973c55e5af3c7/data/cfp/latest.json">original December 2, 2026 capture</a>. Compare that historical record with the published feeds. Use the official call to check for updates before submitting.</p>
  <details class="action-panel" data-cfp-example="DySPAN" data-cfp-edition="2027" data-cfp-uid="DySPAN%3ASome%282027%29%3AConference%3A@mud-blog.pages.dev" data-cfp-captured-start="DTSTART;VALUE=DATE:20261207" open>
    <summary>DySPAN 2027 · Date only</summary>
    <p><a data-cfp-official href="https://dyspan2027.ieee-dyspan.org/call-papers">Official DySPAN call</a>: “Paper Submission Deadline” — “7 December 2026”. The submission row gives neither a time nor a timezone.</p>
    <p><strong>Event:</strong> May 17–20, 2027, in Ottawa, Canada. These are conference dates, not submission dates.</p>
    <p><strong>Calendar at capture:</strong> All-day planning marker on December 7, not a midnight submission cutoff.</p>
    <div class="action-controls" data-cfp-controls hidden>
      <button type="button" data-cfp-check>Check published feeds</button>
    </div>
    <div data-cfp-result role="status"></div>
  </details>
  <details class="action-panel" data-cfp-example="ISIT" data-cfp-edition="2027" data-cfp-uid="ISIT%3ASome%282027%29%3AConference%3A@mud-blog.pages.dev" data-cfp-captured-start="DTSTART:20270111T115900Z">
    <summary>ISIT 2027 · Exact cutoff</summary>
    <p><a data-cfp-official href="https://2027.ieee-isit.org/call-papers">Official ISIT call</a>: “Paper submission deadline: January 10, 2027 (23:59 AoE)”. The April 17 cutoff is for the final manuscript, not the original submission.</p>
    <p><strong>Calendar at capture:</strong> A timed marker at January 11, 11:59 UTC / 20:59 KST. Anywhere on Earth is UTC−12, so the local January 10 submission date and UTC calendar date differ.</p>
    <div class="action-controls" data-cfp-controls hidden>
      <button type="button" data-cfp-check>Check published feeds</button>
    </div>
    <div data-cfp-result role="status"></div>
  </details>
  <details class="action-panel" data-cfp-example="SEC" data-cfp-edition="2027" data-cfp-uid="SEC%3ASome%282027%29%3AConference%3A@mud-blog.pages.dev">
    <summary>SEC 2027 · Unconfirmed</summary>
    <p><a data-cfp-official href="https://acm-ieee-sec.org/2027/call_for_papers.php">Official SEC call</a>: “Paper submission” — “TBD”. The tentative conference dates are not author deadlines.</p>
    <p><strong>Calendar at capture:</strong> No event. The call stays on the watchlist until the radar can verify an author deadline.</p>
    <div class="action-controls" data-cfp-controls hidden>
      <button type="button" data-cfp-check>Check published feeds</button>
    </div>
    <div data-cfp-result role="status"></div>
  </details>
  <p class="action-note"><a href="/cfp/">Open the full CFP Radar</a> for current calls and subscriptions, or read the published <a data-cfp-json href="/cfp/data/latest.json">JSON</a> and <a data-cfp-calendar href="/cfp/radar.ics">iCalendar feed</a>.</p>
</figure>

## Architecture

- **Daily Discovery & Verification**: `mud-blog cfp update` scrapes configured official venue pages and validates deadline evidence before updating `data/cfp/` and `static/cfp/`.
- **Single-Snapshot Design**: Replaces one live dashboard without noisy archive clutter; unconfirmed or stale venues are flagged instead of silently injected into calendar feeds.
- **Calendar & Data Feeds**: Emits both machine-readable `/cfp/data/latest.json` and subscribable `/cfp/radar.ics` (`webcal://`) feeds.

## Deadline precision

The radar keeps date-only calls as all-day planning markers. It publishes a timed event only when the submission record itself gives both a clock and a supported timezone. The [CoNEXT 2027 CFP](https://conferences2.sigcomm.org/co-next/2027/partials/cfp.html) lists two paper-submission dates, **December 4, 2026** and **June 4, 2027**, without a time in either row. The radar does not apply the schedule-wide clock to those rows. By contrast, the ISIT submission row explicitly gives **23:59 AoE**, and the dashboard closes that call at the corresponding instant.

An extension keeps the same event ID in the subscribed feed, but an earlier date's cutoff is not assumed to apply to the new date. A Google Calendar add link creates a separate copy that does not receive later changes.

## Automated Endpoints

- Page: [Call for Papers](/cfp/)
- JSON feed: [/cfp/data/latest.json](/cfp/data/latest.json)
- Calendar feed: [/cfp/radar.ics](/cfp/radar.ics)
