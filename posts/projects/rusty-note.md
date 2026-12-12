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
description: Pin a checklist beside your work, find a note by Korean initials and edit the rendered Markdown. Changes stay in a draft until you save on Windows or Mac.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/rusty-note-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/rusty-note.png?v=1" width="1280" height="720" alt="Only the task text changes from Check the cable before the next run to Verify the cable at bench-02. The Markdown task marker, surrounding bytes and CRLF line endings stay unchanged." decoding="async"></picture>
  <figcaption>One task edit, shown against the <a href="/assets/media/rusty-note-example/saved.md">saved v1.1.0 Rust core reference</a>.</figcaption>
</figure>
<div>

## Overview

I wanted my checklist to stay above the terminal without keeping a whole editor open. Rusty Note is a small native window on Windows and macOS. I can pin it, hide the sidebar and tick a box without switching to Markdown source.

The checkbox and the sentence I just corrected share a draft. I can undo either change, preview the result and decide when to write the file. The rest of the note keeps its original spelling, even the spaces and line endings.

</div>
</div>

## Quick usage

Choosing a notes folder doesn’t replace the open note. In [Quick Open](https://github.com/mud-the-developer/rusty-note/blob/v1.2.1/README.md#L125-L154), **Ctrl+P** on Windows or **Command+P** on a Mac, type `ㅎㅇㄹ` to find `회의록.md` (meeting minutes). The path distinguishes two files with the same name, even in collapsed folders. To search the text inside a note, use **Find** instead.

I can [edit bold and italic text in place](https://github.com/mud-the-developer/rusty-note/blob/v1.2.1/README.md#L156-L189) and use **Alt/Option + arrow** to move past a code block to the next editable paragraph. Complex formatting may need source mode. On Mac, **Command+Return** previews the block without saving.

The browser example isolates one part of that workflow: editing a task in place. It uses a saved **v1.1.0** file as a reference. Quick Open, formatting and recovery are in the native apps.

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

In the [native save path](https://github.com/mud-the-developer/rusty-note/blob/v1.1.0/src/edit.rs#L49-L85), the editor checks the file, writes a `.md.bak` backup and checks again. If another editor changed the file, the draft stays open. This does not protect against a program that ignores the save lock.

## When the original goes missing

In 1.2.1 on either platform, a verified recovery draft can become a new Markdown file. Export refuses to overwrite another file and keeps the draft attached. [Windows checkpoints](https://github.com/mud-the-developer/rusty-note/blob/v1.2.1/README.md#your-source-stays-yours) are local plaintext. Detaching a draft doesn’t erase those files.

Korean input has a second boundary: a syllable may still be forming. In the [Mac 1.2.1 check](https://github.com/mud-the-developer/rusty-note/blob/macos-v1.2.1/docs/macos-validation.md#local-121-apple-silicon-check), committing `새` inside bold text kept the emphasis. Cancelling the composition created no draft. The check exercised the system text framework, not a physical Korean keyboard.

## What each platform draws

[Windows](https://github.com/mud-the-developer/rusty-note/blob/v1.2.1/docs/mermaid-validation.md#native-mermaid-validation) draws small Mermaid flowcharts and lets me zoom and pan local pictures. Unsupported diagrams remain searchable code. The [Mac app](https://github.com/mud-the-developer/rusty-note/blob/macos-v1.2.1/README.md#macos-121-controls) shows raster images inline, Mermaid as code and tables as text.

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
