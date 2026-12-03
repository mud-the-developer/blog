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
demo_url: https://github.com/mud-the-developer/rusty-note/releases/tag/v1.1.0
demo_label: Windows x64 kit · v1.1.0
tags: [project, oss, rust, desktop, markdown]
description: Native Markdown sticky notes for Windows and macOS. Edit one block in place, keep the surrounding source intact, and explicitly save with conflict checks and a backup.
publish: true
---

## Overview

**Rusty Note** is a native Markdown sticky note for Windows and Apple Silicon Macs. The example below uses v1.1.0 as its reference, not the latest release. [Windows v1.2.1](https://github.com/mud-the-developer/rusty-note/releases/tag/v1.2.1) and [macOS v1.2.1](https://github.com/mud-the-developer/rusty-note/releases/tag/macos-v1.2.1) are available separately.

## Quick usage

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

The browser example replaces only the task text in the sample. The heading markers, bold text, task marker, code span and CRLF line endings outside that range are copied as-is to the downloaded `.md`. Nothing is saved until you choose **Save Markdown copy**, and there is no draft recovery on this page.

For a direct comparison, enter `Verify the cable at bench-02` and save. The [reference Markdown file](/assets/media/rusty-note-example/saved.md) is the output of the [v1.1.0 Rust editing core](https://github.com/mud-the-developer/rusty-note/blob/386c3b246e0f90ce6cfe135abc633df38f74ffd0/src/inline_session.rs#L656-L671) on that same input. This one edit matches byte for byte; the example does not reproduce arbitrary rich-text editing.

In the native app, Windows uses a [RichEdit overlay](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/docs/architecture.md#editing-and-source-integrity); macOS uses [AppKit and TextKit](https://github.com/mud-the-developer/rusty-note/blob/macos-v1.1.0/src/macos.rs#L287-L351). The Windows editor can rewrite Markdown spelling **inside** the edited block; its [Rust serializer](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/src/inline_projection.rs#L159-L235) does not reserialize the rest of the note. Draft checkpoints do not update the original. **Ctrl+S** on Windows or **Command+S** on macOS saves committed input.

The shared [save implementation](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/src/edit.rs#L49-L85) compares disk bytes against the last opened or saved version, writes a `.md.bak` backup and checks the original again before replacing it. A detected conflict blocks the save and leaves the draft available. That is not a transaction against programs that ignore the app’s save lock.

### Release evidence

The [macOS v1.1.0 validation](https://github.com/mud-the-developer/rusty-note/blob/macos-v1.1.0/docs/macos-validation.md#local-apple-silicon-check) checked a BOM/CRLF fixture, its backup and a blocked save after an external edit. The [Windows Korean IME check](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/docs/v1-validation.md#installed-microsoft-korean-ime-dubeolsik-and-hanja) used a local executable (SHA-256 starts `9db4dc96`), not the published v1.1.0 executable.

## Links

- [Windows v1.1.0 portable ZIP and checksum](https://github.com/mud-the-developer/rusty-note/releases/tag/v1.1.0) — unsigned.
- [macOS v1.1.0 Apple Silicon DMG and checksum](https://github.com/mud-the-developer/rusty-note/releases/tag/macos-v1.1.0) — ad hoc signed, not notarized.
- [GitHub Repository](https://github.com/mud-the-developer/rusty-note)
