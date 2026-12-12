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
description: Turn notes and a spreadsheet into an editable Korean report. Review each claim against the source, check the arithmetic and save a new HWPX in the original form.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/hwp-editor-public-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/hwp-editor-public.png?v=1" width="1280" height="720" alt="The HWPX body changed from North Gate to East Gate in one package member. Nine members were byte-identical, including the embedded preview, which still says North Gate." decoding="async"></picture>
  <figcaption>Compare the members of the <a href="/assets/media/hwp-agent/original.hwpx">original HWPX</a> and <a href="/assets/media/hwp-agent/revised.hwpx">revised HWPX</a>. The <a href="/assets/media/hwp-agent/checksums.json">offline command and whole-file hashes</a> identify the pair.</figcaption>
</figure>
<div>

## Overview

The report says **20% of the records were incomplete**. Before I sign off, I want to see the two counts behind that percentage. I also want the final table to open as editable cells in Hancom Office, in the form I was given.

I built HWP Editor to do both. The [December 3 source version](https://github.com/mud-the-developer/hwp-editor-public/tree/600c2776e4f0ecec489d9b07ee93eeadf0b84241) prepares a report and a map back to its sources. The Windows download predates this workflow. The two files in the opening illustration show an earlier, smaller edit.

</div>
</div>

## From a form to a review copy

In Oh My Pi (OMP) or Codex, I give the [report writer](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/.agents/skills/hwpx-edit/SKILL.md#author-a-report) a single-section HWP5 or HWPX form, my meeting notes, a spreadsheet exported as CSV, the purpose and a new filename. I ask to see the proposal first. The agent locates the writable parts of the form. I don’t have to find paragraph numbers.

1. **Check the claim.** In the [worked proposal](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/.agents/skills/hwpx-edit/references/report-proposal.md#worked-proposal), the reviewer gets the two column headers, the values and `4 ÷ 20 × 100 = 20%`. The [checker](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/docs/report-harness.md#L7-L13) can verify a quotation and the calculation. I still have to decide whether the conclusion follows.
2. **Check the rows.** Five records in a three-row form need two more rows. The writer copies the style and keeps the header and column widths. A missing value can stay blank instead of silently becoming zero.
3. **Check the copy.** The proposal shows changes and evidence, not rendered pages. After review the agent writes a separate `.hwpx` file. I reopen it alongside the source map and check page breaks, figures and captions in Hancom Office.

With only two records, the table can shrink by one designated blank row. If a merged cell or formula makes that unsafe, the writer leaves the table alone and explains why. A source PDF needs a text layer: the [report workflow](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/docs/user-guide.md) does not read scans as text.

The tool checks the original and proposed copy against their file hashes. A supported digital signature stays with the original. A visible seal on the copy does not mean someone approved it.

## Core Workflow & Guardrails

[HWP Studio](https://github.com/mud-the-developer/hwp-editor-public/blob/600c2776e4f0ecec489d9b07ee93eeadf0b84241/docs/desktop-app.md#L19-L27) opens in a local browser on Windows, Linux and macOS. Double-click a paragraph to draft a quotation with its page and paragraph number. Sending that request and applying the proposed edit are separate decisions.

Preview and direct editing need no model login. Direct replacement can update the working file. A chat request can share excerpts with a model provider, and the agent’s shell is not confined to that folder.

## Why the file preview still says North Gate

An OMP agent changes **North Gate** to **East Gate**. The older `hwpx_edit` command needs a unique match within one ordinary run of text. It cannot resize a table.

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
