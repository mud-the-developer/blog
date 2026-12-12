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
description: Take an editable Python figure from a terminal preview to a print proof. Check its legend and citations, then send a coauthor the figures and a verifiable archive.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mudplot-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/mudplot.png?v=1" width="1280" height="720" alt="Magnified ink from the two prints. In plain gray the conventional and predictive bars have identical fills. With redundant encoding the conventional bar is striped and the predictive bar dotted." decoding="async"></picture>
  <figcaption>Ink samples from the <a href="/posts/mwc26-ai-ran-beamforming/#experimental-highlights">MWC’26 VIAVI downlink simulation with irregular device reports</a>. Each window magnifies a bar’s interior, not its length.</figcaption>
</figure>
<div>

## Overview

The two bars have different heights. But if I cover the labels on the grey print, I can’t tell which method either bar represents. On the second print I can: stripes mean conventional steering and dots mean prediction.

I built mudplot so I could fix a figure like this without rebuilding the analysis. The same editable figure travels from Python to a terminal preview, through a local editor and into a coauthor’s submission archive.

</div>
</div>

## Which series survives the printer?

The six default colours in [mudplot 3.0](https://github.com/mud-the-developer/mudplot/releases/tag/v3.0.0) have equal lightness. No one series looks important just because it’s darker. The cost shows up in greyscale: under the documented conversion all six become `#848484`.

<figure class="project-exhibit">
  <a href="/assets/media/project-studies/mudplot-colour.png"><img src="/assets/media/project-studies/mudplot-colour.png" width="1400" height="530" loading="lazy" decoding="async" alt="Equal lightness: six coloured trajectories use different markers and line styles. The matching bars repeat the series letters and add patterns."></a>
  <a href="/assets/media/project-studies/mudplot-print.png"><img src="/assets/media/project-studies/mudplot-print.png" width="1400" height="530" loading="lazy" decoding="async" alt="The same six series in mono-lightstep. Different greys, markers and hatches preserve the identity of each line and bar."></a>
  <figcaption>Version 3 palette examples. Follow B, the square markers, to the striped bar in both prints. These are example values, not radio measurements.</figcaption>
</figure>

The first image uses **equal-lightness**. In the second, **mono-lightstep** adds a lightness scale to the markers and patterns. The [other palettes](https://github.com/mud-the-developer/mudplot/tree/v3.0.0/docs/images/categorical-palettes) include **mono-tones**, which leaves out automatic cues, and **mono-pattern** for distinctions carried by pattern.

## From draft to proof

I open a saved figure in a [local editor](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/dashboard/README.md), change **Categorical palette**, then position a label with the keyboard or pointer. I can undo the move, save a copy and reopen it at publication size. The editors are separate from the Python distribution.

The next check catches something a clean print can hide. In the [preflight example](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/examples/preflight_sources.py), two legend entries both read “Model”. The file is valid, but one entry cites `stduyB`. With the bibliography supplied, **Run preflight** locates panel 1, layer 1, legend slot 1. Correcting it to `studyB` fixes the reference without touching an observation. A visual check that didn’t run is not a pass.

## Sending a figure to a coauthor

The [two-figure paper](https://github.com/mud-the-developer/mudplot/tree/v3.0.0/examples/paper_handoff) puts citations beside individual curves in a legend and another in the heatmap title. With [PGF output](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/docs/PUBLICATION.md), the paper can number those references. A static PDF can’t renumber itself when the bibliography changes.

`mudplot bundle build` renders the figures at their saved sizes and packs them with a manifest. A coauthor can run `mudplot bundle verify` without extracting the archive, rendering it or installing TeX. That checks the file list and hashes, not authorship.

The [two opt-ins](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/docs/OUTPUT_PROVENANCE.md) matter: `--include-specs` shares editable figures **with their inline data**. `--include-bib` sends the entire bibliography, including unused entries. A rendered chart can still reveal its values.

## Inspect the print

This earlier experiment keeps the data and scale fixed. Both prints use the [same grey fill](https://github.com/mud-the-developer/blog/blob/748b86384a8f80af2687c97e2fb1f4bf380fc603/static/media/mwc26-kit/v3/reproduce.py#L93-L116). Only the hatching changes. It’s a test of that one cue, not a conversion between the two version 3 palettes above.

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

## LCH Perceptual Colour Engine
The palette report scores its least distinguishable colour pair using CIEDE2000 ($\Delta E_{00}$) across normal, protan and deutan vision:

$$
\Delta E_{\min}(P) = \min_{i \neq j} \min_{v \in \{\text{normal},\,\text{protan},\,\text{deutan}\}} \Delta E_{00}\!\left(c_i^{(v)}, c_j^{(v)}\right)
$$

At fixed lightness ($L^*$), colour alone cannot carry the distinction into grayscale. Grouped bar, box and violin fills can also encode series by hatch.

## Spec-Centric Architecture

Matplotlib draws the figure. Its `.mplot.json` file holds the editable `FigureSpec`: the panels, layers, labels and data needed to draw it again. The [terminal viewer](https://github.com/mud-the-developer/mudplot/releases/tag/v2.3.0) can browse saved plots without modifying them. In a text terminal, matching symbols connect each scatter series to its legend without drawing lines between observations.

Version 3 still opens valid `FigureSpec` 0.1 files. The difference is what happens to a typo like `panels[0].layers[0].lable`: the [loader now reports the exact field](https://github.com/mud-the-developer/mudplot/blob/v3.0.0/docs/COMPATIBILITY.md) instead of silently dropping it. An editor keeps both the open figure and the rejected draft.

**After 3.0.0.** The [December 12 changes on the main branch](https://github.com/mud-the-developer/mudplot/pull/28) check how much of a dash pattern is actually visible in a small legend key. They also reject ambiguous scatter identifiers and distinguish scale factors from offsets in terminal previews. These changes are not in the 3.0.0 download.

## Links

- [Documentation & Visual Quality Review](https://mud-the-developer.github.io/mudplot/)
- [GitHub Repository](https://github.com/mud-the-developer/mudplot)
