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
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/matter-design-dark.png?v=3" width="1280" height="720"><img src="/assets/media/project-plates/matter-design.png?v=3" width="1280" height="720" alt="The same camera has a warm white ceramic body, a silver body with a champagne reflection, or a glass body with blue edges." decoding="async"></picture>
  <figcaption>Three housings from my <a href="https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/objects.svg">object study</a>. The camera keeps the same shape and lens as the finish changes.</figcaption>
</figure>
<div>

## Overview

What makes a camera look metallic? In the middle drawing, most of the silver is grey. The warmth comes from the light reflected across the top. Paint the whole case champagne and it starts to look like gold.

I expanded Glass Design into [Matter Design](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/SKILL.md) to make choices like this repeatable across an interface, a research diagram and a slide. The skill starts with what the object does. Sometimes the right finish is no finish at all.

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

In the camera diagram below, the question is no longer what the case looks like. It’s **where the light goes**. The aperture stops the outer rays. The lens bends the remaining rays toward the sensor. A filter softens fine detail on the way. The arrow after the sensor carries frames, not light.

<figure class="project-exhibit">
  <a href="https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/optics.svg"><img src="/assets/media/project-studies/matter-optics.webp" width="1460" height="560" loading="lazy" decoding="async" alt="Five rays enter the aperture. The outer two stop, three pass through the lens and filter, and the sensor sends frames to the image processor."></a>
  <figcaption>Open the editable optics drawing. The timing is illustrative. Labels sit below the glass so a reflection can’t obscure a value.</figcaption>
</figure>

I start with **Flat**: plain connectors, type, tables and charts. A small icon stays planar. A control can take a shallow edge and shadow. I reserve a spatial view for a drawing where depth explains the order of the parts. In the [architecture study](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/architecture.svg), the processor catches the light and the connections stay plain.

<div id="try-the-header"></div>

## A colour that means something

The blue **Projects** tab in this site’s menu means “you are here”. That blue belongs to the navigation, not to Glossy Enamel. The bar is frosted so a passing heading recedes behind it. The search and [theme controls](#site-theme) are opaque ceramic so the symbols always have a steady background.

The [header styles](https://github.com/mud-the-developer/blog/blob/96c2485e62e33bbed036c87fecad8a9662599aca/src/style.css#L91-L210) leave the type and icons flat. With reduced transparency, the bar becomes opaque. In high contrast, an underline also marks the current page.

On a [slide](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/slide.svg), I keep the chart flat. If two series need colour, one of the ten accent pairs gives me blue and amber. A solid line with circles and a dashed line with diamonds still identify them on a black-and-white printout.

## Making an editable version

The [Python drawing tool](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/tools/matter_svg.py) writes editable vector paths and text. For a paper I use `--tint-strength 0`. In a browser the [stylesheet](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/assets/matter.css) applies a finish to a real control with `class="m m-matte-ceramic"`. Set `data-relief` for depth and `--m-tint-strength` on just that part of the page. Browser styles can suggest a glass rim but cannot bend the scene behind it.

<details class="project-notes"><summary>Background, contrast and print checks</summary>

The [background](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/references/backgrounds.md) can spread soft light across the canvas (**Diffuse Haze**), give a cover a direction (**Silk Gradient**) or stay uniformly neutral for print (**Clean Studio**). Its intensity is independent of the Soft, Balanced and Sharp contrast settings.

I check a reduced, greyscale export against the [legibility rules](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/references/validation.md): at least 7:1 contrast for primary type, 4.5:1 for secondary type and 3:1 for essential boundaries. These apply to the finished picture, including the light and shadow behind the ink.

</details>

The [ONLYOFFICE Slides plugin](https://github.com/mud-the-developer/onlyoffice-glass-design/releases/tag/v1.6.0) is a separate project. In version 1.6, moving a pane or a supported background updates the refraction even with the Materials panel closed. After reopening the presentation, apply the effect once to resume those updates.
