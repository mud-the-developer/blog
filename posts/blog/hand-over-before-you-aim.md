---
title: Hand over before you aim
slug: hand-over-before-you-aim
date: 2026-12-29
tags: [beamforming, wireless, ai-ran]
description: Between two cells, a well-aimed beam can still be the wrong one. Our MWC'25 controller chose the serving cell first, then steered.
publish: true
---

In our MWC’25 beamforming demo, a phone moves from one cell towards another while a learned controller steers the beams. It’s tempting to treat this as a tracking problem, where the controller only has to keep a beam on the phone. Near the edge of a cell, though, there’s an earlier question that no amount of careful aiming can answer: which cell should be serving this phone at all?

## Two good beams, one phone

As the phone approaches the boundary, both base stations can end up pointing a beam at it. Each beam lands where it was meant to, but the phone needs only one of them, and the other can reach it as interference. Aiming that second beam more accurately doesn’t help. It’s simply a beam that no longer needs to be there.

That’s why our controller settles **which site serves each phone** before it steers anything. It looks at the phone’s location and received signal strength, picks a site, and triggers any handover before the beam commands go out. By the time the two sites choose their angles, each one knows which phones it’s responsible for, so the old site can switch off the beam it no longer needs and carry on serving everyone else. If the order were reversed, both sites would be aiming for assignments that might be about to change.

<aside class="source-note" aria-label="Controller source">The <a href="/posts/mwc25-drl-beamforming/#technical-scope">project notes</a> describe the controller and the order of its decisions.</aside>

## How much of the gain is the handover?

In the VIAVI simulation, turning the controller on brought average power down from **37.7 to 21.3&nbsp;kW**, while downlink throughput rose from **0.00290 to 0.00356&nbsp;Gb/s**. Using less power while delivering more data is what I’d hope to see when redundant beams are switched off. But these totals cover the whole controller, so they can’t tell us how much came from choosing the right site and how much came from better aim.

<aside class="source-note" aria-label="Result source">Both results are read from the <a href="/posts/mwc25-drl-beamforming/#experimental-highlights-viavi-ave-console">simulation console recording</a>.</aside>

To find out, I’d run the same scenario again with the site assignments frozen, so that only the beams are free to move. If most of the power saving disappears, the handover was doing the heavy lifting. If most of it survives, better aim deserves more of the credit than I’ve given it here.
