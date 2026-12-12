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
stack: [Rust, Win32, Wayland, niri, D-Bus, tiny-skia]
repo: https://github.com/mud-the-developer/rusty-island
demo_url: /posts/niri-desktop-suite/#notification-stack-film
demo_label: Watch the notification stack
tags: [project, oss, rust, windows, niri, linux, wayland, desktop, notifications, dock, launcher, modem, 5g, media]
description: Read notifications and control music from a Windows notch. The Linux development branch adds a notification server, app drawer and live cellular signal view for niri.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/niri-desktop-suite-dark.png?v=3" width="1280" height="720"><img src="/assets/media/project-plates/niri-desktop-suite.png?v=3" width="1280" height="720" alt="Windows runs on the main branch. The niri implementation for Linux is on a separate development branch named linux-backend." decoding="async"></picture>
  <figcaption>One Rust renderer, two desktop integrations. Compare the <a href="https://github.com/mud-the-developer/rusty-island/blob/d13c8eb862b31bee06a5af682b6b844591585082/app/src/main.rs">Windows entry point</a> with the <a href="https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/app/src/main.rs#L47-L67">Linux branch</a> on December 12, 2026. The notch image is from the earlier film below.</figcaption>
</figure>

## Overview

The notch at the top of the screen shows the foreground app. Hover over it to read notifications without leaving that app. Here, **Build** already has two messages: the stack shows the newer one, and a click reveals the earlier one beneath it.

On Windows, the notch listens for new notifications with permission and leaves them in Windows history by default. On niri, a Wayland desktop for Linux, the development build **is** the notification server.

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

The [December 12 `linux-backend` branch](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/README.md#linux-niri) replaces mako as the desktop notification service. It handles banners, replacements and expiry. Click a card to invoke the sending app’s default action. Click the transparent space beside the notch and the window underneath gets the click. This work is separate from the Windows `main` branch.

The top bar and dock follow the workspaces on one display. Open the [app drawer](https://github.com/mud-the-developer/rusty-island/commit/12fa49c49fb3d9a387b0b8414181bbbbdd59d745) to pin an app before its first launch. Click a running app again to cycle through its windows. The [control center](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/core/src/control.rs#L1-L13) handles volume, brightness and Do Not Disturb, while the [launcher](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/core/src/launcher/providers.rs) searches apps and commands.

## A signal trace between notifications

While a 5G test device logs measurements, the notch can show a [live trace of received reference signal power](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/core/src/activity.rs#L1-L41). A notification takes priority over the trace. A separate [ModemManager view](https://github.com/mud-the-developer/rusty-island/commit/7a7d5291a99791c131f83ece01c215b8b223a546) reads registration and serving-cell information from a local modem without managing its connection.

## On Windows

The [music player](https://github.com/mud-the-developer/rusty-island/commit/6912e23ab1db24beca866640623bd84b99ea3943) shows cover art and the track title in the compact notch. Open it to see elapsed and remaining time, skip a track or pause. A track change can open the player briefly, but never over a notification banner.

The [earlier niri walkthrough](https://github.com/mud-the-developer/blog/blob/966d29a5629143b1f65e079cfe238b8e017b77a7/posts/projects/niri-desktop-suite.md#from-workspace-to-command) describes the [archived Wofi menu and Hermes handoff](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/legacy/README.md), not the new launcher.

## Links

- [Rusty Island source](https://github.com/mud-the-developer/rusty-island) · [revision used for the film](https://github.com/mud-the-developer/rusty-island/tree/68d0af775ceb84496913998b46b0150714e05765).
- Also in the repository, but not shown here: the [opt-in Windows companion for Paseo agent sessions](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/crates/platform/src/win/companion.rs#L206-L225) and a [separate WinRust patch for a menu bar and dock](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/integrations/winrust/MAC-STYLE.md).
