---
title: Matter Design — Three Surfaces in One Menu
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
demo_url: https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/overview.png
demo_label: See the six design studies
tags: [project, design, glass-design, matter-design, matte, polished, glassy, diagrams, slides, onlyoffice, skill]
lang: en
description: Why the menu on this site uses frosted glass for the bar, matte ceramic for the controls and blue enamel for the current page. The lettering stays flat.
publish: true
---

<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/matter-design-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/matter-design.png?v=1" width="1280" height="720" alt="The line behind the samples blurs under frosted glass and disappears under ceramic and enamel. Only the enamel has a sharp corner highlight." decoding="async"></picture>
  <figcaption>A detail study for this site. The <a href="https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/materials-tints.png">full sample board</a> compares all nine finishes in colour and monochrome.</figcaption>
</figure>

## Overview

I used to give almost every button in this menu a glass edge. The search button looked a lot like the link to the page I was already on. When I expanded Glass Design into Matter Design, I kept the menu in place and changed what caught the light.

## Try the header

Switch between light and dark with the [theme button](#site-theme). Without JavaScript, change your system appearance instead. Compare **Projects** with the search button: the colours change, but you can still tell which page you’re on.

- **Frosted glass** sits behind the whole row. On a wide screen, scroll a heading underneath: it softens before it reaches the menu text.
- **Matte ceramic** covers the search and theme buttons. Whatever scrolls behind them, their faces stay opaque.
- **Glossy enamel** marks the current page. The small highlight follows the upper corner of the blue tab. The other links have no raised edge.

The [header styles](https://github.com/mud-the-developer/blog/blob/96c2485e62e33bbed036c87fecad8a9662599aca/src/style.css#L91-L210) leave the type and icons flat. With reduced transparency, the bar becomes opaque. In high contrast, an underline also marks the current page.

## What changed beyond glass

The [design skill](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/SKILL.md) groups the finishes by how they handle light. Matte scatters it, Polished reflects it and Glassy changes what you see behind it. Silver Glass, the original finish, is now one of the three glass options.

In the [architecture drawing](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/architecture.svg), the processor gets the reflection. The arrows stay plain so you can follow a connection through the drawing. In the [slide study](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/slide.svg), the chart stays flat for the same reason. Both are editable vector drawings with illustrative data.

The [ONLYOFFICE Slides plugin](https://github.com/mud-the-developer/onlyoffice-glass-design/releases/tag/v1.6.0) is a separate project. In version 1.6, moving a pane or a supported background updates the refraction even with the Materials panel closed. After reopening the presentation, apply the effect once to resume those updates.
