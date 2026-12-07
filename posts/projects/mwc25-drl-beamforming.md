---
title: AI-Based 5G Beamforming for Mobility-Aware Interference Mitigation
slug: mwc25-drl-beamforming
date: 2025-03-03
period: Nov. 2024 – Mar. 2025
role: MWC'25 Barcelona Demo · Yonsei–VIAVI–SUTD
category: demo
demo_url: https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249
demo_label: View the original simulation console
status: exhibited
logo: /assets/cv/mwc25_logo.jpg
featured: true
themes: [ai-ran]
stack: [Deep RL, Massive MIMO, VIAVI TeraVM AI RSG, AI-RAN]
tags: [project, demo, ai-ran, drl, mwc]
description: Two-step hierarchical DRL mobility-aware AI-RIC beam control for 5G FR1 64x64 massive MIMO interference mitigation and energy saving, demonstrated at MWC'25 Barcelona.
publish: true
---
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mwc25-drl-beamforming-dark.png?v=1" width="1280" height="720"><img src="/assets/media/project-plates/mwc25-drl-beamforming.png?v=1" width="1280" height="720" alt="On a shared scale starting at zero, simulated average power is 37.7 kW with AI off and 21.3 kW with AI on." decoding="async"></picture>
  <figcaption>The <a href="https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249">VIAVI AVE console at 04:09</a> compares two simulations, not readings from physical base stations.</figcaption>
</figure>

## Overview

At MWC'25 Barcelona, Yonsei University (RAMO Lab), SUTD, and VIAVI showed how a learned controller can reduce overlapping 5G beams as users move. The demo ran in VIAVI TeraVM AI RAN Scenario Generator (FR1 3.6 GHz, 64×64 massive MIMO, 37 dBm transmit power).

<figure class="v3-demo-figure" id="association-film">
  <noscript data-project-demo="mwc25-drl-beamforming" data-cut="8">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/mwc25-drl-beamforming-compact-dark.mp4?cut=8">
      <source media="(max-width: 600px)" src="/assets/media/mwc25-drl-beamforming-compact.mp4?cut=8">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/mwc25-drl-beamforming-dark.mp4?cut=8">
      <source src="/assets/media/mwc25-drl-beamforming.mp4?cut=8">
    </video>
  </noscript>
  <figcaption>The policy hands UE 2 from site A to site B. Both sites re-aim, and A turns off only its old beam to UE 2. The power figures come from separate simulations, not this schematic.</figcaption>
</figure>

## Technical Scope

The [scenario walkthrough](https://www.youtube.com/watch?v=DRRkBnKS0Fg&t=135s) follows three moving devices (UEs) across `BS_A` and `BS_B`. In the [controller walkthrough](https://www.youtube.com/watch?v=DRRkBnKS0Fg&t=175s), the learned policy first uses signal strength (RSRP) and location to choose each UE’s serving site. Then it uses those features and updated associations to set azimuth and tilt at both sites and switch off redundant beams.

Training freezes modules in stages for stable, cost-effective learning, using cell reports on downlink throughput and average transmit power as feedback.

## Experimental Highlights (VIAVI AVE Console)

The [VIAVI AVE console at 04:09](https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249) shows aggregate results, not per-device readings. The last column uses only the values visible on screen.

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
