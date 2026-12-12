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
tags: [project, system, rust, cfp, automation, deadlines, conference, calendar, extensions, submissions]
description: Find a call for papers, check the official submission deadline and subscribe to extensions. A date-only call stays an all-day reminder, not an invented cutoff.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/cfp-radar-system-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/cfp-radar-system.png?v=1" width="1280" height="720" alt="December 2, 2026 capture: DySPAN’s date-only deadline yields a December 7 all-day planning marker. ISIT’s January 10 23:59 Anywhere on Earth becomes January 11 11:59 UTC. SEC is unconfirmed and has no event." decoding="async"></picture>
  <figcaption>Three submission records from the <a href="https://github.com/mud-the-developer/blog/blob/303b04576083020c27f63725f04973c55e5af3c7/data/cfp/latest.json">December 2, 2026 capture</a>.</figcaption>
</figure>
<div>

## Overview

The organisers moved a paper deadline by two weeks. Would my calendar move with it? For the DySPAN conference, the answer depended on whether I subscribed to the calendar or saved a copy of one event.

I built [CFP Radar](/cfp/) to plan submissions across wireless, networking and machine learning. It brings calls for papers from conferences, workshops and journal special issues together, with the official source beside each deadline.

</div>
</div>

## Finding a venue

On the radar, choose **Conference** and search `Dublin` for IFIP Networking 2027. Expand the row and compare the paper deadline with the [organisers’ call](https://networking.ifip.org/2027/index.php/author-info/call-for-papers). On a phone, the venue and deadline stay together while the details are folded away. **Due ≤ 30d** narrows the view to the next month.

## Following an extension

The [December 2 calendar](https://github.com/mud-the-developer/blog/blob/303b04576083020c27f63725f04973c55e5af3c7/static/cfp/radar.ics#L32-L45) listed **December 7** for DySPAN. After the [official extension](https://dyspan2027.ieee-dyspan.org/call-papers), the [December 12 calendar](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/static/cfp/radar.ics#L81-L94) listed **December 21**. Same event identifier, still all day.

With a [calendar subscription](/cfp/radar.ics), a calendar client can move that event on its next refresh. **+ GCal** makes a separate copy. I have to update that copy myself. The comparison below keeps the December 2 wording alongside a check of the currently published feeds.

<figure class="project-action" data-project-action="cfp-radar-system">
  <figcaption><strong>From author deadline to calendar entry</strong></figcaption>
  <p class="action-note">Open a call to see its evidence and what the radar published in the <a href="https://github.com/mud-the-developer/blog/blob/303b04576083020c27f63725f04973c55e5af3c7/data/cfp/latest.json">original December 2, 2026 capture</a>. Compare that historical record with the published feeds. Use the official call to check for updates before submitting.</p>
  <details class="action-panel" data-cfp-example="DySPAN" data-cfp-edition="2027" data-cfp-uid="DySPAN%3ASome%282027%29%3AConference%3A@mud-blog.pages.dev" data-cfp-captured-start="DTSTART;VALUE=DATE:20261207" open>
    <summary>DySPAN 2027 · Date only</summary>
    <p><a data-cfp-official href="https://dyspan2027.ieee-dyspan.org/call-papers">Official DySPAN call</a> at capture: “Paper Submission Deadline” — “7 December 2026”. The submission row gave neither a time nor a timezone.</p>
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

Each day `mud-blog cfp update` checks the official pages and builds a snapshot for the table and calendar. When a venue fails to load, the [collection rules](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/docs/cfp-automation.md#L18-L28) let a last-confirmed date carry a cached warning for up to seven days. A stale date stays available for inspection but drops out of the calendar. The page also flags an overall snapshot older than 36 hours.

## Deadline precision

A timed event needs a clock and a supported time zone on the submission record itself. The [CoNEXT 2027 call](https://conferences2.sigcomm.org/co-next/2027/partials/cfp.html) gives an Anywhere on Earth rule for the schedule, but lists **December 4, 2026** and **June 4, 2027** without times on the two rows. Both become all-day reminders. ISIT gives an exact time with its submission date, so that entry marks an instant.

An extension never inherits a clock from the old deadline. An all-day reminder is a planning aid, not permission to submit until midnight. The venue’s own instructions govern the submission.

## Automated Endpoints

- Page: [Call for Papers](/cfp/)
- JSON feed: [/cfp/data/latest.json](/cfp/data/latest.json)
- Subscribable calendar: [/cfp/radar.ics](/cfp/radar.ics) (supports `webcal://`)
