---
title: Rusty Note — Native Rust Markdown Sticky Notes
slug: rusty-note
date: 2026-10-16
period: 2026
role: Creator · Native Windows Utility
category: project
status: active
featured: false
themes: [systems]
stack: [Rust, Win32, Cached Pretext Layout, Markdown]
repo: https://github.com/mud-the-developer/rusty-note
demo_url: https://github.com/mud-the-developer/rusty-note/releases/tag/v1.1.0
demo_label: Windows x64 kit · v1.1.0
tags: [project, oss, rust, desktop, markdown]
description: Native Windows editable Markdown sticky note in Rust with cached Pretext layout and event-driven rendering—no Electron, WebView, or JavaScript runtime.
publish: true
---

## Overview

The Windows edition of **Rusty Note** is a native **editable Markdown sticky note** for Windows 10/11 x64. The v1.1.0 portable release includes an unsigned executable and SHA-256 checksums. Extract the ZIP and run `rusty-note.exe`; no browser engine, WebView, or JavaScript runtime is required.

<figure class="v3-demo-figure">
  <noscript data-project-demo="rusty-note" data-cut="5">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/rusty-note-compact-dark.mp4?cut=5">
      <source media="(max-width: 600px)" src="/assets/media/rusty-note-compact.mp4?cut=5">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/rusty-note-dark.mp4?cut=5">
      <source src="/assets/media/rusty-note.mp4?cut=5">
    </video>
  </noscript>
  <figcaption>Edit a single task in a native Windows Markdown sticky note. The surrounding blocks stay formatted; the file on disk changes only when the edit is saved with Ctrl+S.</figcaption>
</figure>

The [v1.1.0 release notes](https://github.com/mud-the-developer/rusty-note/releases/tag/v1.1.0) link to the [earlier v1.0.1 validation](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/docs/v1-validation.md#installed-microsoft-korean-ime-dubeolsik-and-hanja). That run used the installed Microsoft Korean IME in both the in-place and full-source editors. It is not a new v1.1.0 test.

## Core Design
- **Edit where you read**: clicking paragraphs, ATX headings, or list/task items opens in-place editing while surrounding blocks remain rendered. Unedited bytes, structural prefixes, and line endings stay intact on save.
- **Cached Pretext-inspired layout**: font advances are measured and reused across window resizes so text reflow remains smooth under event-driven rendering.
- **Explicit save discipline**: task checkbox toggles and block edits feed a bounded undo/redo stack (`Ctrl+Z`/`Ctrl+Y`) and only commit on explicit `Ctrl+S`—external file updates reload clean drafts without silently clobbering dirty edits.
- **Owned local image viewer**: clicking an embedded local image opens a native zoom/pan window (`Home`/`Space` fit, `Esc` closes only the viewer).

## Quick Usage

```powershell
# Open an existing Markdown note directly
.\rusty-note.exe "C:\path\note.md"
```

- **Pin above windows**: press `P` to keep active notes visible during debugging or paper reading.
- **Theme switch**: press `T` to toggle between warm-paper and charcoal palettes.
- **Zoom & search**: `Ctrl++`/`Ctrl+-`/`Ctrl+0` scales document text between 80% and 160%; `Ctrl+F` runs bounded ASCII-case-insensitive search.

## Links

- [Portable Windows Releases & SHA256SUMS](https://github.com/mud-the-developer/rusty-note/releases/latest)
- [GitHub Repository](https://github.com/mud-the-developer/rusty-note)
