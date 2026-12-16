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
tags: [project, oss, rust, windows, niri, linux, wayland, desktop, notifications, dock, launcher, modem, 5g, media, paseo, approvals, signal]
description: Rusty Island shows notifications, music and optional Paseo requests in a Windows desktop notch. The niri development branch can log 5G signal power and display the last minute.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/niri-desktop-suite-dark.png?v=3" width="1280" height="720"><img src="/assets/media/project-plates/niri-desktop-suite.png?v=3" width="1280" height="720" alt="Windows runs on the main branch. The niri implementation for Linux is on a separate development branch named linux-backend." decoding="async"></picture>
  <figcaption>One Rust renderer, two desktop integrations. Compare the <a href="https://github.com/mud-the-developer/rusty-island/blob/d13c8eb862b31bee06a5af682b6b844591585082/app/src/main.rs">Windows entry point</a> with the <a href="https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/app/src/main.rs#L47-L67">Linux branch</a> on December 12, 2026. The notch image is from the earlier film below.</figcaption>
</figure>
<div>

## Overview

During a 5G test, I want to see a drop in signal power without covering my terminal with a dashboard. On the Linux development branch, Rusty Island fits a minute of measurements in a notch at the top of the screen. An incoming notification takes its place.

The Windows build uses the same Rust renderer for notifications, music and the foreground app. In the film, hovering shows the latest **Build** message, “Build passed”. Opening the stack reveals the earlier “Build started” notification.

</div>
</div>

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

On niri, a Wayland desktop for Linux, the [development branch](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/README.md#linux-niri) replaces mako as the notification server. It handles banners, replacements and expiry. A card can invoke the sending app’s default action. A click in the transparent space beside it reaches the window underneath.

The bar and dock follow the workspaces on one display. In the [app drawer](https://github.com/mud-the-developer/rusty-island/commit/12fa49c49fb3d9a387b0b8414181bbbbdd59d745), I can pin an app before its first launch, then cycle through its windows from the dock. The [launcher](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/platform/src/linux/launcher.rs#L1-L9) can also copy a calculation or restore a clipboard entry with the local clipboard tools.

I use the [control center](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/platform/src/linux/control.rs#L1-L14) for brightness, sound, Wi-Fi, Bluetooth and power profiles. Its device listeners run only while it’s open.

## A signal trace between notifications

With the test device’s dashboard configured, I open `rusty-island launcher`, search `5g` and choose **Start UE Logs**. Here “UE” is the phone or modem under test. The [launcher commands](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/core/src/launcher/providers.rs#L74-L106) also let me **Open UE Dashboard** for the full record or **Stop UE Logs**. A failed request produces a notification.

The [trace](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/core/src/activity.rs#L63-L72) covers 60 seconds of logged reference signal power. A momentary burst of errors won’t trigger the [block-error alert](https://github.com/mud-the-developer/rusty-island/blob/5b6b58876da65efad7c7d3bb699e8c79707b3ca6/crates/core/src/activity.rs#L435-L453). The rate has to meet or exceed the threshold for five consecutive seconds, and the warning repeats at most once a minute.

The [local modem view](https://github.com/mud-the-developer/rusty-island/commit/7a7d5291a99791c131f83ece01c215b8b223a546) is separate. It reads registration and serving-cell information through ModemManager without starting a log or managing the connection.

## On Windows

Here the notch listens for new notifications with permission. Windows keeps them in its history by default. An [optional Paseo companion](https://github.com/mud-the-developer/rusty-island/blob/d13c8eb862b31bee06a5af682b6b844591585082/crates/platform/src/win/companion.rs#L452-L486) connects to a configured Paseo service. It can open the session dashboard, cycle through requests and send **Allow** or **Deny** for the selected request. The [standalone Companion](/posts/paseo-tools/#when-an-agent-needs-an-answer) runs without the rest of the notch.

The [music player](https://github.com/mud-the-developer/rusty-island/commit/6912e23ab1db24beca866640623bd84b99ea3943) shows cover art and the track title in the compact notch. Open it to see elapsed and remaining time, skip a track or pause. A track change can open the player briefly, but never over a notification banner.

The [earlier niri walkthrough](https://github.com/mud-the-developer/blog/blob/966d29a5629143b1f65e079cfe238b8e017b77a7/posts/projects/niri-desktop-suite.md#from-workspace-to-command) describes the [archived Wofi menu and Hermes handoff](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/legacy/README.md), not the new launcher.

## Links

- [Rusty Island source](https://github.com/mud-the-developer/rusty-island) · [film revision](https://github.com/mud-the-developer/rusty-island/tree/68d0af775ceb84496913998b46b0150714e05765). Both desktop builds are source projects, with [no packaged release](https://github.com/mud-the-developer/rusty-island/releases) as of December 12, 2026.
- [Separate WinRust patch for a menu bar and dock](https://github.com/mud-the-developer/rusty-island/blob/68d0af775ceb84496913998b46b0150714e05765/integrations/winrust/MAC-STYLE.md).
