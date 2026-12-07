---
title: Rusty Island — Desktop Notifications in a Notch
slug: niri-desktop-suite
date: 2026-09-08
period: 2026
role: Creator · Desktop Software
category: project
status: active
featured: false
themes: [systems]
stack: [Rust, Win32, tiny-skia]
repo: https://github.com/mud-the-developer/rusty-island
demo_url: /posts/niri-desktop-suite/#notification-stack-film
demo_label: Watch the notification stack
tags: [project, oss, rust, windows, niri, wayland, desktop, notifications]
description: Rusty Island folds notifications from the same app into a notch on Windows. Hover to see the latest message; expand the stack to read the rest. A native niri backend is planned.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/niri-desktop-suite-dark.png?v=2" width="1280" height="720"><img src="/assets/media/project-plates/niri-desktop-suite.png?v=2" width="1280" height="720" alt="The same Rust notch renderer has two desktop targets. The solid branch leads to Windows, implemented; the dashed branch leads to niri on Linux, planned." decoding="async"></picture>
  <figcaption>Rusty Island drew this notch. At <a href="https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/app/src/main.rs#L17-L44">revision <code>68d0af77</code></a>, Windows has a working desktop backend; niri on Linux is planned.</figcaption>
</figure>

## Overview

The notch at the top of the screen shows the foreground app. Hover over it to read notifications without leaving that app. Here, **Build** already has two messages: the stack shows the newer one, and a click reveals the earlier one beneath it.

<div id="workspace-handoff-film">
<figure class="v3-demo-figure" id="notification-stack-film">
  <noscript data-project-demo="rusty-island" data-cut="7">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/rusty-island-compact-dark.mp4?cut=7">
      <source media="(max-width: 600px)" src="/assets/media/rusty-island-compact.mp4?cut=7">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/rusty-island-dark.mp4?cut=7">
      <source src="/assets/media/rusty-island.mp4?cut=7">
    </video>
  </noscript>
  <figcaption>“Build passed” and “Build started” are sample notifications. The frames come from the <a href="https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/crates/core/src/island.rs#L124-L146">grouping logic</a> and <a href="https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/crates/draw/src/island.rs#L352-L374">native renderer</a> at revision <code>68d0af77</code>, using Noto Sans on Linux. The pointer illustrates the gesture; this is not a desktop recording.</figcaption>
</figure>
</div>

<div id="from-workspace-to-command"></div>

## What changed for niri

Rusty Island brings the old niri notch and control-center scripts into one Rust repository. The notch’s state transitions and spring animation live on; the Wofi menu and its Hermes handoff are [archived, not built](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/legacy/README.md). The [earlier walkthrough](https://github.com/mud-the-developer/blog/blob/966d29a5629143b1f65e079cfe238b8e017b77a7/posts/projects/niri-desktop-suite.md#from-workspace-to-command) describes those tools, not the current notch.

On Windows the notch reads the foreground window, media session, virtual desktops and notifications. Notification access needs permission in Windows Settings. The [roadmap](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/README.md#roadmap) lists a new command palette and a niri desktop backend as future work.

## Links

- [Rusty Island source](https://github.com/mud-the-developer/rusty-island) · [revision used for the film](https://github.com/mud-the-developer/rusty-island/tree/68d0af775ceb84496913998b46b0150714e05765).
- Also in the repository, but not shown here: the [opt-in Windows companion for Paseo agent sessions](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/crates/platform/src/win/companion.rs#L206-L225) and a [separate WinRust patch for a menu bar and dock](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/integrations/winrust/MAC-STYLE.md).
