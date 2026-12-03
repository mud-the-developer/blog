---
title: LLM-Based 5G Beamforming for AI-RAN
slug: mwc26-ai-ran-beamforming
date: 2026-03-02
period: Nov. 2025 – Mar. 2026
role: MWC'26 Barcelona Demo · Yonsei–VIAVI–SUTD
category: demo
demo_url: /posts/mwc26-ai-ran-beamforming/#experimental-highlights
demo_label: Compare simulation results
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

Developed as part of the joint **Yonsei University (RAMO Lab) – VIAVI Solutions – SUTD** AI-RAN demonstration exhibited at **MWC'26 Barcelona** in the AI-RAN Alliance booth. Where the MWC’25 demo used a learned policy to choose associations before selecting beams, this demo asks what to aim at when the next report is missing or delayed. Its **LLM-based AI-RIC** uses recent reports and offline guidance to forecast the next location and prepare beam actions without retraining.

<figure class="v3-demo-figure" id="signal-gap-film">
  <noscript data-project-demo="mwc26-ai-ran-beamforming" data-cut="7">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/mwc26-ai-ran-beamforming-compact-dark.mp4?cut=7">
      <source media="(max-width: 600px)" src="/assets/media/mwc26-ai-ran-beamforming-compact.mp4?cut=7">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/mwc26-ai-ran-beamforming-dark.mp4?cut=7">
      <source src="/assets/media/mwc26-ai-ran-beamforming.mp4?cut=7">
    </video>
  </noscript>
  <figcaption>Dots are position reports. The diamond is a one-step forecast, not a new fix. Both sites steer toward it instead of the last reported position. The final card shows the case study’s <a href="#experimental-highlights">simulated downlink results for irregular reports</a>, not samples from this animation or measurements in the field.</figcaption>
</figure>

## Technical Scope

- **Anomaly scenarios (VIAVI TeraVM AI RSG)**: The testbed emulated irregular UE report timing, as can happen during a handover, Wi-Fi offloading, or a short disconnection. It also tested localized interference not captured in the channel state information.
- **In-context learning without retraining**: The structured prompt combines offline, pre-labeled guidance with recent UE reports (signal strength and location) and cell reports (downlink throughput and average transmit power). During a gap, the model infers the next UE location from recent context instead of treating the last fix as current.
- **One-step-ahead predictive beamforming**: the controller computes beam angles for both `BS_A` and `BS_B` toward the forecast. The [timing slide at 04:00](https://youtu.be/IlL3bR87Vkg?t=240) shows **1,475 ms** per LLM decision versus **34 ms** for conventional control. These are inference times, not end-to-end actuation delays or the forecast horizon.

The [irregular-report power and efficiency slide at 04:17](https://youtu.be/IlL3bR87Vkg?t=257) shows total power rising from 93.26 to 111.50. Downlink throughput rose by more, from 7.03 to 16.45 Mbps, so throughput per joule also increased. For more on the timing trade-off, read [When a slower beam controller can help](/posts/slower-beam-controller/).

## Experimental Highlights

<!-- mwc26-results -->

### Rebuild the print proofs

On the [mudplot print page](/posts/mudplot/#inspect-the-print), compare the plain and hatched editions of the same downlink aggregates. The PDFs and figure kit below reproduce those prints, not the beamforming experiment.

<!-- mwc26-downloads -->

## Collaboration

- **Institutions**: Yonsei University (RAMO Lab), VIAVI Solutions, Singapore University of Technology and Design (SUTD)
- **Venue**: MWC'26 Barcelona · AI-RAN Alliance Booth

## References

- [Full MWC'26 Demo Video — AI-RAN Alliance (YouTube, 5:08)](https://youtu.be/IlL3bR87Vkg)
- [AI-RAN Alliance MWC Barcelona 2026 Demonstrations](https://ai-ran.org/demonstrations)
- [Yonsei University — MWC 2026 demonstration announcement](https://ee.yonsei.ac.kr/ee/community/news.do?mode=view&articleNo=466650)
- [AI-RAN Alliance Blog — AI-Native RAN: From White Papers to Validation (Apr 2026)](https://ai-ran.org/blog/ai-native-ran-from-white-papers-to-validation)
- [VIAVI Perspectives — The State of 6G and AI-RAN (Feb 2026)](https://blog.viavisolutions.com/2026/02/17/the-state-of-6g-and-ai-ran)
