---
title: Rusty Note — Native Rust Markdown Sticky Notes
slug: rusty-note
date: 2026-10-16
period: 2026
role: Creator · Native Desktop Utility
category: project
status: active
featured: false
themes: [systems]
stack: [Rust, Win32, AppKit, TextKit, Markdown]
repo: https://github.com/mud-the-developer/rusty-note
demo_url: /posts/rusty-note/#downloads
demo_label: Get v1.2.1 for Windows or Mac
tags: [project, oss, rust, desktop, markdown, windows, macos, korean, quick open, recovery]
lang: en
description: Pin a Markdown note, find it by Korean initials and edit one block at a time. On Windows and Mac, a recovery draft can become a new file if the original goes missing.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/rusty-note-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/rusty-note.png?v=1" width="1280" height="720" alt="Only the task text changes from Check the cable before the next run to Verify the cable at bench-02. The Markdown task marker, surrounding bytes and CRLF line endings stay unchanged." decoding="async"></picture>
  <figcaption>One task edit, shown against the <a href="/assets/media/rusty-note-example/saved.md">saved v1.1.0 Rust core reference</a>.</figcaption>
</figure>

## Overview

Type `ㅎㅇㄹ` in Quick Open and Rusty Note finds `회의록.md` (meeting minutes), even inside a collapsed folder. When two files have that name, the folder path tells them apart. Use **Ctrl+P** on Windows or **Command+P** on a Mac.

The [Windows 1.2 update](https://github.com/mud-the-developer/rusty-note/releases/tag/v1.2.0) and [Mac 1.2.1 release](https://github.com/mud-the-developer/rusty-note/releases/tag/macos-v1.2.1) also handle a missing original. Keep editing the verified recovery draft, then export it as a new Markdown file. Export won’t overwrite another file or detach the draft. On Mac, **Command+Return** previews the block without saving, and a save leaves out Korean characters still being composed.

## Quick usage

The browser exercise below reproduces one task edit from **v1.1.0**. Quick Open and draft recovery belong to the native apps.

<figure class="project-action" data-project-action="rusty-note">
  <figcaption>Edit one Markdown task</figcaption>
  <p class="action-note">This JavaScript example edits one plain-text task and downloads a copy. It does not run the native Rust editor or overwrite your files.</p>
  <div class="action-panel">
    <h3>Field notes</h3>
    <p>Keep the <strong>original measurements</strong> in the log.</p>
    <div class="action-controls">
      <span aria-hidden="true">☐</span>
      <span data-rusty-reading>Check the cable before the next run</span>
      <span hidden data-rusty-open><button type="button" data-rusty-edit>Check the cable before the next run</button></span>
      <span hidden data-rusty-editor><input type="text" size="22" maxlength="8192" enterkeyhint="done" aria-label="Task text" aria-describedby="task-status" data-rusty-block></span>
    </div>
    <p>Log the result under <code>bench-01</code>.</p>
    <div data-rusty-actions hidden>
      <p class="action-note">Select the task text to edit it. Enter commits one line without surrounding whitespace; Escape cancels. Formatting characters are literal.</p>
      <div class="action-controls"><button type="button" data-rusty-save disabled>Save Markdown copy</button></div>
      <p class="action-note" role="status" id="task-status" data-rusty-status>No edits yet.</p>
    </div>
    <details>
      <summary>Markdown source</summary>
      <pre class="action-output"><code data-rusty-source>### Field notes ###&#13;&#10;&#13;&#10;Keep the **original measurements** in the log.&#13;&#10;&#13;&#10;- [ ] Check the cable before the next run&#13;&#10;&#13;&#10;Log the result under `bench-01`.&#13;&#10;</code></pre>
    </details>
  </div>
</figure>

## Core design

Try `Verify the cable at bench-02`, then **Save Markdown copy**. The download matches the [reference Markdown file](/assets/media/rusty-note-example/saved.md) byte for byte, including CRLF line endings. The v1.1.0 Rust core [edited the task](https://github.com/mud-the-developer/rusty-note/blob/386c3b246e0f90ce6cfe135abc633df38f74ffd0/src/inline_session.rs#L461-L520) and [saved that reference](https://github.com/mud-the-developer/rusty-note/blob/386c3b246e0f90ce6cfe135abc633df38f74ffd0/src/inline_session.rs#L656-L671). The browser example has no draft recovery and does not test a released executable.

The [native save](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/src/edit.rs#L49-L85) checks disk bytes, writes a `.md.bak`, then checks again. A conflict keeps the draft instead of replacing the original. This does not protect against programs that ignore the save lock.

<details class="project-notes"><summary>Native editing on Windows and macOS</summary>

[Windows RichEdit](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/docs/architecture.md#editing-and-source-integrity) and [macOS TextKit](https://github.com/mud-the-developer/rusty-note/blob/macos-v1.1.0/src/macos.rs#L287-L351) edit the active block. The Windows [serializer](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/src/inline_projection.rs#L159-L235) can normalize Markdown inside that block, not the rest of the note. Draft checkpoints are not saves; use **Ctrl+S** or **Command+S** to write committed input.

</details>

### Release evidence

The [macOS v1.1.0 validation](https://github.com/mud-the-developer/rusty-note/blob/macos-v1.1.0/docs/macos-validation.md#local-apple-silicon-check) checked a BOM/CRLF fixture, its backup and a blocked save after an external edit. The [Windows Korean IME check](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/docs/v1-validation.md#installed-microsoft-korean-ime-dubeolsik-and-hanja) used a local executable (SHA-256 starts `9db4dc96`), not the published v1.1.0 executable.

<div id="links">

## Downloads

- [Windows 10/11 x64 · v1.2.1](https://github.com/mud-the-developer/rusty-note/releases/tag/v1.2.1) — portable ZIP and checksum. The executable is unsigned. This patch restores the original pixel-art app and tray icons.
- [macOS 12 or later · v1.2.1](https://github.com/mud-the-developer/rusty-note/releases/tag/macos-v1.2.1) — Apple Silicon disk image, checksum and portable ZIP. Ad hoc signed, not notarized.
- [GitHub Repository](https://github.com/mud-the-developer/rusty-note)

For the version used in the exercise above, see the archived v1.1.0 releases for [Windows](https://github.com/mud-the-developer/rusty-note/releases/tag/v1.1.0) and [macOS](https://github.com/mud-the-developer/rusty-note/releases/tag/macos-v1.1.0).

</div>
