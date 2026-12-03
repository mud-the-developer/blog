---
title: HWP Editor — Edit the Content, Keep the Form
slug: hwp-editor-public
date: 2026-11-25
period: 2026
role: Creator · Windows Desktop App & Document Workflow
category: project
status: active
featured: false
themes: [systems, hybrid-llm]
stack: [Python, WPF (.NET 10), WebView2, @rhwp/core, HWPX, oh-my-pi]
repo: https://github.com/mud-the-developer/hwp-editor-public
demo_url: https://github.com/mud-the-developer/hwp-editor-public/releases/tag/v1.0.0-rc.5-build.f83ffb94805d
demo_label: Windows x64 kit · rc.5
tags: [project, oss, hwpx, windows, desktop, agent]
description: Revise a working copy of an HWPX form without rebuilding its template. Compare the original with your edit in the interactive form study.
publish: true
---

## Overview

**HWP Editor** (AGPL-3.0-only) starts with the form you already have: revise the content in a working copy rather than rebuilding the document from plain text. The Windows workspace pairs a **live HWPX preview** with an embedded **oh-my-pi (OMP) terminal** and keeps the original for comparison. The unsigned rc.5 Windows x64 kit includes matching source and SHA-256 checksums. The release records installation and synthetic-document checks on one Windows PC; the separate [Windows recipient check](https://github.com/mud-the-developer/hwp-editor-public/actions/runs/46183024429/job/141096659154) failed with exit code 1 and no public cause.

<figure class="v3-demo-figure hwp-form-study" id="edit-the-form">
  <details data-hwp-form hidden>
    <summary>Edit the sample form</summary>
    <div data-hwp-player></div>
  </details>
  <div>
    <noscript data-project-demo="hwp-editor-public" data-cut="7">
      <video controls playsinline muted loop preload="metadata">
        <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/hwp-editor-public-compact-dark.mp4?cut=7">
        <source media="(max-width: 600px)" src="/assets/media/hwp-editor-public-compact.mp4?cut=7">
        <source media="(prefers-color-scheme: dark)" src="/assets/media/hwp-editor-public-dark.mp4?cut=7">
        <source src="/assets/media/hwp-editor-public.mp4?cut=7">
      </video>
    </noscript>
  </div>
  <figcaption>Field visit request · This illustration edits a sample, not an HWPX file. In the Windows app, Ctrl+B opens the original and its checkpoints for comparison.</figcaption>
</figure>

## Core Workflow & Guardrails

- **Keep the template**: the [advanced prepared-manuscript workflow](https://github.com/mud-the-developer/hwp-editor-public/blob/f83ffb94805dd78ee80bc35ab1139baf3cea9c99/docs/template-review-draft.md) preserves the structure outside the confirmed replacement range. Longer content can reflow: check pagination, line breaks and print layout in Hancom Office.
- **Split preview + terminal loop**: open a working directory (`Ctrl+O`), pick an `.hwpx` file or create a blank one (`Ctrl+N`), and edit from either Hancom Office or OMP—every save refreshes the preview automatically.
- **Originals and automatic checkpoints**: the untouched first copy is retained under `.hwpreview/originals/`, while incremental revisions are recorded under `.hwpreview/history/` and browsable/restorable from the `Ctrl+B` drawer before exporting a clean copy.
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
