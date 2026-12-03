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
description: Paired Wayland companion tools for the Niri compositor: a Rust Dynamic Island-style layer-shell notch daemon (niri-notch-rs) integrated with a Wofi + Hermes Agent keyboard control center.
publish: true
---

## Overview

A two-part desktop companion stack built for the [Niri](https://github.com/YaLTeR/niri) scrollable-tiling Wayland compositor: **`niri-notch-rs`**, a native Rust top-center companion notch running on GTK3 + `gtk-layer-shell`, paired with **`niri-hermes-control-center`**, a hackable Wofi + Bash command palette integrating local window management with Hermes Agent and Codex workflows.

<figure class="v3-demo-figure">
  <noscript data-project-demo="niri-desktop-suite" data-cut="4">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/niri-desktop-suite-compact-dark.mp4?cut=4">
      <source media="(max-width: 600px)" src="/assets/media/niri-desktop-suite-compact.mp4?cut=4">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/niri-desktop-suite-dark.mp4?cut=4">
      <source src="/assets/media/niri-desktop-suite.mp4?cut=4">
    </video>
  </noscript>
  <figcaption>Illustrated desktop: scroll over the notch to switch workspaces, open the separately installed Wofi command palette with Alt+Space, then use Mod+I to identify the focused window.</figcaption>
</figure>

The [public notch smoke-test screenshots](https://github.com/mud-the-developer/niri-notch-rs/tree/c85397bc24d8ab9cc93b32e9e24f8f5589bcb73b/video/public/assets) show the real compact, expanded and notification states. They do not show the workspace switch in this illustration.

## 1. `niri-notch-rs` — Layer-Shell Companion Daemon

`niri-notch-rs` runs out-of-process as a standalone GTK3 + `gtk-layer-shell` overlay surface rather than an in-process compositor plugin, keeping Waybar as left/right companion rails and owning the center Dynamic Island surface.

- **Pure reducer internals**: `src/core.rs` handles all state transitions (`reduce(AppState, AppEvent) -> (AppState, Vec<Effect>)`) with zero I/O; `src/install.rs` performs idempotent managed-block edits on `~/.config/niri/config.kdl` with timestamped backups; `src/main.rs` owns GTK rendering and process effects.
- **Live desktop awareness**: tracks Niri workspaces and focused-window titles, intercepts `mako` notifications (auto-expanding with a chip and dismissing duplicate cards), and falls back to `playerctl` media status.
- **Pointer controls**: Hover to expand the notch, left-click to clear notifications or toggle media, and scroll to switch workspaces.

```bash
niri-notch-rs doctor --json
niri-notch-rs install --user --dry-run
niri-notch-rs install --user
```

## 2. `niri-hermes-control-center` — Wofi + Hermes Agent Palette

Built as transparent, dependency-light Bash scripts styled with an emerald/cyan glass Wofi theme under `~/.config/niri-control-center/`.

Install the control center separately and add its [suggested keybinding](https://github.com/mud-the-developer/niri-hermes-control-center#keybinds) to open it with `Alt+Space`. Right-clicking the notch is optional and depends on whether the notch build can find the installed launcher. If it cannot, use the keybinding.

- **Structured command vocabulary (`ALT+SPACE`)**: exposes `Niri ·`, `Wayland ·`, `AI ·`, `System ·`, and `App ·` actions with `auto`/`ko`/`en` localization and Spotlight-style fallback (`wofi --show drun --search <text>`).
- **Hermes & Codex integration**: launches interactive `hermes --tui chat` in a real PTY terminal, runs one-shot `hermes chat -q` prompts from Wofi, forwards focused Niri window context to Hermes, and triggers `codex exec` tasks with completion notifications.
- **Everyday Wayland ergonomics**: floating scratch terminal (`MOD+SHIFT+ENTER`), focused-window HUD (`MOD+I`), confirmation-gated power/session menu (`MOD+ALT+P`), and `awww` wallpaper fade transitions (`MOD+CTRL+W`).

## Links

- [niri-notch-rs — GitHub Repository (Rust)](https://github.com/mud-the-developer/niri-notch-rs)
- [niri-hermes-control-center — GitHub Repository (Shell / Wofi)](https://github.com/mud-the-developer/niri-hermes-control-center)
