---
title: Paseo Tools — Usage, Codex Resets and Approvals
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
demo_url: /posts/paseo-tools/#codex-saved-resets
demo_label: See how manual resets work
tags: [project, oss, paseo, omp, usage, quotas, companion, codex, saved resets, manual reset, claude, antigravity, windows, plugin, agent, approvals, harness]
lang: en
description: I track usage across logins, apply saved Codex resets manually and answer permission requests on Windows. A separate harness assigns work and review.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/paseo-tools-dark.png?v=2" width="1280" height="720"><img src="/assets/media/project-plates/paseo-tools.png?v=2" width="1280" height="720" alt="Logins 1 and 2 each have one saved reset. Login 1’s expires first. Login 4 has used 90% of its week but has no reset." decoding="async"></picture>
  <figcaption>Four sample logins from the <a href="https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/assets/saved-resets.png">published plugin screen</a>. The highlighted reset expires first.</figcaption>
</figure>
<div>

## Overview

In this example, login #4 has used 90% of its weekly allowance and has no saved reset. The reset that expires on January 10 belongs to **login #1**. I can see both logins together, but I can’t transfer a reset between them.

I built three tools around Paseo, where I manage coding agents. The **usage plugin** tracks limits and lets me reset Codex manually. The **Windows companion** brings permission requests to my desktop. The **harness** assigns the work and the review.

</div>
</div>

## Codex saved resets

The standalone [Oh My Pi (OMP) usage plugin](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/README.md) lets me reset a login’s usage limits before its scheduled refill. Oh My Pi manages the logins. I choose which one to reset in Paseo.

<figure class="project-exhibit">
  <a href="/assets/media/project-studies/codex-saved-resets.png"><img src="/assets/media/project-studies/codex-saved-resets.png" width="1077" height="640" loading="lazy" decoding="async" alt="OMP usage in Paseo. Expiring soonest shows login 1. All Codex logins lists each address, login number, reset count, expiry and usage. Use is available for 1 and 2 only."></a>
  <figcaption>Open the full-size plugin screenshot. All four accounts are examples. This page has no connection to Paseo and cannot spend a reset.</figcaption>
</figure>

1. Open **Command Center → Use a Codex saved reset**, or **Settings → Plugins → OMP usage**. **Expiring soonest** flags the next known expiry. **All Codex logins** also includes logins with no resets or an unknown date.
2. Find the login by number, even if two have the same email. Choose **Use…** on #2. The [confirmation](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/client/saved-resets.tsx#L211-L248) asks **“Use a saved reset?”** and shows the usage windows and expiry. **Cancel** leaves the reset in place.
3. **Use reset** spends the earliest usable reset **on #2**. Its limits restart immediately. The January 10 reset on #1 stays where it was. A confirmed reset cannot be undone.

The [service checks again](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/server/saved-resets.mjs) before spending anything. If the reset or count changed, nothing is used. Refresh the list. Only one request runs at a time, and reopening the screen shows a pending request. **Done** and **Not used** are definite outcomes. **Result unknown** means to check usage before trying again.

## What the average measures

With two or more logins from one provider, **All N logins** gives me a combined card alongside the individual readings. Codex and Claude get separate cards. A weekly Fable limit stays separate from a general weekly limit. Several Antigravity models sharing one quota show it once.

In this [three-login test](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/tests/omp-usage.test.mjs#L105-L125), the weekly and five-hour windows both read 50%. Only one login reports the shorter window. Treating the two missing readings as zeros would turn that 50% into 16.7%.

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

For each window the [combining rule](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/server/quota-windows.mjs#L73-L135) takes the highest reading per login, then averages the reporting logins equally and rounds. A bigger plan gets no extra weight. The next refill is the earliest one reported for that window. It says nothing about when a saved reset expires.

The [standalone plugin](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/OVERVIEW.md) needs Paseo 0.20.1 or later. Usage can be cached, and connected apps can see login labels and email addresses. I use it on a trusted host.

## When an agent needs an answer

[Paseo Companion](https://github.com/mud-the-developer/paseo-companion/releases/tag/v0.1.1) is a separate native app for Windows 10 and 11. If an agent needs permission to run tests, the desktop character shows the project and command. With two requests waiting, I can move between them and choose **Allow** or **Deny** for just the one in view.

<figure class="project-exhibit">
  <div class="exhibit-pair">
    <a href="/assets/media/project-studies/companion-approval.png"><img src="/assets/media/project-studies/companion-approval.png" width="367" height="317" loading="lazy" decoding="async" alt="Request 1 of 2: the my-app project asks to run cargo test --workspace, with Deny and Allow choices above the desktop character."></a>
    <a href="/assets/media/project-studies/companion-dashboard.png"><img src="/assets/media/project-studies/companion-dashboard.png" width="540" height="680" loading="lazy" decoding="async" alt="The session dashboard puts a waiting approval above a failed deployment, a running task and recently completed sessions."></a>
  </div>
  <figcaption>Two separate Companion previews: one decision at the desktop and the queue across sessions. Open either image for the original detail.</figcaption>
</figure>

The [character states](https://github.com/mud-the-developer/paseo-companion/blob/31d7d145450a764efc3fd42612c17bc508a2a748/docs/preview.png) tell me when to look up. The [dashboard](https://github.com/mud-the-developer/paseo-companion/blob/31d7d145450a764efc3fd42612c17bc508a2a748/docs/preview-dashboard.png) puts approvals ahead of failures and running work. The app supports Korean and English, and I can replace the character art for each state.

## Who checks the work?

My [Oh My Pi and Paseo harness](https://github.com/mud-the-developer/omp-paseo-harness/tree/6783a670cf7363db6b7ce54fbfb3fb8687fa85f3) is the workstation setup behind the sessions. A lead scopes a change, a worker edits the assigned files, and a read-only reviewer checks the result. The reviewer is chosen from a different model family when available, based on what actually wrote the change.

By default the lead uses Oh My Pi’s own subagents. Six Paseo profiles are available for explicitly requested sessions. The harness bundles an older plugin with the same `omp-usage` name. For combined cards and manual Codex resets, use the **standalone plugin** above.
