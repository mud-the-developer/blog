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
description: We compared one-step prediction with conventional beam steering in two 5G simulations. The throughput gain was larger with gaps in phone reports than with local interference.
publish: true
---
<div class="project-opening">
<figure class="project-plate">
  <picture><source data-dark-layout="all" media="(prefers-color-scheme: dark)" srcset="/assets/media/project-plates/mwc26-ai-ran-beamforming-dark.png?v=2" width="1280" height="720"><img src="/assets/media/project-plates/mwc26-ai-ran-beamforming.png?v=2" width="1280" height="720" alt="Three dots mark reported phone positions. With no new report, both sites aim at the diamond one step ahead instead of the last dot." decoding="async"></picture>
  <figcaption>The diamond in this schematic is a prediction, not a fourth report. The <a href="https://youtu.be/IlL3bR87Vkg?t=240">demo slide at 04:00</a> shows the time per decision: 34&nbsp;ms for conventional control and 1,475&nbsp;ms for the language model.</figcaption>
</figure>
<div>

## Overview

The conventional controller took **34 milliseconds** to decide where to aim. If a position report went missing, that quick decision could still point the beam at a spot the phone had already left.

For Mobile World Congress 2026 in Barcelona, I helped develop a language-model controller that aimed one step ahead. Inference took **1,475 milliseconds** per decision. We compared the two controllers in simulations with missing reports and with interference confined to one area.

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

The [timing slide](https://youtu.be/IlL3bR87Vkg?t=240) reports **34 ms** for conventional control and **1,475 ms** for the language model per decision. These numbers measure inference time, not how far ahead the model predicts or how long the beam takes to move. A sudden turn can defeat the forecast. The runs don’t tell us how long a reporting gap must be for prediction to pay off.

## Experimental Highlights

With irregular reports, downlink throughput rose from **7.03 to 16.45 Mbps**. Under local interference the change was smaller: **8.04 to 10.12 Mbps**. The reported gains in energy efficiency were **95.7%** and **3.15%**, respectively.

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
