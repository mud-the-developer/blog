---
title: Matter Design — Colour, Light and Form
slug: matter-design
date: 2026-12-12
period: Dec. 2026 – Present
role: Creator · Visual Design Tools
category: project
status: active
featured: false
themes: [systems]
stack: [SVG, CSS, Python]
repo: https://github.com/mud-the-developer/matter-design
demo_url: /posts/matter-design/#compare-tints
demo_label: Compare nine finishes
tags: [project, design, glass-design, matter-design, matte, polished, glassy, tint, tinted, monochrome, colour, diagrams, slides, onlyoffice, skill]
lang: en
description: A design skill for diagrams, slides and interfaces. See where porcelain, champagne and ice blue belong on nine materials, then take the colour away.
publish: true
---

<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/matter-design-dark.png?v=4" width="1280" height="720"><img src="/assets/media/project-plates/matter-design.png?v=4" width="1280" height="720" alt="Three interlocking rings. Warm white covers the ceramic, champagne catches only the highlights on grey silver, and three blue lines bend at the icy blue edge of the glass." decoding="async"></picture>
  <figcaption>Three links under one light. Full size: <a href="/assets/media/project-plates/matter-design.png?v=4">light paper</a> · <a href="/assets/media/project-plates/matter-design-dark.png?v=4">dark paper</a>.</figcaption>
</figure>
<div>

## Overview

Follow the three blue lines. They disappear behind the porcelain and the silver. Through the glass you can still count all three, but they bend at the rim.

I drew this chain to show why I expanded Glass Design into [Matter Design](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/SKILL.md). Take the colour away and you can still tell the first two links apart. Light spreads softly across the porcelain. On the silver it cuts a sharp line.

</div>
</div>

## Where the tint goes

<figure class="project-action" data-project-action="matter-design" id="compare-tints">
  <figcaption>Nine finishes, the same light</figcaption>
  <div class="tint-guide">
    <p class="action-note"><b>Porcelain white</b> warms the whole matte body. The soft shade stays slightly cool.</p>
    <p class="action-note"><b class="champagne">Champagne silver</b> catches the light along a reflection or rim. The metal in shadow stays neutral.</p>
    <p class="action-note"><b class="ice">Ice blue</b> collects where the glass is thickest. The centre stays almost clear of colour.</p>
    <p class="action-note">The end points come from the <a href="https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/materials-tints.png">original sample sheet</a>. Intermediate settings blend the two prints.</p>
    <div data-tint-controls hidden>
      <label for="tint-strength">Tint strength</label>
      <output for="tint-strength">100%</output>
      <input id="tint-strength" type="range" min="0" max="1" step="0.01" value="1">
      <small>Monochrome</small><small>Tinted</small>
    </div>
  </div>
  <div class="tint-board">
    <div><strong>Matte</strong><span><i></i>Soft Clay</span><span><i></i>Matte Ceramic</span><span><i></i>Satin Metal</span></div>
    <div><strong>Polished</strong><span><i></i>Soft Polished Metal</span><span><i></i>Liquid Chrome</span><span><i></i>Glossy Enamel</span></div>
    <div><strong>Glassy</strong><span><i></i>Silver Glass</span><span><i></i>Frosted Glass</span><span><i></i>Liquid Glass</span></div>
  </div>
</figure>

The diagonal line is the giveaway, even in monochrome. Silver Glass hides it, Frosted Glass diffuses it and Liquid Glass bends it at the lip. The polished surfaces hide the line too, but the crisp edge of a reflection gives them away.

The [palette](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/references/palettes.md) puts porcelain `#F7F7F5` in the body, champagne `#EDE3CF` in the reflection and ice `#B6CEDF` at the edge. At strength **0**, the renderer substitutes greys of the same luminance. At **1**, it uses the full family colours. Neither setting changes a brand colour, a data series or a selected state.

## What changed beyond glass

The bright stripe on the silver link works just as well on the processor in this slide. Put that same reflection on a bar and it gets harder to see where the bar ends. So the chip gets **Soft Polished Metal** and the chart stays **Flat**.

<figure class="project-exhibit">
  <a href="/assets/media/project-studies/matter-slide.webp"><img src="/assets/media/project-studies/matter-slide.webp" width="1600" height="900" loading="lazy" decoding="async" alt="Only the processor has a metallic reflection. Flat bars show illustrative latency per frame: 42 milliseconds for a cloud round trip, 21 for the edge CPU and 8 for the edge NPU."></a>
  <figcaption>Example values, not a benchmark. <a href="https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/slide.svg">Open the editable slide</a></figcaption>
</figure>

I start with plain type, tables and connectors. A small icon stays planar. A control can take a shallow edge and shadow. In the [architecture study](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/architecture.svg), the processor catches the light and the connections stay plain. I use depth when the order of the parts matters, as it does where the links cross.

<div id="try-the-header"></div>

## A colour that means something

The blue **Projects** tab in this site’s menu means “you are here”. That blue belongs to the navigation, not to Glossy Enamel. The bar is frosted so a passing heading recedes behind it. The search and [theme controls](#site-theme) are opaque ceramic so the symbols always have a steady background.

The [header styles](https://github.com/mud-the-developer/blog/blob/96c2485e62e33bbed036c87fecad8a9662599aca/src/style.css#L91-L210) leave the type and icons flat. With reduced transparency, the bar becomes opaque. In high contrast, an underline also marks the current page.

For a chart with two series, I can pick blue and amber from the ten accent pairs. A solid line with circles and a dashed line with diamonds still identify the series on a black-and-white printout.

## Making an editable version

The [Python drawing tool](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/tools/matter_svg.py) writes editable vector paths and text. For a paper I use `--tint-strength 0`. In a browser the [stylesheet](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/assets/matter.css) applies a finish to a real control with `class="m m-matte-ceramic"`. Set `data-relief` for depth and `--m-tint-strength` on just that part of the page. Browser styles can suggest a glass rim but cannot bend the scene behind it.

<details class="project-notes"><summary>Background, contrast and print checks</summary>

The [background](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/references/backgrounds.md) can spread soft light across the canvas (**Diffuse Haze**), give a cover a direction (**Silk Gradient**) or stay uniformly neutral for print (**Clean Studio**). Its intensity is independent of the Soft, Balanced and Sharp contrast settings.

I check a reduced, greyscale export against the [legibility rules](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/references/validation.md): at least 7:1 contrast for primary type, 4.5:1 for secondary type and 3:1 for essential boundaries. These apply to the finished picture, including the light and shadow behind the ink.

</details>

The [ONLYOFFICE Slides plugin](https://github.com/mud-the-developer/onlyoffice-glass-design/releases/tag/v1.6.0) is a separate project. In version 1.6, moving a pane or a supported background updates the refraction even with the Materials panel closed. After reopening the presentation, apply the effect once to resume those updates.
