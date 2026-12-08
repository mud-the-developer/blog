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
demo_url: https://mud-the-developer.github.io/mudplot/
demo_label: Explore the plotting gallery
tags: [project, oss, visualization, python, rust]
description: LCH-based perceptually uniform, colourblind-aware scientific plotting library on Matplotlib with a declarative FigureSpec core and Rust/Askama local editor.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mudplot-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/mudplot.png?v=1" width="1280" height="720" alt="Magnified ink from the two prints. In plain gray the conventional and predictive bars have identical fills. With redundant encoding the conventional bar is striped and the predictive bar dotted." decoding="async"></picture>
  <figcaption>Ink samples from the <a href="/posts/mwc26-ai-ran-beamforming/#experimental-highlights">MWC’26 VIAVI downlink simulation with irregular device reports</a>. Each window magnifies a bar’s interior, not its length.</figcaption>
</figure>

## Overview

mudplot makes Matplotlib figures that survive black-and-white printing. The two prints below come from the same `FigureSpec`; only the fill encoding changes.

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

Reproduce the plain and hatched editions from the same data and axis. The kit rebuilds the figures, not the radio experiment.

<!-- mwc26-downloads -->

## LCH Perceptual Colour Engine
The palette report scores its least distinguishable colour pair using CIEDE2000 ($\Delta E_{00}$) across normal, protan and deutan vision:

$$
\Delta E_{\min}(P) = \min_{i \neq j} \min_{v \in \{\text{normal},\,\text{protan},\,\text{deutan}\}} \Delta E_{00}\!\left(c_i^{(v)}, c_j^{(v)}\right)
$$

At fixed lightness ($L^*$), colour alone cannot carry the distinction into grayscale. Grouped bar, box and violin fills can also encode series by hatch.

## Spec-Centric Architecture

A CLI or Rust editor action updates the serializable `FigureSpec` through `reduce(state, action)`. Matplotlib renders the result; the `.mplot.json` file retains the editable specification.

## Links

- [Documentation & Visual Quality Review](https://mud-the-developer.github.io/mudplot/)
- [GitHub Repository](https://github.com/mud-the-developer/mudplot)
