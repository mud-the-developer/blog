---
title: HWP Editor — Agent-Driven HWPX Automation
slug: hwp-editor-public
date: 2026-11-25
period: 2026
role: Creator · Windows Document Automation
category: project
status: active
featured: false
themes: [systems, hybrid-llm]
stack: [Python, WPF (.NET 10), WebView2, @rhwp/core, HWPX, oh-my-pi]
repo: https://github.com/mud-the-developer/hwp-editor-public
demo_url: /posts/hwp-editor-public/#edit-the-form
demo_label: Watch the agent edit
tags: [project, oss, hwpx, windows, desktop, agent]
description: Ask an OMP agent to revise an existing HWPX form. Its document tool writes the working copy; the Windows preview follows the save and retains the original for comparison.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/hwp-editor-public-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/hwp-editor-public.png?v=1" width="1280" height="720" alt="The HWPX body changed from North Gate to East Gate in one package member. Nine members were byte-identical, including the embedded preview, which still says North Gate." decoding="async"></picture>
  <figcaption>Compare the members of the <a href="/assets/media/hwp-agent/original.hwpx">original HWPX</a> and <a href="/assets/media/hwp-agent/revised.hwpx">revised HWPX</a>. The <a href="/assets/media/hwp-agent/checksums.json">offline command and whole-file hashes</a> identify the pair.</figcaption>
</figure>

## Overview

In the Windows workspace, ask the **oh-my-pi (OMP)** agent to edit the open form. You can attach a paragraph and review the request before sending it. The film is an illustration, not a browser document editor.

<figure id="edit-the-form" class="v3-demo-figure">
  <noscript data-project-demo="hwp-form-comparison" data-cut="10">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/hwp-form-comparison-compact-dark.mp4?cut=10">
      <source media="(max-width: 600px)" src="/assets/media/hwp-form-comparison-compact.mp4?cut=10">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/hwp-form-comparison-dark.mp4?cut=10">
      <source src="/assets/media/hwp-form-comparison.mp4?cut=10">
    </video>
  </noscript>
  <figcaption>The film illustrates the request and compares the working copy with the original. The margin mark is not saved formatting.</figcaption>
</figure>

The offline example ran the same command as the [agent adapter](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/native/HWPReview.Native/Bridge/omp-hwpx-edit.mjs#L52-L68). Only `Contents/section0.xml` changed. The backup is separate. A file manager can still show `North Gate` from `Preview/PrvText.txt`; this edit is not redaction.

**Which build?** The film follows the [agent tool and its documented scope at `e7809d4`](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/docs/user-guide.md). The [older rc.5 Windows kit (`f83ffb9`)](https://github.com/mud-the-developer/hwp-editor-public/releases/tag/v1.0.0-rc.5-build.f83ffb94805d) includes the preview and OMP workspace, **not** this editing tool.

## Core Workflow & Guardrails

`hwpx_edit` replaces one unique phrase in an ordinary body-text run. It refuses ambiguous matches, split formatting, tables, objects and fields. Work on a copy: tool approval is not a [sandbox for the agent’s shell](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/docs/user-guide.md#L12-L16).

Reopen the file in Hancom Office after a save; an older open window can overwrite the edit. Longer text can reflow, even in the separate [prepared-manuscript workflow](https://github.com/mud-the-developer/hwp-editor-public/blob/f83ffb94805dd78ee80bc35ab1139baf3cea9c99/docs/template-review-draft.md). Check pagination there.

<details class="project-notes"><summary>Working folders and checkpoints</summary>

**Ctrl+O** opens a folder; the source build also offers **Ctrl+N** for a blank form. The app keeps the original and displayed snapshots. `hwpx_edit` [retains the pre-edit file](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/scripts/hwp_workspace.py#L828-L844); **Ctrl+B** compares checkpoints for that path.

Model use is opt-in via `/login` and `/model`. A paragraph reference goes to the clipboard if the terminal cannot accept it.

</details>

## Packaging & Isolated Runtime

<details class="project-notes"><summary>Start the source build or inspect the Windows kit</summary>

```powershell
# Launch development checkout (auto-creates .venv and builds WPF UI)
.\start-desktop.cmd
```

The rc.5 kit pins [Bun 1.4.4 and OMP 19.2.1](https://github.com/mud-the-developer/hwp-editor-public/blob/f83ffb94805dd78ee80bc35ab1139baf3cea9c99/scripts/hwp_setup_runtime.py#L24-L35) under `HWPReview\Dependencies` in Windows Local AppData. It leaves `.bun`, global PATH and existing sign-ins alone.

With compatible 32-bit Hancom Office present, setup verifies the official HTTPS security module archive and registers it for the current user only with explicit consent. It does not install Hancom Office or overwrite damaged registrations. Legacy binary `.hwp` tools run in a separate desktop window, with approval and verification steps and no schema-2 or arbitrary writes.

</details>

## Links

- [GitHub Repository (AGPL-3.0-only)](https://github.com/mud-the-developer/hwp-editor-public)
- [Pre-release Windows Kits & Source Archives](https://github.com/mud-the-developer/hwp-editor-public/releases)
