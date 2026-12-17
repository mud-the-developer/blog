# Registered Ink

Let aligned edges do the explaining. Two marks that share a baseline invite comparison; a gap breaks a route. Draw the object that carries the evidence: the ink inside a bar, the boundary of a saved line, the place where a human must press a button.

Give the decisive detail room. Repeat a shape when its count means something. Leave the rest quiet. A trace that was never observed does not acquire dots just because the page looks empty. A carefully placed stop is as important as a connection.

Set the main labels in Instrument Sans. Set a number or literal in DM Mono when its exact spelling matters. Put units beside values. Edit a label before shrinking it: the spread must still read at the width of a phone.

The field takes the reader’s light or dark paper. One blue or green mark carries emphasis alongside shape or position; it never has to carry meaning alone. Keep the ink from an actual print untouched. Check the spacing and the source again at final size, not just in the drawing.

## Rebuild the plates

The editable canvases are the SVG files here. Articles use the full-size PNGs under `static/media/project-plates/`. The project directory and selected work use smaller WebP previews from the same drawings. No drawing library or plate font is sent to readers.

For local authoring install the [Anthropic Canvas Design skill](https://skills.sh/anthropics/skills/canvas-design) at the revision in `skills-lock.json`: `skills add https://github.com/anthropics/skills/tree/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/canvas-design --skill canvas-design --agent claude-code --yes`. With Python 3, Pillow, Fontconfig and `rsvg-convert` installed, run `python scripts/project-plates/render.py` for both editions, or pass a single project slug. The render uses the skill's bundled fonts without installing them system-wide. If an exported plate changes, bump its two `?v=` URLs in the post together.

To rebuild just the previews from existing PNGs, run `python scripts/project-plates/render.py --previews-only`. This needs only Python and Pillow with WebP support. When the previews change, bump both `?v=` values in `templates/project-preview.html`.

## Artwork sources

The interlocking rings are an original study of the [Matter Design palette](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/references/palettes.md). With NumPy and Pillow installed, run `python -B scripts/project-plates/matter_links.py` from the repository root to rebuild `matter-links.png` (1280 × 720, transparent). It draws the straight and refracted sections of the blue lines together so they match on either paper. Run `python -B scripts/project-plates/render.py matter-design` to export both editions.

The two MWC drawings share the same antenna and handset. Run `python -B scripts/project-plates/mwc_art.py` to rebuild the transparent device layers (`handover.png` and `forecast.png`) after moving either device. Edit the beams, arrows and labels in the two SVGs. Run `python -B scripts/project-plates/render.py mwc25-drl-beamforming` and `python -B scripts/project-plates/render.py mwc26-ai-ran-beamforming` to export the articles and previews.

The article’s `matter-slide.webp` is a lossless conversion of the original [edge inference slide](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/slide.png). Its numbers are illustrative.

For the page’s colour comparison, cut 186-pixel squares centred at x = 137, 525, 913 (monochrome) or 1337, 1725, 2113 (tinted) and y = 210, 414, 619 on the [original sheet](https://github.com/mud-the-developer/matter-design/blob/e130855e5f17ec3d1a6ccbdd195c7744794b85c1/examples/matter/materials-tints.png). Keep the same grid order in both lossless WebP files.

The Paseo plate transcribes the four fictional logins in the [plugin screenshot](https://github.com/mud-the-developer/paseo-omp-usage/blob/685849fb7b0a82bafa73212bfdd7db1332486baf/assets/saved-resets.png), not the three-login arithmetic example.
