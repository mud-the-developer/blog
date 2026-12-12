---
title: Paseo Tools — Usage and Agent Approvals
slug: paseo-tools
date: 2026-12-12
period: Dec. 2026 – Present
role: Creator · Developer Tools
category: project
status: active
featured: false
themes: [systems]
stack: [Paseo, Oh My Pi, TypeScript, Rust, Win32]
repo: https://github.com/mud-the-developer/paseo-omp-usage
demo_url: /posts/paseo-tools/#compare-windows
demo_label: Recalculate the two limits
tags: [project, oss, paseo, omp, usage, quotas, companion, codex, claude, antigravity, windows, plugin, agent]
lang: en
description: Combine usage across coding accounts without counting a missing report as zero. A separate Windows companion brings agent permission requests to the desktop.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/paseo-tools-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/paseo-tools.png?v=1" width="1280" height="720" alt="The weekly mean is 50% across three logins: 45%, 93% and 12%. Only the third reports a five-hour limit, also 50%." decoding="async"></picture>
  <figcaption>Sample values from the <a href="https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/tests/omp-usage.test.mjs#L105-L125">plugin’s Codex test</a>. A dash means the login did not report that limit.</figcaption>
</figure>

## Overview

Two limits on the same usage card both read **50%**. One is the average of three logins. The other describes just one. If I treated the two missing reports as zero, the second number would drop to 17% without anyone doing any less work.

I built a [Paseo plugin](https://github.com/mud-the-developer/paseo-omp-usage) to combine the usage reports from Oh My Pi (OMP), the coding agent I use with Paseo. The distinction matters when logins on different plans report different limits.

<figure class="project-action" data-project-action="paseo-tools" id="compare-windows">
  <figcaption>Which logins report each limit?</figcaption>
  <p class="action-note">A, B and C report 45%, 93% and 12% weekly usage. Only C reports a five-hour limit. These are test values, not live accounts.</p>
  <div data-usage-controls hidden>
    <p class="action-note">Uncheck Login C to see which number disappears.</p>
    <div class="action-controls">
      <label><input type="checkbox" data-week="45" checked> Login A</label>
      <label><input type="checkbox" data-week="93" checked> Login B</label>
      <label><input type="checkbox" data-week="12" data-short="50" checked> Login C</label>
    </div>
  </div>
  <div class="action-panel" role="status" aria-atomic="true">
    <p>7 days: <strong data-usage-week>50% used across 3 logins</strong></p>
    <p>5 hours: <strong data-usage-short>50% used by 1 login</strong></p>
  </div>
</figure>

## What the average measures

Each reporting login gets one vote, regardless of plan size. If one login lists the same limit twice, the [combining rule](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/server/quota-windows.mjs#L73-L135) takes its higher reading. The next reset is the earliest one reported for that window. This is a mean of percentages, not a pool of transferable credits.

The plugin keeps separately metered weekly limits apart. Conversely, if several Antigravity models draw on the same quota, that quota appears once. For Codex, the [saved resets view](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/assets/saved-resets.png) sorts by expiry. Spending one requires confirmation and cannot be undone. This page only does the arithmetic.

## When an agent needs an answer

[Paseo Companion for Windows](https://github.com/mud-the-developer/paseo-companion/releases/tag/v0.1.1) is a separate app. A desktop character raises its hand when a coding agent needs permission. I can step through pending requests and allow or deny each one without bringing the whole Paseo window forward.

The [session dashboard](https://github.com/mud-the-developer/paseo-companion/blob/31d7d145450a764efc3fd42612c17bc508a2a748/docs/preview-dashboard.png) groups requests, failures and running work. The [workstation configuration](https://github.com/mud-the-developer/omp-paseo-harness/tree/6783a670cf7363db6b7ce54fbfb3fb8687fa85f3) documents how I assign the work and route code review to a different model family.
