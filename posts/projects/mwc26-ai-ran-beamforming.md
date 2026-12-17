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
featured: false
themes: [ai-ran, hybrid-llm]
stack: [LLM, In-Context Learning, 5G NR, VIAVI TeraVM AI RSG, AI-RAN]
tags: [project, demo, ai-ran, llm, mwc]
description: When a phone stops reporting, a reinforcement learning policy can aim at its old position. Our language model uses recent reports to aim one step ahead.
publish: true
---
<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mwc26-ai-ran-beamforming-dark.png?v=5" width="1280" height="720"><img src="/assets/media/project-plates/mwc26-ai-ran-beamforming.png?v=5" width="1280" height="720" alt="When a phone report goes missing, a reactive reinforcement learning policy can aim at the last reported position. The language model aims at the hollow diamond, a forecast one step ahead." decoding="async"></picture>
  <figcaption>This schematic compares two aims for one site. The dashed phone marks a forecast, not a report. The <a href="https://youtu.be/IlL3bR87Vkg?t=240">timing slide at 04:00</a> shows 34&nbsp;ms per decision for conventional control and 1,475&nbsp;ms for the language model.</figcaption>
</figure>
<div>

## Overview

Our [2025 reinforcement learning (RL) controller](/posts/mwc25-drl-beamforming/) learned to steer beams from phone reports. But a phone can keep moving during a brief disconnection. Without a fresh report, the policy can aim at a position the phone has already left.

For Mobile World Congress 2026 in Barcelona, I helped develop a **large language model (LLM)** controller. It uses recent reports to predict the phone’s next position and aims both sites there. We also tested local interference that the radio measurements didn’t explain. In that case, we told the model about the interference in its prompt.

</div>
</div>

<figure class="v3-demo-figure" id="signal-gap-film">
  <noscript data-project-demo="mwc26-ai-ran-beamforming" data-cut="8">
    <video controls playsinline muted loop preload="metadata">
      <source media="(max-width: 600px) and (prefers-color-scheme: dark)" src="/assets/media/mwc26-ai-ran-beamforming-compact-dark.mp4?cut=8">
      <source media="(max-width: 600px)" src="/assets/media/mwc26-ai-ran-beamforming-compact.mp4?cut=8">
      <source media="(prefers-color-scheme: dark)" src="/assets/media/mwc26-ai-ran-beamforming-dark.mp4?cut=8">
      <source src="/assets/media/mwc26-ai-ran-beamforming.mp4?cut=8">
    </video>
  </noscript>
  <figcaption>The dots are position reports; the diamond is a one-step forecast. Both sites steer toward the forecast. The film ends with <a href="#experimental-highlights">simulated downlink results for irregular reports</a>, not field measurements or data from the schematic.</figcaption>
</figure>

## Technical Scope

The [previous year’s controller](/posts/mwc25-drl-beamforming/) chose a serving site and beam angles from reported conditions. For this study we gave the language model labelled examples, recent device positions and signal strengths, plus cell reports of throughput and transmit power. The reports changed its context, not its trained weights.

We simulated two different problems in VIAVI’s TeraVM AI RAN Scenario Generator:

- **[Irregular reports](https://youtu.be/IlL3bR87Vkg?t=209).** A handover or short disconnection can leave a gap. The model uses the recent track to estimate the next position. Both sites steer toward that forecast rather than the last dot.
- **[Local interference](https://youtu.be/IlL3bR87Vkg?t=216).** Performance in a region drops for a reason the channel report doesn’t explain. We explicitly describe the anomaly in the prompt. This tests how the controller responds to a warning, not whether it can detect one on its own.

The [timing slide](https://youtu.be/IlL3bR87Vkg?t=240) reports **34&nbsp;ms** for conventional control and **1,475&nbsp;ms** for the language model per decision. These numbers measure inference time, not how far ahead the model predicts or how long the beam takes to move. A sudden turn can defeat the forecast. The runs don’t tell us how long a reporting gap must be for prediction to pay off.

## Experimental Highlights

With irregular reports, the demo’s conventional reactive controller delivered **7.03&nbsp;Mbps** on the downlink, compared with **16.45&nbsp;Mbps** for the language model. Under local interference the difference was smaller: **8.04 versus 10.12&nbsp;Mbps**. The reported gains in energy efficiency were **95.7%** and **3.15%**, respectively.

Higher efficiency did not always mean lower power. In the [irregular-report run](https://youtu.be/IlL3bR87Vkg?t=257), total power rose from 93.26 to 111.50. Throughput grew faster, so each joule delivered more bits.

The [summary slide](https://youtu.be/IlL3bR87Vkg?t=273) defines **robustness** as throughput in a region divided by the highest throughput in the normal region. Comparing controllers is a second calculation. A rise from 0.29 to 0.90 gives **310.34% of** the starting value, or a **210.34% increase**. The table keeps those two readings separate.

<!-- mwc26-results -->

The comparison changes both the controller and the information it uses. It doesn’t isolate the contribution of prediction alone. I wrote about that distinction in [When a slower beam controller can help](/posts/slower-beam-controller/).

### Rebuild the print proofs

The [mudplot print page](/posts/mudplot/#inspect-the-print) compares plain and hatched prints of the same downlink aggregates. The downloads reproduce those prints, not the experiment.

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
