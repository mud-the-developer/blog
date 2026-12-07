# Registered Ink

Let aligned edges do the explaining. Two marks that share a baseline invite comparison; a gap breaks a route. Draw the object that carries the evidence: the ink inside a bar, the boundary of a saved line, the place where a human must press a button.

Give the decisive detail room. Repeat a shape when its count means something. Leave the rest quiet. A trace that was never observed does not acquire dots just because the page looks empty. A carefully placed stop is as important as a connection.

Set the main labels in Instrument Sans. Set a number or literal in DM Mono when its exact spelling matters. Put units beside values. Edit a label before shrinking it: the spread must still read at the width of a phone.

The field takes the reader’s light or dark paper. One blue or green mark carries emphasis alongside shape or position; it never has to carry meaning alone. Keep the ink from an actual print untouched. Check the spacing and the source again at final size, not just in the drawing.

## Rebuild the plates

The editable canvases are the nine SVG files here. The blog serves only the exported PNGs under `static/media/project-plates/`; no drawing library or font is sent to readers. These plates explain a result or its boundary. Each article still has just one film or interactive demonstration.

For local authoring install the [Anthropic Canvas Design skill](https://skills.sh/anthropics/skills/canvas-design) at the revision in `skills-lock.json`: `skills add https://github.com/anthropics/skills/tree/c82f95bc9d46711013adb11f692bcd915f559ce0/skills/canvas-design --skill canvas-design --agent claude-code --yes`. With Python 3, Fontconfig and `rsvg-convert` installed, run `python scripts/project-plates/render.py` for both editions, or pass a single project slug. The render uses the skill's bundled fonts without installing them system-wide. If an exported plate changes, bump its two `?v=` URLs in the post together.
