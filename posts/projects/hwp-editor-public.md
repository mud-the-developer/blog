---
title: HWP Editor — Reports in Existing HWP and HWPX Forms
slug: hwp-editor-public
date: 2026-11-25
period: 2026
role: Creator · Document Automation
category: project
status: active
featured: false
themes: [systems, hybrid-llm]
stack: [Python, Node.js, HWP5, HWPX, WebAssembly, oh-my-pi]
repo: https://github.com/mud-the-developer/hwp-editor-public
demo_url: /posts/hwp-editor-public/#edit-the-form
demo_label: Watch the earlier phrase edit
tags: [project, oss, hwp, hwpx, windows, linux, macos, desktop, agent, reports, tables]
description: Fill a Korean report form from meeting notes and a CSV file. The source tools write editable table rows to a new HWPX file and leave the original alone.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/hwp-editor-public-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/hwp-editor-public.png?v=1" width="1280" height="720" alt="The HWPX body changed from North Gate to East Gate in one package member. Nine members were byte-identical, including the embedded preview, which still says North Gate." decoding="async"></picture>
  <figcaption>Compare the members of the <a href="/assets/media/hwp-agent/original.hwpx">original HWPX</a> and <a href="/assets/media/hwp-agent/revised.hwpx">revised HWPX</a>. The <a href="/assets/media/hwp-agent/checksums.json">offline command and whole-file hashes</a> identify the pair.</figcaption>
</figure>

## Overview

The form has three blank rows. The meeting log has five entries. In the [December 3 source version](https://github.com/mud-the-developer/hwp-editor-public/tree/600c2776e4f0ecec489d9b07ee93eeadf0b84241), HWP Editor adds two rows in the same style. The header and column widths stay put, and the reviewer can still edit each cell in Hancom Office.

The earlier example below shows a smaller change: an **Oh My Pi (OMP)** agent replaces one phrase. Look at the preview inside the file as well as the text on the page.

<figure id="edit-the-form" class="v3-demo-figure">
  <noscript data-project-demo="hwp-form-comparison" data-cut="10">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/hwp-form-comparison-compact-dark.mp4?cut=10">
      <source media="(max-width: 600px)" src="/assets/media/hwp-form-comparison-compact.mp4?cut=10">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/hwp-form-comparison-dark.mp4?cut=10">
      <source src="/assets/media/hwp-form-comparison.mp4?cut=10">
    </video>
  </noscript>
  <figcaption>The earlier single-phrase tool at <a href="https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/docs/user-guide.md">revision <code>e7809d4</code></a>. The two files are real; the request and margin mark are illustrations.</figcaption>
</figure>

The offline example ran the same command as the [agent adapter](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/native/HWPReview.Native/Bridge/omp-hwpx-edit.mjs#L52-L68). Only `Contents/section0.xml` changed. The backup is separate. A file manager can still show `North Gate` from `Preview/PrvText.txt`; this edit is not redaction.

## From a form to a review copy

The [report workflow](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/docs/user-guide.md) starts with a binary HWP5 form or an HWPX package and the sources the author names. The agent links each claim or table record to a page, line or cell in those sources. It can also insert a figure with a caption.

With only two records, the same three-row example removes one unused row. Only the designated blank rows can shrink. If a merged cell or formula makes that unsafe, the tool leaves the table alone and explains why.

The author reviews the proposal before saving a new `.hwpx` file. The tool checks the original and the proposed copy against their file hashes. A supported digital signature stays with the original; the copy carries no approval, even if a seal is still visible. Check page breaks and figures in Hancom Office.

## Core Workflow & Guardrails

The single-phrase command and the report writer have different limits. `hwpx_edit` needs a unique match in one ordinary text run. For a table, use the report writer from the source checkout, not a search and replace.

[HWP Studio](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/docs/desktop-app.md) opens in a local browser on Windows, Linux and macOS. Preview and direct editing need no model login. Direct replacement can update the working file; the agent writes a separate copy. Sending a chat request can share excerpts with the model provider, and the agent’s shell is not confined to that folder.

<details class="project-notes"><summary>Checkpoints in the earlier Windows workspace</summary>

**Ctrl+O** opens a folder and **Ctrl+B** compares checkpoints. The [tool used for the film](https://github.com/mud-the-developer/hwp-editor-public/blob/e7809d46bce5214f144c8c70cd53df401c3f02f8/scripts/hwp_workspace.py#L828-L844) kept a backup before editing the working file.

Model use is opt-in via `/login` and `/model`. A paragraph reference goes to the clipboard if the terminal cannot accept it.

</details>

## Packaging & Isolated Runtime

The [Windows rc.5 kit](https://github.com/mud-the-developer/hwp-editor-public/releases/tag/v1.0.0-rc.5-build.f83ffb94805d) contains the older Windows preview and OMP terminal. It predates the editing tool in the film, HWP Studio and the report writer.

<details class="project-notes"><summary>Source launchers and the older Windows kit</summary>

After [preparing the source environment](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/docs/desktop-app.md), open Studio with `start-desktop.cmd` on Windows or `./start-desktop.command` on Linux and macOS. The report writer runs separately through the `hwpx-edit` skill.

The rc.5 kit pins [Bun 1.4.4 and OMP 19.2.1](https://github.com/mud-the-developer/hwp-editor-public/blob/f83ffb94805dd78ee80bc35ab1139baf3cea9c99/scripts/hwp_setup_runtime.py#L24-L35) under `HWPReview\Dependencies` in Windows Local AppData. It leaves `.bun`, global PATH and existing sign-ins alone.

With compatible 32-bit Hancom Office present, setup verifies the official HTTPS security module archive and registers it for the current user only with explicit consent. It does not install Hancom Office or overwrite damaged registrations. Legacy binary `.hwp` tools run in a separate desktop window, with approval and verification steps and no schema-2 or arbitrary writes.

</details>

## Links

- [GitHub Repository (AGPL-3.0-only)](https://github.com/mud-the-developer/hwp-editor-public)
- [Pre-release Windows Kits & Source Archives](https://github.com/mud-the-developer/hwp-editor-public/releases)
