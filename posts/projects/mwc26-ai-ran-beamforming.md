---
title: LLM-Based 5G Beamforming for AI-RAN
slug: mwc26-ai-ran-beamforming
date: 2026-03-02
period: Nov. 2025 – Mar. 2026
role: MWC'26 Barcelona Demo · Yonsei–VIAVI–SUTD
category: demo
demo_url: /posts/mwc26-ai-ran-beamforming/#experimental-highlights
demo_label: Compare the measurements
status: exhibited
logo: /assets/cv/mwc26_logo.jpg
featured: true
themes: [ai-ran, hybrid-llm]
stack: [LLM, In-Context Learning, 5G NR, VIAVI TeraVM AI RSG, AI-RAN]
tags: [project, demo, ai-ran, llm, mwc]
description: Joint Yonsei–VIAVI–SUTD AI-RAN demonstration at MWC'26 Barcelona using LLM in-context learning and predictive beamforming for anomaly-resilient 5G interference mitigation and energy efficiency.
publish: true
---

## Overview

Developed as part of the joint **Yonsei University (RAMO Lab) – VIAVI Solutions – SUTD** AI-RAN demonstration exhibited at **MWC'26 Barcelona** inside the AI-RAN Alliance booth. Building on our MWC'25 DRL beamforming demo, this system uses an **LLM-based AI-RIC** with **in-context learning** and **one-step-ahead predictive beamforming** to sustain throughput and energy efficiency under real-world network anomalies without retraining.

<figure class="v3-demo-figure" id="signal-gap-film">
  <noscript data-project-demo="mwc26-ai-ran-beamforming" data-cut="5">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/mwc26-ai-ran-beamforming-compact-dark.mp4?cut=5">
      <source media="(max-width: 600px)" src="/assets/media/mwc26-ai-ran-beamforming-compact.mp4?cut=5">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/mwc26-ai-ran-beamforming-dark.mp4?cut=5">
      <source src="/assets/media/mwc26-ai-ran-beamforming.mp4?cut=5">
    </video>
  </noscript>
  <figcaption>When position reports stop, the LLM controller forecasts one step ahead rather than waiting for a new fix. The path is schematic. In the irregular-report test, <a href="#experimental-highlights">measured downlink throughput</a> was 7.03 Mbps with conventional steering and 16.45 Mbps with predictive steering. You can also <a href="/posts/mudplot/#inspect-the-print">inspect the mudplot print</a>.</figcaption>
</figure>

## Technical Scope

- **Real-world anomaly scenarios (VIAVI TeraVM AI RSG)**: Evaluated conventional AI beamforming against (1) **irregular UE report timing** caused by handovers, Wi-Fi offloading, or short disconnections, and (2) **regional RF anomalies / external interferers** (e.g., 20 dB RF degradation not captured in CSI).
- **In-context learning without retraining**: Combined offline pre-labeled guidance with online UE/cell reports (`RSRP`, `UE Location`, `DL Throughput`, `Avg. Tx Power`) inside a structured JSON controller prompt to adapt immediately to missing reports and interference zones.
- **One-step-ahead predictive beamforming**: Leveraged the LLM's time-series prediction capability to forecast UE trajectories and emit proactive `BS_A`/`BS_B` beam actions ahead of time, compensating for LLM inference latency (`1475 ms` vs. `34 ms` conventional).

For the design trade-off behind these timings, read [When a slower beam controller can help](/posts/slower-beam-controller/).

## Experimental Highlights

<!-- mwc26-results -->

### Rebuild the print proofs

<figure class="study-print">
  <picture>
    <source media="(max-width: 600px)" srcset="/assets/media/mudplot-compact-poster.png?cut=6" width="960" height="960">
    <img src="/assets/media/mudplot-poster.png?cut=6" width="1920" height="1080" loading="lazy" alt="Two print proofs of the same downlink data. One uses plain gray; the other uses stripes for conventional beamforming and dots for predictive beamforming.">
  </picture>
  <figcaption><a href="/posts/mudplot/#inspect-the-print">Inspect the mudplot print</a> to compare the two ink treatments of the same downlink aggregates.</figcaption>
</figure>

<!-- mwc26-downloads -->

## Collaboration

- **Institutions**: Yonsei University (RAMO Lab), VIAVI Solutions, Singapore University of Technology and Design (SUTD)
- **Venue**: MWC'26 Barcelona · AI-RAN Alliance Booth

## References

- [Full MWC'26 Demo Video — AI-RAN Alliance (YouTube, 5:08)](https://youtu.be/IlL3bR87Vkg)
- [AI-RAN Alliance MWC Barcelona 2026 Demonstrations](https://ai-ran.org/demonstrations)
- [AI-RAN Alliance Blog — AI-Native RAN: From White Papers to Validation (Apr 2026)](https://ai-ran.org/blog/ai-native-ran-from-white-papers-to-validation)
- [VIAVI Perspectives — The State of 6G and AI-RAN (Feb 2026)](https://blog.viavisolutions.com/2026/02/17/the-state-of-6g-and-ai-ran)
