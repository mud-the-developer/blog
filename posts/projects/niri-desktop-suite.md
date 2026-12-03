---
title: Niri Wayland Companion Suite — Notch Daemon & Hermes Control Center
slug: niri-desktop-suite
date: 2026-09-08
period: 2026
role: Creator · Rust Wayland Daemon & Keyboard Control Center
category: project
status: active
featured: false
themes: [systems, hybrid-llm]
stack: [Rust, GTK3, gtk-layer-shell, Niri, Wayland, Wofi, Bash, Hermes Agent]
repo: https://github.com/mud-the-developer/niri-notch-rs
demo_url: https://github.com/mud-the-developer/niri-hermes-control-center
demo_label: Explore the control center
tags: [project, oss, rust, wayland, niri, desktop, agent]
description: Two separate Niri companions: a Rust layer-shell notch for workspace context and a Wofi command palette that can explicitly hand focused-window state to Hermes.
publish: true
---

## Overview

**`niri-notch-rs`** shows workspace and window context on the [Niri](https://github.com/YaLTeR/niri) desktop. **`niri-hermes-control-center`** is a separate Wofi and Bash command palette. They both read or act on the Niri session, but the notch does not send window data to Hermes.

<figure class="v3-demo-figure">
  <noscript data-project-demo="niri-desktop-suite" data-cut="5">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/niri-desktop-suite-compact-dark.mp4?cut=5">
      <source media="(max-width: 600px)" src="/assets/media/niri-desktop-suite-compact.mp4?cut=5">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/niri-desktop-suite-dark.mp4?cut=5">
      <source src="/assets/media/niri-desktop-suite.mp4?cut=5">
    </video>
  </noscript>
  <figcaption>Illustrated handoff: use the notch to reach the target workspace, then choose AI · Hermes Agent → Niri+AI · Explain focused window state in the separately installed Wofi palette. The film ends at the command handoff; no Hermes run or reply is shown.</figcaption>
</figure>

## From workspace to command

1. **Find the window.** The [notch daemon at `c85397bc`](https://github.com/mud-the-developer/niri-notch-rs/blob/c85397bc24d8ab9cc93b32e9e24f8f5589bcb73b/README.md#features) owns a standalone GTK3 layer-shell surface, not a compositor plugin. It shows the current workspace and focused-window title. [Scrolling over it](https://github.com/mud-the-developer/niri-notch-rs/blob/c85397bc24d8ab9cc93b32e9e24f8f5589bcb73b/src/core.rs#L164-L172) asks Niri to switch workspaces.
2. **Choose what to send.** With the control center installed, its [suggested Alt+Space binding](https://github.com/mud-the-developer/niri-hermes-control-center/blob/4abc620f21f6ec684b5eede12a71976a1fa3781b/config/keybinds.kdl#L1-L6) opens Wofi. [AI · Hermes Agent](https://github.com/mud-the-developer/niri-hermes-control-center/blob/4abc620f21f6ec684b5eede12a71976a1fa3781b/scripts/niri-control-center#L209-L215) opens a submenu. Choosing **Niri+AI · Explain focused window state** makes the script read `niri msg focused-window` and [pass the result to Hermes](https://github.com/mud-the-developer/niri-hermes-control-center/blob/4abc620f21f6ec684b5eede12a71976a1fa3781b/scripts/niri-hermes-menu#L226-L239). It sends window metadata, not a screenshot or file contents.

Opening the palette is not a Hermes request. The focused-window action needs Hermes and a supported terminal; the browser film calls neither. The daemon's optional right-click integration depends on the launcher path in that build, so the film uses the palette's own keybinding.

The [notch smoke-test screenshots](https://github.com/mud-the-developer/niri-notch-rs/tree/c85397bc24d8ab9cc93b32e9e24f8f5589bcb73b/video/public/assets) show real compact, expanded and notification states. The workspace, example window and handoff in the film are illustrations of the pinned code, not captured desktop activity.

## Links

- [niri-notch-rs — GitHub Repository (Rust)](https://github.com/mud-the-developer/niri-notch-rs)
- [niri-hermes-control-center · README at `4abc620f`](https://github.com/mud-the-developer/niri-hermes-control-center/blob/4abc620f21f6ec684b5eede12a71976a1fa3781b/README.md)
