---
title: mudplot — Perceptually Uniform Scientific Plotting
slug: mudplot
date: 2026-11-26
period: 2025 – Present
role: Creator · Python + Rust Editor
category: project
status: active
featured: false
themes: [systems]
stack: [Python, Matplotlib, Rust, Axum, Askama, LCH Color Engine]
repo: https://github.com/mud-the-developer/mudplot
demo_url: https://github.com/mud-the-developer/mudplot/tree/v3.0.0/examples/paper_handoff
demo_label: Inspect the two-figure paper
tags: [project, oss, visualization, python, rust, figurespec, publication, terminal, accessibility]
description: Check whether a figure survives grayscale printing, preview it in a terminal and send a coauthor a verifiable bundle of figures with mudplot 3.0.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mudplot-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/mudplot.png?v=1" width="1280" height="720" alt="Magnified ink from the two prints. In plain gray the conventional and predictive bars have identical fills. With redundant encoding the conventional bar is striped and the predictive bar dotted." decoding="async"></picture>
  <figcaption>Ink samples from the <a href="/posts/mwc26-ai-ran-beamforming/#experimental-highlights">MWC’26 VIAVI downlink simulation with irregular device reports</a>. Each window magnifies a bar’s interior, not its length.</figcaption>
</figure>

## Overview

In the plain print, the two bars have different lengths but the same gray ink. Crop out the labels and there’s no way to tell which method a bar represents. In the other print, stripes identify conventional steering and dots identify predictive steering. Both prints use the same data and scale.

## Inspect the print

<figure class="v3-demo-figure">
  <noscript data-project-demo="mudplot" data-cut="7">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/mudplot-compact-dark.mp4?cut=7">
      <source media="(max-width: 600px)" src="/assets/media/mudplot-compact.mp4?cut=7">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/mudplot-dark.mp4?cut=7">
      <source src="/assets/media/mudplot.mp4?cut=7">
    </video>
  </noscript>
  <figcaption>The bars keep the same lengths in both prints. The dark film changes screen tones; the downloadable PDFs keep their white paper.</figcaption>
</figure>

## Rebuild the print proofs

The [kit pins an earlier mudplot revision](https://github.com/mud-the-developer/mudplot/tree/fe34259ad697efec0976652db6d7fc051c1f3eed) so you can remake those two prints. Its version number refers to the kit, not the installed library. It reproduces the figures, not the radio experiment.

<!-- mwc26-downloads -->

## Sending a figure to a coauthor

In [mudplot 3.0.0](https://github.com/mud-the-developer/mudplot/releases/tag/v3.0.0), I can send the figures for a paper without also sending the underlying data files. The [two-figure example](https://github.com/mud-the-developer/mudplot/tree/v3.0.0/examples/paper_handoff) puts citations beside individual curves in a legend and another in the heatmap title.

`mudplot bundle build` renders the figures at their saved sizes and packs them with a manifest. The recipient runs `mudplot bundle verify` on the archive without extracting or rendering it. This checks the contents against the manifest, not who made it.

The [two opt-ins](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/docs/OUTPUT_PROVENANCE.md) matter: `--include-specs` shares editable figures **with their inline data**. `--include-bib` sends the entire bibliography, including unused entries. A rendered chart can still reveal its values.

## LCH Perceptual Colour Engine
The palette report scores its least distinguishable colour pair using CIEDE2000 ($\Delta E_{00}$) across normal, protan and deutan vision:

$$
\Delta E_{\min}(P) = \min_{i \neq j} \min_{v \in \{\text{normal},\,\text{protan},\,\text{deutan}\}} \Delta E_{00}\!\left(c_i^{(v)}, c_j^{(v)}\right)
$$

At fixed lightness ($L^*$), colour alone cannot carry the distinction into grayscale. Grouped bar, box and violin fills can also encode series by hatch.

## Spec-Centric Architecture

Matplotlib draws the figure. Its `.mplot.json` file holds the editable `FigureSpec`. The [terminal viewer](https://github.com/mud-the-developer/mudplot/releases/tag/v2.3.0) can browse saved plots without modifying them. In a text terminal, matching symbols connect each scatter series to its legend without drawing lines between observations.

Version 3 still opens valid `FigureSpec` 0.1 files. The difference is what happens to a typo like `panels[0].layers[0].lable`: the [loader now reports the exact field](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/docs/COMPATIBILITY.md) instead of silently dropping it. An editor keeps both the open figure and the rejected draft.

**After 3.0.0.** The [December 12 changes on the main branch](https://github.com/mud-the-developer/mudplot/pull/28) check how much of a dash pattern is actually visible in a small legend key. They also reject ambiguous scatter identifiers and distinguish scale factors from offsets in terminal previews. These changes are not in the 3.0.0 download.

## Links

- [Documentation & Visual Quality Review](https://mud-the-developer.github.io/mudplot/)
- [GitHub Repository](https://github.com/mud-the-developer/mudplot)
