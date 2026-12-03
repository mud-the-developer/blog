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
demo_url: https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/native/HWPReview.Native/Bridge/omp-hwpx-edit.mjs
demo_label: Inspect the OMP editing tool
tags: [project, oss, hwpx, windows, desktop, agent]
description: Ask an OMP agent to revise an existing HWPX form. Its document tool writes the working copy; the Windows preview follows the save and retains the original for comparison.
publish: true
---

## Overview

Give the embedded **oh-my-pi (OMP) agent** a change request in the context of an existing form. The Windows workspace puts the HWPX preview on the left and the agent terminal on the right. You can attach a paragraph reference, review the prompt and send it yourself. The agent’s **`hwpx_edit`** tool replaces one uniquely matching phrase in ordinary body text; it does not rebuild the document or ask you to retype it. The app watches the saved working file and retains its original and checkpoints.

<figure class="v3-demo-figure" id="edit-the-form">
  <noscript data-project-demo="hwp-editor-public" data-cut="9">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/hwp-editor-public-compact-dark.mp4?cut=9">
      <source media="(max-width: 600px)" src="/assets/media/hwp-editor-public-compact.mp4?cut=9">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/hwp-editor-public-dark.mp4?cut=9">
      <source src="/assets/media/hwp-editor-public.mp4?cut=9">
    </video>
  </noscript>
  <figcaption>One request, one tool call, one changed phrase. The two file hashes come from running the offline editing command on a synthetic form. The English panels illustrate the source build; they are not a recording of a model session or the Windows UI.</figcaption>
</figure>

**Inspect the files:** [Original HWPX](/assets/media/hwp-agent/original.hwpx) · [Revised HWPX](/assets/media/hwp-agent/revised.hwpx) · [Source revision, command and SHA-256 checksums](/assets/media/hwp-agent/checksums.json). The offline run uses the same command as the [OMP tool adapter](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/native/HWPReview.Native/Bridge/omp-hwpx-edit.mjs#L52-L68). Only `North Gate` → `East Gate` in `Contents/section0.xml` changed. The original backup and the nine other package entries match byte for byte.

The editor renders the new body, but the file’s embedded text preview (`Preview/PrvText.txt`) still says `North Gate`. A file manager can therefore show the old location. This edit preserves the surrounding document; it is not a redaction or a check of final pagination in Hancom Office.

**Which build?** The film follows the [agent tool and its documented scope at `e7809d4`](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/docs/user-guide.md). The [older rc.5 Windows kit (`f83ffb9`)](https://github.com/mud-the-developer/hwp-editor-public/releases/tag/v1.0.0-rc.5-build.f83ffb94805d) includes the preview and OMP workspace, **not** this editing tool.

## Core Workflow & Guardrails

- **Narrow write tool**: the agent supplies a file, find text and replacement. Writes follow OMP’s tool-approval mode. The tool refuses ambiguous matches, split formatting and text inside tables, objects or fields. The general OMP shell is [not a sandbox](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/docs/user-guide.md#L12-L16); work on a copy.
- **Keep the template**: the [advanced prepared-manuscript workflow](https://github.com/mud-the-developer/hwp-editor-public/blob/f83ffb94805dd78ee80bc35ab1139baf3cea9c99/docs/template-review-draft.md) preserves the structure outside the confirmed replacement range. Longer content can reflow: check pagination, line breaks and print layout in Hancom Office.
- **Preview the working copy**: open its folder with **Ctrl+O**. The source build also supports **Ctrl+N** to create a blank HWPX. After an agent edit, reopen the working file in Hancom Office. Saving from an older open window can overwrite the agent’s change.
- **Compare checkpoints**: the app retains the first original and snapshots of versions it displays. Before replacing a working file, `hwpx_edit` also [records the pre-edit contents](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/scripts/hwp_workspace.py#L828-L844). **Ctrl+B** compares the available checkpoints for that path. A separate output file has its own history.
- **AI is opt-in**: Sign in and choose a model with `/login` and `/model` inside OMP. If the terminal cannot accept the draft, HWP Editor copies the reference to the Windows clipboard instead.
- **No silent degradation**: unsupported tables, figures, control objects, or mixed runs are never stripped or flattened into plain text.

## Packaging & Isolated Runtime

```powershell
# Launch development checkout (auto-creates .venv and builds WPF UI)
.\start-desktop.cmd
```

- **Isolated runtime**: rc.5 pins [Bun 1.4.4 and OMP 19.2.1](https://github.com/mud-the-developer/hwp-editor-public/blob/f83ffb94805dd78ee80bc35ab1139baf3cea9c99/scripts/hwp_setup_runtime.py#L24-L35) in an app-owned folder under `HWPReview\Dependencies` in Windows Local AppData. Setup does not change the user's `.bun`, global PATH or existing sign-ins.
- **Consent-gated Hancom automation**: when a compatible 32-bit Hancom Office installation is present, the setup wizard verifies the official HTTPS security module archive and registers it for the current user only after explicit consent—never installing Hancom Office itself or overwriting damaged registrations.
- **Legacy `.hwp` tool isolation**: older binary `.hwp` files run in a separate desktop window with explicit approval and verification steps while blocking schema-2 or arbitrary write operations.

## Links

- [GitHub Repository (AGPL-3.0-only)](https://github.com/mud-the-developer/hwp-editor-public)
- [Pre-release Windows Kits & Source Archives](https://github.com/mud-the-developer/hwp-editor-public/releases)
