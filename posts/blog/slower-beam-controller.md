---
title: When a slower beam controller can help
slug: slower-beam-controller
date: 2026-12-02
tags: [beamforming, wireless, measurement]
description: With irregular position reports, the slower controller delivered 16.45 Mbps in our simulation. The faster one delivered 7.03 Mbps.
publish: true
---

In our MWC’26 beamforming demo, the conventional controller took **34&nbsp;ms** to choose a beam. The language model took **1,475&nbsp;ms**. With irregular position reports, the slower controller delivered more than twice the downlink throughput.

<aside class="source-note" aria-label="Timing source">Inference times come from the <a href="/posts/mwc26-ai-ran-beamforming/#technical-scope">controller description</a>.</aside>

## A fast answer can still be late

Say a phone reports its position as it passes a street corner, then misses its next update. The conventional controller aims at the corner. Its 34 ms of computation starts **after** the last report has already aged.

The other controller uses earlier reports to predict the phone’s position one step ahead. On a straight stretch of road, that gives the beam a chance to catch up. If the phone turns at the corner, the prediction can put the beam farther off target.

## What the measurements settle

In the VIAVI simulation with irregular reports, downlink throughput went from **7.03&nbsp;Mbps** with conventional steering to **16.45&nbsp;Mbps** with prediction. The gap was smaller with regional interference: **8.04&nbsp;Mbps** versus **10.12&nbsp;Mbps**.

<aside class="source-note" aria-label="Throughput source">The <a href="/assets/media/mwc26-kit/v3/measurements.json">published simulation results</a> give the throughput values and units.</aside>

The [aggregate results](/posts/mwc26-ai-ran-beamforming/#experimental-highlights) don’t isolate the effect of forecasting. They also leave out the number I’d want before choosing a controller for another network: how old does the last report have to be for prediction to pay off?

I’d replay the same paths through both controllers and log when each beam actually takes effect. Then I’d compare throughput for reports of the same age.