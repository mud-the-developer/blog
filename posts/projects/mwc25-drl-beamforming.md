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
featured: false
themes: [ai-ran]
stack: [Deep RL, Massive MIMO, VIAVI TeraVM AI RSG, AI-RAN]
tags: [project, demo, ai-ran, drl, mwc]
description: As phones moved, beams from neighbouring cells overlapped. We used deep reinforcement learning to choose the serving cell and redirect the beams.
publish: true
---
<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mwc25-drl-beamforming-dark.png?v=5" width="1280" height="720"><img src="/assets/media/project-plates/mwc25-drl-beamforming.png?v=5" width="1280" height="720" alt="Without AI, beams from two cells overlap at the moving middle phone. With deep reinforcement learning, the right cell serves it and the left cell drops only the interfering beam." decoding="async"></picture>
  <figcaption>In this schematic, arrows trace the phone’s path and stripes mark beam overlap. The <a href="https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249">VIAVI console at 04:09</a> shows average power in separate simulations: 37.7&nbsp;kW with AI off and 21.3&nbsp;kW with it on.</figcaption>
</figure>
<div>

## Overview

When a phone moves towards a neighbouring cell, two base stations can end up aiming beams at the same spot. The phone needs one of those signals. The other can interfere with it.

For Mobile World Congress 2025 in Barcelona, I helped develop a controller trained with **deep reinforcement learning (RL)**. It uses phone positions and signal strengths to choose **which cell serves each phone**, then steers the beams. When phone&nbsp;2 moves to site&nbsp;B, site&nbsp;A can switch off its beam to that phone while still serving phone&nbsp;1.

</div>
</div>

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

We modelled neighbouring urban sites in VIAVI’s TeraVM AI RAN Scenario Generator at 3.6&nbsp;GHz, with 64×64 antenna arrays and a 37&nbsp;dBm transmit-power setting. In the [three-device scenario](https://www.youtube.com/watch?v=DRRkBnKS0Fg&t=135s), each phone, labelled UE for user equipment, connects to one site at a time. As it moves, both the serving choice and the estimate of the radio channel can go stale.

The [controller](https://www.youtube.com/watch?v=DRRkBnKS0Fg&t=175s) learns the two decisions through deep reinforcement learning. It uses location and received reference signal power to pick a site. A changed assignment triggers a handover **before** beam commands go out. With the updated assignments, both sites choose horizontal angles and vertical tilt and can turn off redundant beams.

Cell reports feed back downlink throughput and average transmit power. During training we updated beam optimisation every step, but feature extraction and site assignment only every several steps. That’s a training schedule, not a measured interval between handovers.

## Experimental Highlights (VIAVI AVE Console)

In the [original walkthrough](https://www.youtube.com/watch?v=DRRkBnKS0Fg&t=175s), the upper view runs without the learned controller and the lower one with it. The left side tracks movement and serving sites. The right side tracks power over time.

The [console at 04:09](https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4#t=249) pairs **lower average power** (37.7 to 21.3&nbsp;kW) with **higher downlink throughput** (0.00290 to 0.00356&nbsp;Gb/s). These are simulation aggregates. They don’t tell us how much power the single handover in the film saved.

| Metric | AI off → AI on | Console report | From displayed values |
| --- | --- | --- | --- |
| Average power usage | 37.7 → 21.3&nbsp;kW | 43.49% saved | 43.50% saved |
| Downlink throughput | 0.00290 → 0.00356&nbsp;Gb/s | +22.71% | +22.76% |
| Average energy efficiency | 0.161 → 0.243&nbsp;kbit/J | +50.62% | +50.93% |
| Average cell QoS score | 102 → 121 | +19.14% | +18.63% |

The last column uses the rounded numbers on screen. For the quality-of-service score (QoS), `(121 − 102) / 102 × 100 = 18.63%`. The console reports **19.14%**. The recording doesn’t show enough precision or calculation detail to reconcile them.

What happens when a phone keeps moving but stops reporting its position? In the [2026 demonstration](/posts/mwc26-ai-ran-beamforming/), we used a language model to predict where to aim next.

## Collaboration

- **Institutions**: Yonsei University (RAMO Lab), SUTD, VIAVI Solutions
- **Sponsor**: AI-RAN Alliance
- **Venue**: MWC'25 Barcelona

## References

- [Full MWC'25 Demo Video (720p MP4, 4:58)](https://video.wixstatic.com/video/7fa153_c143b357e0ef4d30a2953d894b385c2c/720p/mp4/file.mp4)
- [AI-RAN Alliance MWC Barcelona 2025 Demonstrations](https://ai-ran.org/demonstrations?tab=mwc-2025)
- [VIAVI Solutions MWC 2025 Press Release](https://investor.viavisolutions.com/news-events/news-releases/news-details/2025/MWC-Barcelona-2025-VIAVI-Collaborations-Showcase-Importance-of-Ecosystem-in-Advancement-of-AI-RAN-6G-NTN-and-Open-Networks/default.aspx)
- [SUTD Future Communications R&D Programme — MWC 2025 Showcase](https://fcp.sutd.edu.sg/2025/03/05/sutd-showcases-seven-cutting-edge-5g-and-artificial-intelligence-innovations-at-mwc-barcelona-2025)
