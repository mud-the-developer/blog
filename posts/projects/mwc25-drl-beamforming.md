---
title: AI-Based 5G Beamforming for Mobility-Aware Interference Mitigation
slug: mwc25-drl-beamforming
date: 2025-03-03
period: Nov. 2024 – Mar. 2025
role: MWC'25 Barcelona Demo · Yonsei–VIAVI–SUTD
category: demo
demo_url: https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4
demo_label: Watch the MWC’25 demo
status: exhibited
logo: /assets/cv/mwc25_logo.jpg
featured: true
themes: [ai-ran]
stack: [Deep RL, Massive MIMO, VIAVI TeraVM AI RSG, AI-RAN]
tags: [project, demo, ai-ran, drl, mwc]
description: Two-step hierarchical DRL mobility-aware AI-RIC beam control for 5G FR1 64x64 massive MIMO interference mitigation and energy saving, demonstrated at MWC'25 Barcelona.
publish: true
---

## Overview

Joint **Yonsei University (RAMO Lab) – SUTD – VIAVI Solutions** AI-for-RAN demonstration sponsored by the **AI-RAN Alliance** and exhibited at **MWC'25 Barcelona**. Evaluates a two-step hierarchical **mobility-aware AI-RIC** on the **VIAVI TeraVM AI RAN Scenario Generator (FR1 3.6 GHz, 64×64 massive MIMO, 37 dBm Tx power)** to eliminate overlapping beams and prune unnecessary base-station transmissions under UE mobility.

<figure class="v3-demo-figure">
  <noscript data-project-demo="mwc25-drl-beamforming" data-cut="5">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/mwc25-drl-beamforming-compact-dark.mp4?cut=5">
      <source media="(max-width: 600px)" src="/assets/media/mwc25-drl-beamforming-compact.mp4?cut=5">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/mwc25-drl-beamforming-dark.mp4?cut=5">
      <source src="/assets/media/mwc25-drl-beamforming.mp4?cut=5">
    </video>
  </noscript>
  <figcaption>The illustrated controller chooses a serving cell and then adjusts its beams as a phone moves. At <a href="https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249">04:09 in the original demo</a>, the VIAVI AVE console shows average power of 37.7 kW with AI off and 21.3 kW with AI on.</figcaption>
</figure>

## Technical Scope

- **Urban multi-BS mobility scenario**: Simulated 2 massive MIMO base stations (`BS_A`, `BS_B`) serving 3 moving UEs with distinct trajectories in VIAVI TeraVM AI RSG, where imperfect CSI and rapid mobility quickly render static BS–UE associations outdated.
- **Two-step hierarchical AI-RIC**:
  1. **Feature Extraction**: Extracts UE mobility patterns from UE Reports (`RSRP`, `UE Location`).
  2. **Step 1 — BS–UE Association**: Performs mobility-aware handover and association to avoid stale cross-cell links.
  3. **Step 2 — Beam Optimization**: Jointly determines `BS_A` and `BS_B` beam angles (azimuth and tilt) conditioned on both mobility embeddings and association decisions.
- **Staged freezing training**: Uses sequential module freezing (`Frozen` vs. `Trainable`) with Cell Report feedback (`DL Throughput`, `Avg. Tx Power`) for stable, cost-effective DRL convergence.

## Experimental Highlights (VIAVI AVE Console)

The [VIAVI AVE console at 04:09 in the original demo](https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249) shows both readings and a percentage for each metric. The last column is a separate calculation using only the values visible on screen.

| Metric | AI off → AI on | Console report | From displayed values |
| --- | --- | --- | --- |
| Average power usage | 37.7 → 21.3 kW | 43.49% saved | 43.50% saved |
| Downlink throughput | 0.00290 → 0.00356 Gb/s | +22.71% | +22.76% |
| Average energy efficiency | 0.161 → 0.243 kbit/J | +50.62% | +50.93% |
| Average cell QoS score | 102 → 121 | +19.14% | +18.63% |

For QoS, `(121 − 102) / 102 × 100 = 18.63%` to two decimal places. The console displays **19.14%**; the recording does not show the underlying precision or calculation.

## Collaboration

- **Institutions**: Yonsei University (RAMO Lab), SUTD, VIAVI Solutions
- **Sponsor**: AI-RAN Alliance
- **Venue**: MWC'25 Barcelona

## References

- [Full MWC'25 Demo Video (720p MP4, 4:58)](https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4)
- [AI-RAN Alliance MWC Barcelona 2025 Demonstrations](https://ai-ran.org/demonstrations?tab=mwc-2025)
- [VIAVI Solutions MWC 2025 Press Release](https://investor.viavisolutions.com/news-events/news-releases/news-details/2025/MWC-Barcelona-2025-VIAVI-Collaborations-Showcase-Importance-of-Ecosystem-in-Advancement-of-AI-RAN-6G-NTN-and-Open-Networks/default.aspx)
- [SUTD Future Communications R&D Programme — MWC 2025 Showcase](https://fcp.sutd.edu.sg/2025/03/05/sutd-showcases-seven-cutting-edge-5g-and-artificial-intelligence-innovations-at-mwc-barcelona-2025)
