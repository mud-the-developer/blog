---
title: When a slower beam controller can help
slug: slower-beam-controller
date: 2026-12-02
tags: [beamforming, wireless, measurement]
description: The slower controller aimed one step ahead instead of at the last reported position.
publish: true
---

The conventional controller in the MWC’26 beamforming demo took **34 ms** to make a decision. The language-model controller took **1,475 ms**. If both aimed at the last reported position, the slower controller would be acting on even older information. The reason to consider it was not speed: it could aim at a predicted position instead.

## A fast answer can still be late

Suppose a moving phone reports its position and then misses its next update. The base station can choose a beam for the last known position in 34 ms, but those 34 ms start **after** the report is already old. Finishing the calculation sooner does not bring the missing observation back.

The predictive controller used the available reports to forecast one step ahead. Its target was where the phone might be when the beam was needed, not where the phone had been. That distinction also explains the risk: if the phone changes direction during the gap, the forecast can be worse than the last observation. A prediction is not a position measurement.

## What the measurements settle

With irregular position reports in the VIAVI testbed, downlink throughput was **7.03 Mbps** with conventional beamforming and **16.45 Mbps** with prediction. In the regional-interference scenario the corresponding values were **8.04 Mbps** and **10.12 Mbps**. The slower controller delivered higher throughput in both published comparisons, but the size of the difference depended on the scenario.

These are [aggregate results](/posts/mwc26-ai-ran-beamforming/#experimental-highlights), not a trace of each beam change. They do not tell us how long a reporting gap has to be before prediction pays off, or separate the effect of forecasting from the other differences between the controllers. To decide whether to use prediction on another network, compare the two decisions on the same trajectories, grouped by the age of the last report. Record when each beam actually takes effect, not only when inference finishes.

The [controller description](/posts/mwc26-ai-ran-beamforming/#technical-scope) gives the inference timings; the [published simulation results](/assets/media/mwc26-kit/measurements.json?v=2) provide the throughput values and units.